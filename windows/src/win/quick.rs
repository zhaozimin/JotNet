//! [INPUT]: 依赖 windows-sys 的 WindowsAndMessaging / Gdi / Dwm / HiDpi / Shell(子类化) / KeyboardAndMouse, ./util ./icon ./sys ./trace
//! [OUTPUT]: 对外提供 create(submit) / show(title, hint, placeholder) / hide() / toggle(...) / reassert_focus() / is_visible() / refresh_theme()
//! [POS]: win 层的捕获窗, 热路径的终点: 快捷键或托盘 → show → 用户打字 → Enter → submit 回调。窗口启动时预先建好并隐藏, 呼出只是 ShowWindow
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use std::cell::{Cell, RefCell};
use std::time::Instant;

use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows_sys::Win32::UI::Controls::{EM_GETRECT, EM_GETSEL, EM_REPLACESEL, EM_SETLIMITTEXT, EM_SETMARGINS, EM_SETSEL};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, SetFocus, VK_CONTROL, VK_ESCAPE, VK_RETURN, VK_SHIFT};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::w;

use super::icon::{Icon, logo_icon};
use super::sys::apps_dark;
use super::trace;
use super::util::{Font, dpi_of, message_font, rgb, scale, send, set_text, wide, window_text};

// ============================================================================
//  quick - 捕获窗
//
//  外观: 无标题栏的置顶小窗(不进任务栏与 Alt+Tab), Win11 圆角, 跟随系统深浅色。
//        顶部 = 金星 logo + 配置名 + 操作提示, 下方 = 多行输入框(原生 EDIT, 自带输入法支持)。
//  键盘: Enter 保存 · Shift+Enter 换行 · Esc 取消并清空 · Ctrl+A 全选 · Ctrl+Backspace 删词。
//  焦点: 呼出后 SETTLE_MS 内的失焦视为"焦点交接抖动"(点托盘时任务栏会短暂夺回前台),
//        不立即收窗, 而是到点复查一次并夺回焦点; 夺不回再收起。超过 SETTLE_MS 的失焦立即收起。
//  草稿: 因失焦收起时保留已输入文字; Esc 或保存成功才清空(v8 每次呼出都清空, 误点即丢)。
// ============================================================================

const W: i32 = 600;
const H: i32 = 220;
const PAD: i32 = 18;
const HEADER_H: i32 = 48;
const SETTLE_MS: u128 = 500;
const TIMER_SETTLE: usize = 1;
const SUBCLASS_ID: usize = 1;

struct Palette {
    bg: COLORREF,
    text: COLORREF,
    hint: COLORREF,
    divider: COLORREF,
    placeholder: COLORREF,
}

const LIGHT: Palette = Palette { bg: rgb(255, 255, 255), text: rgb(28, 28, 30), hint: rgb(142, 142, 147), divider: rgb(229, 229, 234), placeholder: rgb(174, 174, 178) };
const DARK: Palette = Palette { bg: rgb(31, 31, 31), text: rgb(242, 242, 247), hint: rgb(142, 142, 147), divider: rgb(58, 58, 60), placeholder: rgb(99, 99, 102) };

struct Quick {
    hwnd: HWND,
    edit: HWND,
    dpi: u32,
    dark: bool,
    win11: bool,
    title: Vec<u16>,
    hint: Vec<u16>,
    placeholder: Vec<u16>,
    font_title: Font,
    font_hint: Font,
    font_edit: Font,
    logo: Icon,
    brush: HBRUSH,
    submit: fn(&str) -> bool,
}

impl Quick {
    fn palette(&self) -> &'static Palette {
        if self.dark { &DARK } else { &LIGHT }
    }
}

thread_local! {
    static Q: RefCell<Option<Quick>> = const { RefCell::new(None) };
    static SHOWN_AT: Cell<Option<Instant>> = const { Cell::new(None) };
    static HIDDEN_AT: Cell<Option<Instant>> = const { Cell::new(None) };
    static COMPOSING: Cell<bool> = const { Cell::new(false) };
    /// show() 自己移动窗口期间为 true: 跨显示器引起的 WM_DPICHANGED 不采用系统建议尺寸
    static POSITIONING: Cell<bool> = const { Cell::new(false) };
}

fn handles() -> Option<(HWND, HWND)> {
    Q.with(|q| q.try_borrow().ok().and_then(|q| q.as_ref().map(|q| (q.hwnd, q.edit))))
}

