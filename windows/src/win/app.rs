//! [INPUT]: 依赖 ../engine 的 config/capture/vault/hotkey/i18n/bridge, ./tray ./quick ./menu ./web ./icon ./autostart ./paths ./sys ./trace ./util
//! [OUTPUT]: 对外提供 run() — 进程入口; App 实现 engine::bridge::UiHost(网页设置窗与引导的宿主接口)
//! [POS]: win 层的合成根(composition root): 单实例、宿主窗口、托盘、全局快捷键、捕获流程、首次引导、配置应用都在这里粘合; 持有唯一一份运行时配置
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use std::cell::{Cell, OnceCell, RefCell};
use std::path::PathBuf;

use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Controls::{ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::w;

use super::icon::{Icon, tray_icon};
use super::menu::{self, MenuCmd};
use super::util::{dpi_of, loword, signed_xy};
use super::web::{self, Page};
use super::{autostart, paths, quick, sys, trace, tray};
use crate::engine::bridge::UiHost;
use crate::engine::capture::capture;
use crate::engine::config::{AppConfig, load_config, renormalize, save_config};
use crate::engine::hotkey::{display_accelerator, parse_accelerator};
use crate::engine::i18n::{Locale, Strings, fill, resolve_locale, strings};
use crate::engine::template::TemplateContext;
use crate::engine::vault::{DailyNoteSettings, VaultInfo, detect_daily_note_settings, detect_vaults, seed_profile_vault};

// ============================================================================
//  app - 进程生命周期
//
//  启动: 单实例检查 → 读配置 → 宿主窗 → 托盘 → 快捷键 → 预建隐藏的捕获窗 → 消息循环。
//        整条路径不加载任何运行时, 不解压任何文件。WebView2 只在打开设置窗或引导时才加载。
//  首次运行(未引导): 先自动预选 Obsidian 库, 再打开六步引导; 引导完成才标记已引导。
//  再次启动 exe: 新进程把前台权让给老进程并通知它呼出捕获窗, 然后立即退出。
//  配置变更只走 apply_config 一条路: 归一 → 原子写入 → 开机自启 → 快捷键 → 托盘。
// ============================================================================

const HOST_CLASS: windows_sys::core::PCWSTR = w!("JotNet.Host");
const WM_APP_SHOW: u32 = WM_APP + 2;
const TIMER_TRAY_RETRY: usize = 1;

/// 呼出方式: 托盘单击与快捷键是"开关", 菜单/再次启动/开机首次是"打开"
#[derive(Clone, Copy, PartialEq, Eq)]
enum Summon {
    Toggle,
    Show,
}

const AD_URL: &str = "https://my.feishu.cn/wiki/VzguwklrZi272ukWRCccp6kMnre";
const HOMEPAGE_URL: &str = "https://zhaozimin.com";
const GITHUB_URL: &str = "https://github.com/zhaozimin";

pub struct App {
    data_dir: PathBuf,
    system_language: String,
    config: RefCell<AppConfig>,
    host: Cell<HWND>,
    tray_icon: RefCell<Option<Icon>>,
    /// 当前捕获窗对应的 profile
    pending_profile: RefCell<String>,
    /// 热键 id(下标 + 1) → profile id
    hotkeys: RefCell<Vec<String>>,
    /// 点击"已记录"气泡时要定位的文件
    balloon_target: RefCell<Option<PathBuf>>,
    taskbar_created: Cell<u32>,
}

thread_local! {
    static APP: OnceCell<&'static App> = const { OnceCell::new() };
}

fn app() -> &'static App {
    APP.with(|a| *a.get().expect("App 未初始化"))
}

// ----------------------------------------------------------------------------
//  入口
// ----------------------------------------------------------------------------

