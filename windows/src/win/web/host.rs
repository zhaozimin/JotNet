//! [INPUT]: 依赖 ./loader ./assets ./bridge, webview2-com 的控件与事件回调, windows 的 Win32 窗口 API, ../icon 的 app_icon, ../sys 的 apps_dark/open_url, ../../engine 的 UiHost/i18n
//! [OUTPUT]: 对外提供 open(host, page)
//! [POS]: web 模块的窗口宿主: 一个原生顶层窗口承载 WebView2 控件; 负责窗口尺寸/DPI/深浅色、控件生命周期、事件接线与安全护栏
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use std::cell::{Cell, RefCell};

use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, Interface, PWSTR, w};

use super::loader::{self, LoadError};
use super::{Page, assets, bridge};
use crate::engine::bridge::UiHost;
use crate::engine::i18n::{Strings, resolve_locale, strings};
use crate::win::icon::{Icon, app_icon};
use crate::win::{sys, trace};

// ============================================================================
//  host - 网页窗口
//
//  生命周期: open → 原生窗口立即出现(背景色与页面一致, 不闪白) → 异步创建浏览器环境
//            → 控件 → 注入 window.quickly → 导航到内存中的页面。
//            关窗即关闭控件并释放环境, msedgewebview2 进程随之退出, 内存回到基线。
//  护栏: 只允许 https://jotnet.local/ 内导航(外链交给系统浏览器)、禁止弹新窗口、
//        关闭开发者工具/右键菜单/缩放/浏览器快捷键(F5、Ctrl+P 等)/自动填充。
//  重入: 状态在 thread_local RefCell 中, 一律 try_borrow; 调用宿主(App)或 WebView2 前先释放借用。
// ============================================================================

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Settings,
    Onboarding,
}

impl Kind {
    /// 客户区逻辑尺寸(96 DPI), 与 v8 的窗口尺寸一致
    fn client_size(self) -> (i32, i32) {
        match self {
            Kind::Settings => (700, 720),
            Kind::Onboarding => (620, 680),
        }
    }

    fn style(self) -> WINDOW_STYLE {
        match self {
            // 设置窗: 宽固定、高可拉(配置页较长)
            Kind::Settings => WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_THICKFRAME,
            Kind::Onboarding => WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
        }
    }
}

const SETTINGS_MIN_HEIGHT: i32 = 460;

struct Web {
    host: &'static dyn UiHost,
    hwnd: HWND,
    kind: Kind,
    url: String,
    env: Option<ICoreWebView2Environment>,
    controller: Option<ICoreWebView2Controller>,
    webview: Option<ICoreWebView2>,
    _icons: (Icon, Icon),
}

thread_local! {
    static W: RefCell<Option<Web>> = const { RefCell::new(None) };
    static CLASS_READY: Cell<bool> = const { Cell::new(false) };
}

fn with<R>(f: impl FnOnce(&mut Web) -> R) -> Option<R> {
    W.with(|w| w.try_borrow_mut().ok().and_then(|mut w| w.as_mut().map(f)))
}

fn host_strings(host: &dyn UiHost) -> &'static Strings {
    strings(resolve_locale(host.config().language, host.system_language()))
}

// ----------------------------------------------------------------------------
//  打开
// ----------------------------------------------------------------------------