fn elapsed_ms(at: &'static std::thread::LocalKey<Cell<Option<Instant>>>) -> u128 {
    at.with(|c| c.get()).map(|t| t.elapsed().as_millis()).unwrap_or(u128::MAX)
}

// ----------------------------------------------------------------------------
//  创建 - 启动时调用一次, 窗口常驻隐藏
// ----------------------------------------------------------------------------

pub fn create(submit: fn(&str) -> bool) {
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let class = w!("JotNet.Quick");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst,
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            lpszClassName: class,
            ..std::mem::zeroed()
        };
        RegisterClassExW(&wc);
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            class,
            w!("JotNet"),
            WS_POPUP | WS_CLIPCHILDREN,
            0,
            0,
            W,
            H,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        );
        let edit = CreateWindowExW(
            0,
            w!("EDIT"),
            std::ptr::null(),
            WS_CHILD | WS_VISIBLE | (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32,
            0,
            0,
            0,
            0,
            hwnd,
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        );
        send(edit, EM_SETLIMITTEXT, 0, 0);
        SetWindowSubclass(edit, Some(edit_proc), SUBCLASS_ID, 0);

        // Win11 圆角 + 细边框; Win10 不支持该属性(返回失败), 改用经典投影
        let pref = DWMWCP_ROUND;
        let win11 = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE as u32, &pref as *const _ as *const _, 4) >= 0;
        if !win11 {
            SetClassLongPtrW(hwnd, GCL_STYLE, (CS_HREDRAW | CS_VREDRAW | CS_DROPSHADOW) as isize);
        }

        let dpi = dpi_of(hwnd);
        let dark = apps_dark();
        Q.with(|q| {
            *q.borrow_mut() = Some(Quick {
                hwnd,
                edit,
                dpi,
                dark,
                win11,
                title: wide(""),
                hint: wide(""),
                placeholder: wide(""),
                font_title: message_font(dpi, 14, true),
                font_hint: message_font(dpi, 12, false),
                font_edit: message_font(dpi, 16, false),
                logo: logo_icon(scale(18, dpi) as u32),
                brush: CreateSolidBrush(if dark { DARK.bg } else { LIGHT.bg }),
                submit,
            })
        });
        apply_fonts_and_colors();
    }
}

/// 字体 / 画刷 / 边框色变化后同步给子控件与 DWM(不持有借用时调用)
fn apply_fonts_and_colors() {
    let Some((hwnd, edit, font, border, win11)) =
        Q.with(|q| q.borrow().as_ref().map(|q| (q.hwnd, q.edit, q.font_edit.0, q.palette().divider, q.win11)))
    else {
        return;
    };
    unsafe {
        send(edit, WM_SETFONT, font as WPARAM, 1);
        let m = scale(2, dpi_of(hwnd)) as usize;
        send(edit, EM_SETMARGINS, (EC_LEFTMARGIN | EC_RIGHTMARGIN) as WPARAM, (m | (m << 16)) as LPARAM);
        if win11 {
            DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR as u32, &border as *const _ as *const _, 4);
        }
        InvalidateRect(hwnd, std::ptr::null(), 1);
    }
}

/// DPI 变了就按新 DPI 重建字体与 logo; 旧字体等输入框换上新字体之后才释放
fn apply_dpi(dpi: u32) {
    let old = Q.with(|q| {
        let mut q = q.borrow_mut();
        let q = q.as_mut()?;
        if q.dpi == dpi {
            return None;
        }
        q.dpi = dpi;
        q.logo = logo_icon(scale(18, dpi) as u32);
        Some((
            std::mem::replace(&mut q.font_title, message_font(dpi, 14, true)),
            std::mem::replace(&mut q.font_hint, message_font(dpi, 12, false)),
            std::mem::replace(&mut q.font_edit, message_font(dpi, 16, false)),
        ))
    });
    if old.is_some() {
        apply_fonts_and_colors();
    }
}

/// 系统深浅色切换后刷新配色
pub fn refresh_theme() {
    let dark = apps_dark();
    let changed = Q.with(|q| {
        let mut q = q.borrow_mut();
        let Some(q) = q.as_mut() else { return false };
        if q.dark == dark {
            return false;
        }
        q.dark = dark;
        unsafe {
            DeleteObject(q.brush);
            q.brush = CreateSolidBrush(q.palette().bg);
        }
        true
    });
    if changed {
        apply_fonts_and_colors();
    }
}

// ----------------------------------------------------------------------------
//  呼出 / 收起
// ----------------------------------------------------------------------------