pub fn run() {
    let hidden = std::env::args().any(|a| a == "--hidden");
    let tracing = std::env::args().any(|a| a == "--trace");

    unsafe {
        // 单实例: 互斥量句柄随进程存活, 不关闭
        CreateMutexW(std::ptr::null(), 0, w!("Local\\JotNet-SingleInstance"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            wake_running_instance();
            return;
        }
    }

    let data_dir = paths::data_dir();
    trace::init(&data_dir, tracing);
    trace::log("process entered main");

    let mut config = load_config(&data_dir);
    let system_language = sys::ui_language();
    localize_fresh_profile_name(&mut config, &system_language);
    trace::log("config loaded");

    let app: &'static App = Box::leak(Box::new(App {
        data_dir,
        system_language,
        config: RefCell::new(config),
        host: Cell::new(std::ptr::null_mut()),
        tray_icon: RefCell::new(None),
        pending_profile: RefCell::new(String::new()),
        hotkeys: RefCell::new(Vec::new()),
        balloon_target: RefCell::new(None),
        taskbar_created: Cell::new(0),
    }));
    APP.with(|a| {
        let _ = a.set(app);
    });

    unsafe {
        let icc = INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES,
        };
        InitCommonControlsEx(&icc);
    }
    create_host();
    app.taskbar_created.set(unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) });
    add_tray();
    trace::log("tray ready");
    register_hotkeys(true);
    trace::log("hotkeys registered");
    quick::create(submit_capture);
    trace::log("quick window created");
    autostart::sync(app.config.borrow().launch_at_login);

    // 首次运行走引导(库已自动预选); 之后库失效则打开设置定位到该配置; 一切就绪则呼出捕获窗
    let active = app.config.borrow().active_profile_id.clone();
    let has_vault = ensure_vault(&active);
    if !app.config.borrow().onboarded {
        web::open(app, Page::Onboarding);
    } else if !has_vault {
        ask_for_vault(&active);
    } else if !hidden {
        trigger_capture(&active, Summon::Show);
    }
    trace::log("entering message loop");
    message_loop();
}

/// 第二个进程: 让出前台权给老进程, 通知它呼出捕获窗
fn wake_running_instance() {
    unsafe {
        let host = FindWindowW(HOST_CLASS, std::ptr::null());
        if !host.is_null() {
            let mut pid = 0u32;
            GetWindowThreadProcessId(host, &mut pid);
            AllowSetForegroundWindow(pid);
            PostMessageW(host, WM_APP_SHOW, 0, 0);
        }
    }
}

fn message_loop() {
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

/// 出厂 profile 名跟随系统语言: 仅在"未引导 + 唯一的出厂 profile"时生效, 用户改过的名字不动
fn localize_fresh_profile_name(cfg: &mut AppConfig, system_language: &str) {
    if cfg.onboarded || cfg.profiles.len() != 1 || cfg.profiles[0].id != "default" {
        return;
    }
    let loc = resolve_locale(cfg.language, system_language);
    cfg.profiles[0].name = strings(loc).profile_default.to_string();
}

// ----------------------------------------------------------------------------
//  宿主窗口 - 隐藏的顶层窗口: 接收托盘回调、热键、TaskbarCreated 广播; 第二个进程靠类名找到它
// ----------------------------------------------------------------------------

fn create_host() {
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(host_proc),
            hInstance: hinst,
            lpszClassName: HOST_CLASS,
            ..std::mem::zeroed()
        };
        RegisterClassExW(&wc);
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            HOST_CLASS,
            w!("JotNet"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        );
        app().host.set(hwnd);
    }
}