pub fn open(host: &'static dyn UiHost, page: Page) {
    let (kind, url) = match &page {
        Page::Settings { profile } => {
            let query = profile.as_deref().map(|id| format!("profile={}", encode(id))).unwrap_or_default();
            (Kind::Settings, assets::url("settings.html", &query))
        }
        Page::Onboarding => (Kind::Onboarding, assets::url("onboarding.html", "")),
    };

    // 已打开: 同为设置窗且指定了配置就换到那一页, 否则只前置
    if let Some((hwnd, same, webview)) = with(|w| (w.hwnd, w.kind == kind, w.webview.clone())) {
        if same && matches!(page, Page::Settings { profile: Some(_) }) {
            with(|w| w.url = url.clone());
            if let Some(wv) = webview {
                unsafe {
                    let _ = wv.Navigate(&HSTRING::from(url));
                }
            }
        }
        unsafe {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
        return;
    }

    if let Err(e) = loader::ensure(host.data_dir()) {
        trace::log(&format!("webview2 unavailable: {e:?}"));
        if matches!(e, LoadError::NoRuntime) {
            sys::open_url(loader::RUNTIME_DOWNLOAD_URL);
        }
        let s = host_strings(host);
        unsafe {
            MessageBoxW(None, &HSTRING::from(s.webview_missing), &HSTRING::from(s.product), MB_ICONINFORMATION);
        }
        return;
    }
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); // WebView2 要求 STA; 重复调用无害
    }
    let Some((hwnd, icons)) = create_window(kind, host) else { return };
    W.with(|w| {
        *w.borrow_mut() = Some(Web { host, hwnd, kind, url, env: None, controller: None, webview: None, _icons: icons });
    });
    trace::log("web window shown, creating environment");
    start_environment(host);
}

/// 配置 id 只含字母数字与 -_, 其余字符按百分号编码放进 query
fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

fn background(dark: bool) -> (COLORREF, COREWEBVIEW2_COLOR) {
    // 与 web/style.css 的 --background 一致: 浅色 #f2f2f7, 深色 #000000
    if dark {
        (COLORREF(0x000000), COREWEBVIEW2_COLOR { A: 255, R: 0, G: 0, B: 0 })
    } else {
        (COLORREF(0x00F7F2F2), COREWEBVIEW2_COLOR { A: 255, R: 242, G: 242, B: 247 })
    }
}

fn create_window(kind: Kind, host: &dyn UiHost) -> Option<(HWND, (Icon, Icon))> {
    unsafe {
        let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
        if !CLASS_READY.with(Cell::get) {
            let wc = WNDCLASSW {
                lpfnWndProc: Some(wndproc),
                hInstance: hinst,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: w!("JotNet.Web"),
                ..Default::default()
            };
            RegisterClassW(&wc);
            CLASS_READY.with(|c| c.set(true));
        }

        // 出现在鼠标所在显示器的工作区中央, 高度不超过工作区
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(mon, &mut mi);
        let (mut dpi, mut dpi_y) = (96u32, 96u32);
        let _ = GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y);
        let (cw, ch) = kind.client_size();
        let mut rc = RECT { left: 0, top: 0, right: cw * dpi as i32 / 96, bottom: ch * dpi as i32 / 96 };
        let _ = AdjustWindowRectExForDpi(&mut rc, kind.style(), false, WINDOW_EX_STYLE(0), dpi);
        let wa = mi.rcWork;
        let (w, h) = (rc.right - rc.left, (rc.bottom - rc.top).min(wa.bottom - wa.top));
        let x = wa.left + (wa.right - wa.left - w) / 2;
        let y = wa.top + (wa.bottom - wa.top - h) / 2;

        let title = HSTRING::from(host_strings(host).product);
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), w!("JotNet.Web"), &title, kind.style(), x, y, w, h, None, None, Some(hinst), None).ok()?;
        apply_theme(hwnd);
        let icons = (app_icon(16 * dpi as i32 / 96), app_icon(32 * dpi as i32 / 96));
        SendMessageW(hwnd, WM_SETICON, Some(WPARAM(ICON_SMALL as usize)), Some(LPARAM(icons.0.handle as isize)));
        SendMessageW(hwnd, WM_SETICON, Some(WPARAM(ICON_BIG as usize)), Some(LPARAM(icons.1.handle as isize)));
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        Some((hwnd, icons))
    }
}

/// 深色模式下标题栏与页面背景一起变暗
fn apply_theme(hwnd: HWND) {
    let dark = sys::apps_dark();
    unsafe {
        let on = BOOL::from(dark);
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &on as *const BOOL as *const _, size_of::<BOOL>() as u32);
        let _ = InvalidateRect(Some(hwnd), None, true);
    }
    if let Some(Some(controller)) = with(|w| w.controller.clone())
        && let Ok(c2) = controller.cast::<ICoreWebView2Controller2>()
    {
        unsafe {
            let _ = c2.SetDefaultBackgroundColor(background(dark).1);
        }
    }
}