pub fn is_visible() -> bool {
    handles().is_some_and(|(h, _)| unsafe { IsWindowVisible(h) } != 0)
}

/// 托盘单击 / 快捷键: 可见则收起; 刚收起(失焦收窗与这次点击是同一个动作)则不重开
pub fn toggle(title: &str, hint: &str, placeholder: &str) {
    if is_visible() {
        if elapsed_ms(&SHOWN_AT) < SETTLE_MS {
            reassert_focus(); // 双击托盘的第二击: 保持打开并夺回焦点
        } else {
            hide();
        }
        return;
    }
    if elapsed_ms(&HIDDEN_AT) < 300 {
        return;
    }
    show(title, hint, placeholder);
}

pub fn show(title: &str, hint: &str, placeholder: &str) {
    let Some((hwnd, edit)) = handles() else { return };
    Q.with(|q| {
        if let Some(q) = q.borrow_mut().as_mut() {
            q.title = wide(title);
            q.hint = wide(hint);
            q.placeholder = wide(placeholder);
        }
    });
    unsafe {
        // 出现在鼠标所在的显示器, 水平居中、略高于垂直中线
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(mon, &mut mi);
        let (mut dx, mut dy) = (96u32, 96u32);
        GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        apply_dpi(dx);
        let (w, h) = (scale(W, dx), scale(H, dx));
        let wa = mi.rcWork;
        let x = wa.left + (wa.right - wa.left - w) / 2;
        let y = wa.top + (wa.bottom - wa.top - h) * 38 / 100;
        POSITIONING.with(|c| c.set(true));
        SetWindowPos(hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE);
        POSITIONING.with(|c| c.set(false));
        layout(hwnd); // 尺寸未变时不会收到 WM_SIZE, 首次呼出也要摆好输入框

        SHOWN_AT.with(|c| c.set(Some(Instant::now())));
        ShowWindow(hwnd, SW_SHOW);
        let fg = force_foreground(hwnd, edit);
        let len = send(edit, WM_GETTEXTLENGTH, 0, 0) as usize;
        send(edit, EM_SETSEL, len, len as LPARAM);
        InvalidateRect(hwnd, std::ptr::null(), 1);
        trace::log(&format!("quick shown, foreground={fg}"));
    }
}

/// 收起但保留草稿
pub fn hide() {
    let Some((hwnd, _)) = handles() else { return };
    unsafe {
        KillTimer(hwnd, TIMER_SETTLE);
        if IsWindowVisible(hwnd) != 0 {
            HIDDEN_AT.with(|c| c.set(Some(Instant::now())));
            ShowWindow(hwnd, SW_HIDE);
        }
    }
}

/// 清空草稿并收起(Esc 与保存成功)
fn clear_and_hide() {
    if let Some((_, edit)) = handles() {
        set_text(edit, "");
    }
    hide();
}

pub fn reassert_focus() {
    if let Some((hwnd, edit)) = handles() {
        let ok = force_foreground(hwnd, edit);
        trace::log(&format!("quick reassert, foreground={ok}"));
    }
}

/// 把捕获窗推到前台并让输入框获得键盘焦点。
/// 快捷键与托盘点击都赋予本进程前台权; 万一被系统拦截, 临时挂接前台线程的输入队列再试一次。
fn force_foreground(hwnd: HWND, edit: HWND) -> bool {
    unsafe {
        SetForegroundWindow(hwnd);
        if GetForegroundWindow() != hwnd {
            let fg = GetForegroundWindow();
            let fg_thread = GetWindowThreadProcessId(fg, std::ptr::null_mut());
            let me = GetCurrentThreadId();
            if fg_thread != 0 && fg_thread != me {
                AttachThreadInput(me, fg_thread, 1);
                BringWindowToTop(hwnd);
                SetForegroundWindow(hwnd);
                AttachThreadInput(me, fg_thread, 0);
            }
        }
        SetFocus(edit);
        GetForegroundWindow() == hwnd
    }
}

fn submit_current() {
    let Some((_, edit)) = handles() else { return };
    let text = window_text(edit).replace("\r\n", "\n");
    if text.trim().is_empty() {
        clear_and_hide();
        return;
    }
    let Some(submit) = Q.with(|q| q.borrow().as_ref().map(|q| q.submit)) else { return };
    if submit(text.trim()) {
        clear_and_hide();
    }
}