unsafe extern "system" fn host_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if msg != 0 && msg == APP.with(|a| a.get().map(|a| a.taskbar_created.get()).unwrap_or(0)) {
            add_tray(); // Explorer 重启后托盘区是空的, 重新登记
            return 0;
        }
        match msg {
            tray::WM_TRAY => {
                on_tray_event(loword(lp as usize), wp);
                0
            }
            WM_HOTKEY => {
                let id = wp;
                let profile = app().hotkeys.borrow().get(id.wrapping_sub(1)).cloned();
                if let Some(profile) = profile {
                    trace::log("hotkey pressed");
                    trigger_capture(&profile, Summon::Toggle);
                }
                0
            }
            WM_APP_SHOW => {
                trace::log("woken by second instance");
                trigger_capture(&active_profile_id(), Summon::Show);
                0
            }
            WM_SETTINGCHANGE => {
                // 任务栏深浅色切换时广播 "ImmersiveColorSet"
                if super::util::from_wide_ptr(lp as *const u16, 64) == "ImmersiveColorSet" {
                    refresh_tray_icon();
                }
                DefWindowProcW(hwnd, msg, wp, lp)
            }
            WM_TIMER if wp == TIMER_TRAY_RETRY => {
                KillTimer(hwnd, TIMER_TRAY_RETRY);
                add_tray();
                0
            }
            WM_DESTROY => {
                tray::remove(hwnd);
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

fn on_tray_event(event: u32, anchor: WPARAM) {
    match event {
        tray::NIN_SELECT | tray::NIN_KEYSELECT => {
            trace::log("tray select");
            trigger_capture(&active_profile_id(), Summon::Toggle);
        }
        WM_LBUTTONDBLCLK => {
            if quick::is_visible() {
                quick::reassert_focus();
            }
        }
        WM_CONTEXTMENU => {
            let (x, y) = signed_xy(anchor);
            quick::hide();
            let s = current_strings();
            match menu::popup(app().host.get(), x, y, s) {
                Some(MenuCmd::Capture) => trigger_capture(&active_profile_id(), Summon::Show),
                Some(MenuCmd::Settings) => web::open(app(), Page::Settings { profile: None }),
                Some(MenuCmd::Course) => sys::open_url(AD_URL),
                Some(MenuCmd::Homepage) => sys::open_url(HOMEPAGE_URL),
                Some(MenuCmd::Github) => sys::open_url(GITHUB_URL),
                Some(MenuCmd::Quit) => unsafe {
                    DestroyWindow(app().host.get());
                },
                None => {}
            }
        }
        tray::NIN_BALLOONUSERCLICK => {
            if let Some(p) = app().balloon_target.borrow().as_ref() {
                sys::reveal_in_explorer(p);
            }
        }
        _ => {}
    }
}

// ----------------------------------------------------------------------------
//  托盘 / 快捷键
// ----------------------------------------------------------------------------

fn tip() -> String {
    current_strings().product.to_string()
}

/// 登记托盘图标; 开机自启时任务栏可能还没就绪, 失败则 2 秒后重试(Explorer 之后启动还会广播 TaskbarCreated)
fn add_tray() {
    let a = app();
    let icon = tray_icon(a.config.borrow().tray_icon.effective_preset(), dpi_of(std::ptr::null_mut()));
    if !tray::add(a.host.get(), icon.handle, &tip()) {
        trace::log("tray add failed, retry in 2s");
        unsafe { SetTimer(a.host.get(), TIMER_TRAY_RETRY, 2000, None) };
    }
    *a.tray_icon.borrow_mut() = Some(icon);
}

fn refresh_tray_icon() {
    let a = app();
    let icon = tray_icon(a.config.borrow().tray_icon.effective_preset(), dpi_of(std::ptr::null_mut()));
    tray::set_icon(a.host.get(), icon.handle);
    tray::set_tip(a.host.get(), &tip());
    *a.tray_icon.borrow_mut() = Some(icon); // 旧图标在 Shell 换图之后才释放
}

fn unregister_hotkeys() {
    let a = app();
    let old = a.hotkeys.borrow().len();
    for id in 1..=old as i32 {
        unsafe { UnregisterHotKey(a.host.get(), id) };
    }
    a.hotkeys.borrow_mut().clear();
}

/// 每次重注册先全清; 返回注册失败的 "名称 (按键)" 列表; notify=true 时失败另弹气泡
fn register_hotkeys(notify_failures: bool) -> Vec<String> {
    unregister_hotkeys();
    let a = app();
    let host = a.host.get();
    let mut ids = Vec::new();
    let mut failed = Vec::new();
    for p in a.config.borrow().profiles.iter().filter(|p| !p.hotkey.is_empty()) {
        let id = ids.len() as i32 + 1;
        let ok = parse_accelerator(&p.hotkey).is_some_and(|hk| unsafe { RegisterHotKey(host, id, hk.mods | MOD_NOREPEAT, hk.vk as u32) } != 0);
        if ok {
            ids.push(p.id.clone());
        } else {
            failed.push(format!("{} ({})", p.name, display_accelerator(&p.hotkey)));
        }
    }
    *a.hotkeys.borrow_mut() = ids;
    if notify_failures && !failed.is_empty() {
        let s = current_strings();
        notify(s.notify_hotkey_fail, &fill(s.notify_hotkey_fail_body, &[("keys", &failed.join(", "))]), None, true);
    }
    failed
}

// ----------------------------------------------------------------------------
//  捕获流程
// ----------------------------------------------------------------------------

fn active_profile_id() -> String {
    app().config.borrow().active_profile_id.clone()
}

fn locale() -> Locale {
    let a = app();
    resolve_locale(a.config.borrow().language, &a.system_language)
}

fn current_strings() -> &'static Strings {
    strings(locale())
}

/// profile 没有可用的库时尝试自动绑定; 绑定成功则落盘。返回 true = 有可用的库
fn ensure_vault(profile_id: &str) -> bool {
    let a = app();
    let mut cfg = a.config.borrow().clone();
    let idx = cfg.profile_index(profile_id);
    let p = &cfg.profiles[idx];
    if !p.vault_path.is_empty() && std::path::Path::new(&p.vault_path).exists() {
        return true;
    }
    if !seed_profile_vault(&mut cfg.profiles[idx], &detect_vaults()) {
        return false;
    }
    let _ = save_config(&a.data_dir, &cfg); // 是否已引导由引导流程决定, 这里只落盘自动探测到的库
    *a.config.borrow_mut() = cfg;
    true
}

fn ask_for_vault(profile_id: &str) {
    let s = current_strings();
    notify(s.notify_need_vault, s.notify_need_vault_body, None, true);
    web::open(app(), Page::Settings { profile: Some(profile_id.to_string()) });
}

fn trigger_capture(profile_id: &str, how: Summon) {
    if !ensure_vault(profile_id) {
        ask_for_vault(profile_id);
        return;
    }
    let (id, name) = {
        let cfg = app().config.borrow();
        let p = cfg.profile(profile_id);
        (p.id.clone(), p.name.clone())
    };
    *app().pending_profile.borrow_mut() = id;
    let s = current_strings();
    match how {
        Summon::Toggle => quick::toggle(&name, s.quick_hint, s.quick_placeholder),
        Summon::Show => quick::show(&name, s.quick_hint, s.quick_placeholder),
    }
}

/// 捕获窗按下 Enter 时调用; 返回 true 表示写入成功(捕获窗随即清空并收起)
fn submit_capture(text: &str) -> bool {
    let a = app();
    let profile = {
        let cfg = a.config.borrow();
        cfg.profile(&a.pending_profile.borrow()).clone()
    };
    let uses_clipboard = profile.content.prefix.contains("clipboard") || profile.content.suffix.contains("clipboard");
    let clipboard = if uses_clipboard { sys::clipboard_text() } else { String::new() };
    let ctx = TemplateContext { now: sys::local_now(), clipboard: &clipboard };
    let s = current_strings();
    match capture(&profile, text, &ctx) {
        Ok(r) => {
            let file = r.rel_file.rsplit('/').next().unwrap_or(&r.rel_file).to_string();
            trace::log(&format!("captured into {}", r.rel_file));
            notify(s.notify_saved, &file, Some(r.abs_path), false);
            true
        }
        Err(e) => {
            notify(s.notify_write_fail, &e.to_string(), None, true);
            false
        }
    }
}

fn notify(title: &str, body: &str, target: Option<PathBuf>, warn: bool) {
    let a = app();
    *a.balloon_target.borrow_mut() = target;
    let title = format!("{} · {title}", current_strings().product);
    tray::balloon(a.host.get(), &title, body, warn);
}

// ----------------------------------------------------------------------------
//  网页界面的宿主接口 - 设置窗与引导只认识 UiHost, 不认识 App 的内部
// ----------------------------------------------------------------------------

impl UiHost for App {
    fn config(&self) -> AppConfig {
        self.config.borrow().clone()
    }

    fn system_language(&self) -> &str {
        &self.system_language
    }

    fn data_dir(&self) -> &std::path::Path {
        &self.data_dir
    }

    /// 唯一的配置应用路径: 归一 → 原子写入 → 开机自启 → 快捷键 → 托盘; 返回注册失败的快捷键
    fn apply(&self, next: AppConfig) -> Vec<String> {
        let mut cfg = renormalize(&next);
        cfg.onboarded = true;
        let _ = save_config(&self.data_dir, &cfg);
        *self.config.borrow_mut() = cfg;
        autostart::sync(self.config.borrow().launch_at_login);
        let failed = register_hotkeys(true);
        refresh_tray_icon();
        failed
    }

    /// 引导完成: 应用配置, 并用气泡告诉用户按哪个键开始记录(同 v8 finishOnboarding)
    fn finish_onboarding(&self, next: AppConfig) {
        self.apply(next);
        let s = current_strings();
        let hotkey = self.config.borrow().profile(&active_profile_id()).hotkey.clone();
        let body = if hotkey.is_empty() {
            s.notify_done_body_no_key.to_string()
        } else {
            fill(s.notify_done_body, &[("key", &display_accelerator(&hotkey))])
        };
        notify(s.notify_done, &body, None, false);
    }

    /// 录制快捷键期间注销全局快捷键, 结束后静默重注册(失败已在保存时提示过)
    fn suspend_hotkeys(&self, on: bool) {
        if on {
            unregister_hotkeys();
        } else {
            register_hotkeys(false);
        }
    }

    fn open_course(&self) {
        sys::open_url(AD_URL);
    }

    fn detect_vaults(&self) -> Vec<VaultInfo> {
        detect_vaults()
    }

    fn detect_daily(&self, vault: &str) -> DailyNoteSettings {
        detect_daily_note_settings(vault)
    }
}