// ----------------------------------------------------------------------------
//  WebView2: 环境 → 控件 → 接线 → 导航
// ----------------------------------------------------------------------------

fn start_environment(host: &dyn UiHost) {
    let handler = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(|hr, env| {
        hr?;
        let env = env.ok_or_else(|| windows::core::Error::from(E_POINTER))?;
        trace::log("web environment ready");
        // 环境就绪前窗口已被关掉: 丢弃环境即可
        let Some(hwnd) = with(|w| {
            w.env = Some(env.clone());
            w.hwnd
        }) else {
            return Ok(());
        };
        let on_controller = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(|hr, controller| {
            hr?;
            setup(controller.ok_or_else(|| windows::core::Error::from(E_POINTER))?)
        }));
        unsafe { env.CreateCoreWebView2Controller(hwnd, &on_controller) }
    }));
    if let Err(e) = loader::create_environment(&host.data_dir().join("webview2"), &handler) {
        trace::log(&format!("create environment failed: {e:?}"));
    }
}

fn setup(controller: ICoreWebView2Controller) -> windows::core::Result<()> {
    trace::log("web controller ready");
    let Some(()) = with(|_| ()) else {
        unsafe { controller.Close()? }; // 控件就绪前窗口已关
        return Ok(());
    };
    unsafe {
        if let Ok(c2) = controller.cast::<ICoreWebView2Controller2>() {
            c2.SetDefaultBackgroundColor(background(sys::apps_dark()).1)?;
        }
        let webview = controller.CoreWebView2()?;
        let settings = webview.Settings()?;
        settings.SetAreDevToolsEnabled(false)?;
        settings.SetAreDefaultContextMenusEnabled(false)?;
        settings.SetIsZoomControlEnabled(false)?;
        settings.SetIsStatusBarEnabled(false)?;
        if let Ok(s3) = settings.cast::<ICoreWebView2Settings3>() {
            s3.SetAreBrowserAcceleratorKeysEnabled(false)?; // F5 / Ctrl+P / Ctrl+F 等不生效, 录制器能收到组合键
        }
        if let Ok(s4) = settings.cast::<ICoreWebView2Settings4>() {
            s4.SetIsGeneralAutofillEnabled(false)?;
            s4.SetIsPasswordAutosaveEnabled(false)?;
        }
        with(|w| {
            w.controller = Some(controller.clone());
            w.webview = Some(webview.clone());
        });
        fit_bounds();
        controller.SetIsVisible(true)?;
        controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC)?;

        let mut token = 0i64;
        webview.AddWebResourceRequestedFilter(&HSTRING::from(format!("{}*", assets::ORIGIN)), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
        webview.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(|_sender, args| {
                let (Some(args), Some(Some(env))) = (args, with(|w| w.env.clone())) else { return Ok(()) };
                assets::serve(&env, &args)
            })),
            &mut token,
        )?;
        webview.add_WebMessageReceived(
            &WebMessageReceivedEventHandler::create(Box::new(|sender, args| {
                let (Some(webview), Some(args)) = (sender, args) else { return Ok(()) };
                let mut p = PWSTR::null();
                args.WebMessageAsJson(&mut p)?;
                let text = CoTaskMemPWSTR::from(p).to_string();
                if let Some((host, hwnd)) = with(|w| (w.host, w.hwnd)) {
                    bridge::on_message(host, hwnd, &webview, &text);
                }
                Ok(())
            })),
            &mut token,
        )?;
        webview.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(|_sender, args| {
                let Some(args) = args else { return Ok(()) };
                let mut p = PWSTR::null();
                args.Uri(&mut p)?;
                let uri = CoTaskMemPWSTR::from(p).to_string();
                if !uri.starts_with(assets::ORIGIN) {
                    args.SetCancel(true)?;
                    if uri.starts_with("https://") || uri.starts_with("http://") {
                        sys::open_url(&uri);
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        webview.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(|_sender, _args| {
                trace::log("web page loaded");
                Ok(())
            })),
            &mut token,
        )?;
        webview.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(|_sender, args| {
                if let Some(args) = args {
                    args.SetHandled(true)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        webview.add_DocumentTitleChanged(
            &DocumentTitleChangedEventHandler::create(Box::new(|sender, _args| {
                let Some(webview) = sender else { return Ok(()) };
                let mut p = PWSTR::null();
                webview.DocumentTitle(&mut p)?;
                let title = CoTaskMemPWSTR::from(p).to_string();
                if let Some((hwnd, host)) = with(|w| (w.hwnd, w.host)) {
                    let text = format!("{} · {title}", host_strings(host).product);
                    let _ = SetWindowTextW(hwnd, &HSTRING::from(text));
                }
                Ok(())
            })),
            &mut token,
        )?;
        // 桥脚本登记完成后才导航, 保证页面脚本执行时 window.quickly 已存在
        webview.AddScriptToExecuteOnDocumentCreated(
            &HSTRING::from(bridge::SCRIPT),
            &AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(|_hr, _id| {
                if let Some((Some(webview), url)) = with(|w| (w.webview.clone(), w.url.clone())) {
                    trace::log("web navigating");
                    webview.Navigate(&HSTRING::from(url))?;
                }
                Ok(())
            })),
        )?;
    }
    Ok(())
}

fn fit_bounds() {
    if let Some((hwnd, Some(controller))) = with(|w| (w.hwnd, w.controller.clone())) {
        unsafe {
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let _ = controller.SetBounds(rc);
        }
    }
}

// ----------------------------------------------------------------------------
//  窗口过程
// ----------------------------------------------------------------------------

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_ERASEBKGND => {
                // 控件就绪前用与页面相同的底色填充, 避免白屏一闪
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let brush = CreateSolidBrush(background(sys::apps_dark()).0);
                FillRect(HDC(wp.0 as *mut _), &rc, brush);
                let _ = DeleteObject(brush.into());
                LRESULT(1)
            }
            WM_SIZE => {
                fit_bounds();
                LRESULT(0)
            }
            WM_SETFOCUS => {
                if let Some(Some(controller)) = with(|w| w.controller.clone()) {
                    let _ = controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
                }
                LRESULT(0)
            }
            WM_GETMINMAXINFO => {
                // 设置窗: 宽度锁定为 700 逻辑像素对应的窗口宽, 高度不低于 460
                if with(|w| w.kind) == Some(Kind::Settings) {
                    let dpi = GetDpiForWindow(hwnd);
                    let (cw, _) = Kind::Settings.client_size();
                    let mut rc = RECT { left: 0, top: 0, right: cw * dpi as i32 / 96, bottom: SETTINGS_MIN_HEIGHT * dpi as i32 / 96 };
                    let _ = AdjustWindowRectExForDpi(&mut rc, Kind::Settings.style(), false, WINDOW_EX_STYLE(0), dpi);
                    let info = &mut *(lp.0 as *mut MINMAXINFO);
                    info.ptMinTrackSize = POINT { x: rc.right - rc.left, y: rc.bottom - rc.top };
                    info.ptMaxTrackSize.x = rc.right - rc.left;
                }
                LRESULT(0)
            }
            WM_DPICHANGED => {
                let r = &*(lp.0 as *const RECT);
                let _ = SetWindowPos(hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
                LRESULT(0)
            }
            WM_SETTINGCHANGE => {
                apply_theme(hwnd); // 深浅色切换
                DefWindowProcW(hwnd, msg, wp, lp)
            }
            bridge::WM_WEB_PICK => {
                let path = bridge::pick_folder(hwnd);
                if let Some(Some(webview)) = with(|w| w.webview.clone()) {
                    bridge::reply(&webview, wp.0 as u64, Ok(serde_json::json!(path)));
                }
                LRESULT(0)
            }
            bridge::WM_WEB_CLOSE => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                let closed = W.with(|w| w.try_borrow_mut().ok().and_then(|mut w| w.take()));
                if let Some(web) = closed {
                    if let Some(controller) = &web.controller {
                        let _ = controller.Close();
                    }
                    web.host.suspend_hotkeys(false); // 录制中途关窗也要恢复全局快捷键
                    trace::log("web window closed");
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}