// ----------------------------------------------------------------------------
//  窗口过程
// ----------------------------------------------------------------------------

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                paint(hwnd);
                0
            }
            WM_SIZE => {
                layout(hwnd);
                0
            }
            WM_CTLCOLOREDIT => {
                let colors = Q.with(|q| q.try_borrow().ok().and_then(|q| q.as_ref().map(|q| (q.palette().text, q.palette().bg, q.brush))));
                match colors {
                    Some((fg, bg, brush)) => {
                        SetTextColor(wp as HDC, fg);
                        SetBkColor(wp as HDC, bg);
                        brush as LRESULT
                    }
                    None => DefWindowProcW(hwnd, msg, wp, lp),
                }
            }
            WM_COMMAND if (wp >> 16) as u32 == EN_CHANGE => {
                if let Some((_, edit)) = handles() {
                    InvalidateRect(edit, std::ptr::null(), 1); // 占位文字随空/非空切换
                }
                0
            }
            WM_ACTIVATE => {
                if (wp & 0xFFFF) as u32 == WA_INACTIVE {
                    let since = elapsed_ms(&SHOWN_AT);
                    if since < SETTLE_MS {
                        SetTimer(hwnd, TIMER_SETTLE, (SETTLE_MS - since) as u32 + 20, None);
                    } else {
                        hide();
                    }
                } else if let Some((_, edit)) = handles() {
                    SetFocus(edit);
                }
                0
            }
            WM_TIMER if wp == TIMER_SETTLE => {
                KillTimer(hwnd, TIMER_SETTLE);
                if IsWindowVisible(hwnd) != 0 && GetForegroundWindow() != hwnd {
                    reassert_focus();
                    if GetForegroundWindow() != hwnd {
                        hide();
                    }
                }
                0
            }
            WM_DPICHANGED => {
                apply_dpi((wp & 0xFFFF) as u32);
                if !POSITIONING.with(|c| c.get()) {
                    let r = &*(lp as *const RECT);
                    SetWindowPos(hwnd, std::ptr::null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
                }
                0
            }
            WM_SETTINGCHANGE | WM_THEMECHANGED => {
                refresh_theme();
                DefWindowProcW(hwnd, msg, wp, lp)
            }
            WM_CLOSE => {
                hide();
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

fn layout(hwnd: HWND) {
    let Some((_, edit)) = handles() else { return };
    unsafe {
        let dpi = dpi_of(hwnd);
        let mut rc: RECT = std::mem::zeroed();
        GetClientRect(hwnd, &mut rc);
        let (pad, top) = (scale(PAD, dpi), scale(HEADER_H + 10, dpi));
        MoveWindow(edit, pad, top, rc.right - pad * 2, rc.bottom - top - pad, 1);
    }
}

fn paint(hwnd: HWND) {
    unsafe {
        let mut ps: PAINTSTRUCT = std::mem::zeroed();
        let hdc = BeginPaint(hwnd, &mut ps);
        Q.with(|q| {
            let Ok(q) = q.try_borrow() else { return };
            let Some(q) = q.as_ref() else { return };
            let p = q.palette();
            let dpi = q.dpi;
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            FillRect(hdc, &rc, q.brush);
            if !q.win11 {
                // Win10 没有 DWM 细边框, 自绘 1px 描边让白窗在白背景上也有轮廓
                let pen = CreatePen(PS_SOLID, 1, p.divider);
                let old_pen = SelectObject(hdc, pen);
                let old_brush = SelectObject(hdc, GetStockObject(NULL_BRUSH));
                Rectangle(hdc, 0, 0, rc.right, rc.bottom);
                SelectObject(hdc, old_brush);
                SelectObject(hdc, old_pen);
                DeleteObject(pen);
            }

            let pad = scale(PAD, dpi);
            let header_h = scale(HEADER_H, dpi);
            let logo = scale(18, dpi);
            DrawIconEx(hdc, pad, (header_h - logo) / 2 + scale(2, dpi), q.logo.handle, logo, logo, 0, std::ptr::null_mut(), DI_NORMAL);

            SetBkMode(hdc, TRANSPARENT as i32);
            let mut title_rc = RECT { left: pad + logo + scale(8, dpi), top: 0, right: rc.right / 2 + scale(60, dpi), bottom: header_h + scale(4, dpi) };
            SelectObject(hdc, q.font_title.0);
            SetTextColor(hdc, p.text);
            DrawTextW(hdc, q.title.as_ptr(), -1, &mut title_rc, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX);

            let mut hint_rc = RECT { left: rc.right / 2 - scale(40, dpi), top: 0, right: rc.right - pad, bottom: header_h + scale(4, dpi) };
            SelectObject(hdc, q.font_hint.0);
            SetTextColor(hdc, p.hint);
            DrawTextW(hdc, q.hint.as_ptr(), -1, &mut hint_rc, DT_SINGLELINE | DT_VCENTER | DT_RIGHT | DT_END_ELLIPSIS | DT_NOPREFIX);

            let pen = CreatePen(PS_SOLID, 1, p.divider);
            let old = SelectObject(hdc, pen);
            let y = header_h + scale(4, dpi);
            MoveToEx(hdc, pad, y, std::ptr::null_mut());
            LineTo(hdc, rc.right - pad, y);
            SelectObject(hdc, old);
            DeleteObject(pen);
        });
        EndPaint(hwnd, &ps);
    }
}

// ----------------------------------------------------------------------------
//  输入框子类化: 键盘契约 + 占位文字
// ----------------------------------------------------------------------------

unsafe extern "system" fn edit_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _id: usize, _data: usize) -> LRESULT {
    unsafe {
        let shift = GetKeyState(VK_SHIFT as i32) < 0;
        let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
        match msg {
            WM_KEYDOWN if wp == VK_RETURN as usize && !shift => {
                submit_current();
                0
            }
            WM_KEYDOWN if wp == VK_ESCAPE as usize => {
                clear_and_hide();
                0
            }
            WM_KEYDOWN if ctrl && wp == 'A' as usize => {
                send(hwnd, EM_SETSEL, 0, -1);
                0
            }
            // 吞掉上述按键随后产生的字符, 避免多插一行或响铃
            WM_CHAR if (wp == '\r' as usize && !shift) || wp == 0x1B || wp == 0x01 => 0,
            WM_CHAR if wp == 0x7F => {
                delete_prev_word(hwnd);
                0
            }
            WM_IME_STARTCOMPOSITION | WM_IME_ENDCOMPOSITION => {
                COMPOSING.with(|c| c.set(msg == WM_IME_STARTCOMPOSITION));
                InvalidateRect(hwnd, std::ptr::null(), 1);
                DefSubclassProc(hwnd, msg, wp, lp)
            }
            WM_PAINT => {
                let r = DefSubclassProc(hwnd, msg, wp, lp);
                paint_placeholder(hwnd);
                r
            }
            _ => DefSubclassProc(hwnd, msg, wp, lp),
        }
    }
}

fn paint_placeholder(edit: HWND) {
    if COMPOSING.with(|c| c.get()) || send(edit, WM_GETTEXTLENGTH, 0, 0) > 0 {
        return;
    }
    Q.with(|q| {
        let Ok(q) = q.try_borrow() else { return };
        let Some(q) = q.as_ref() else { return };
        unsafe {
            let mut rc: RECT = std::mem::zeroed();
            send(edit, EM_GETRECT, 0, &mut rc as *mut RECT as LPARAM);
            let hdc = GetDC(edit);
            let old = SelectObject(hdc, q.font_edit.0);
            SetBkMode(hdc, TRANSPARENT as i32);
            SetTextColor(hdc, q.palette().placeholder);
            DrawTextW(hdc, q.placeholder.as_ptr(), -1, &mut rc, DT_LEFT | DT_TOP | DT_WORDBREAK | DT_NOPREFIX);
            SelectObject(hdc, old);
            ReleaseDC(edit, hdc);
        }
    });
}

/// Ctrl+Backspace: 删除光标前的一个词(EDIT 控件默认会插入一个方块字符)
fn delete_prev_word(edit: HWND) {
    let (mut start, mut end) = (0u32, 0u32);
    send(edit, EM_GETSEL, &mut start as *mut u32 as WPARAM, &mut end as *mut u32 as LPARAM);
    if start == end {
        let text: Vec<u16> = window_text(edit).encode_utf16().collect();
        let mut i = (start as usize).min(text.len());
        let is_space = |c: u16| c == b' ' as u16 || c == b'\t' as u16 || c == b'\n' as u16 || c == b'\r' as u16;
        while i > 0 && is_space(text[i - 1]) {
            i -= 1;
        }
        while i > 0 && !is_space(text[i - 1]) {
            i -= 1;
        }
        send(edit, EM_SETSEL, i, end as LPARAM);
    }
    let empty = [0u16];
    send(edit, EM_REPLACESEL, 1, empty.as_ptr() as LPARAM);
}
