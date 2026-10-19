//! [INPUT]: 依赖 windows-sys 的 Shell_NotifyIconW, ./util 的 copy_into
//! [OUTPUT]: 对外提供 add / set_icon / set_tip / remove / balloon, 及回调消息 WM_TRAY 与事件常量 NIN_SELECT/NIN_KEYSELECT/NIN_BALLOONUSERCLICK
//! [POS]: win 层的托盘图标, 纯菜单栏应用的唯一可见锚点; 事件分发在 app.rs, 本文件只负责与 Shell 对话
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIIF_INFO, NIIF_NOSOUND, NIIF_WARNING, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NIM_SETVERSION, NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{HICON, WM_APP};

use super::util::copy_into;

// ============================================================================
//  tray - Shell_NotifyIconW 的薄封装
//
//  使用 NOTIFYICON_VERSION_4: 左键单击 → NIN_SELECT, 键盘选中 → NIN_KEYSELECT,
//  右键 → WM_CONTEXTMENU, 点气泡 → NIN_BALLOONUSERCLICK。事件码在 LOWORD(lParam),
//  锚点坐标在 wParam。v8 把单击和双击都绑成"开/关切换", 双击就一开一关; 这里双击不另做处理。
// ============================================================================

pub const WM_TRAY: u32 = WM_APP + 1;
pub use windows_sys::Win32::UI::Shell::{NIN_BALLOONUSERCLICK, NIN_SELECT};
pub const NIN_KEYSELECT: u32 = NIN_SELECT | 1;

const ID: u32 = 1;

fn base(host: HWND) -> NOTIFYICONDATAW {
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = host;
    nid.uID = ID;
    nid
}

/// 添加托盘图标并切换到 VERSION_4 事件语义; Explorer 重启后再调用一次即可恢复
pub fn add(host: HWND, icon: HICON, tip: &str) -> bool {
    let mut nid = base(host);
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP;
    nid.uCallbackMessage = WM_TRAY;
    nid.hIcon = icon;
    copy_into(&mut nid.szTip, tip);
    unsafe {
        let ok = Shell_NotifyIconW(NIM_ADD, &nid) != 0;
        nid.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        Shell_NotifyIconW(NIM_SETVERSION, &nid);
        ok
    }
}

pub fn set_icon(host: HWND, icon: HICON) {
    let mut nid = base(host);
    nid.uFlags = NIF_ICON;
    nid.hIcon = icon;
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &nid) };
}

pub fn set_tip(host: HWND, tip: &str) {
    let mut nid = base(host);
    nid.uFlags = NIF_TIP | NIF_SHOWTIP;
    copy_into(&mut nid.szTip, tip);
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &nid) };
}

pub fn remove(host: HWND) {
    let nid = base(host);
    unsafe { Shell_NotifyIconW(NIM_DELETE, &nid) };
}

/// 托盘气泡(Win10/11 上显示为系统通知), 静音; warn=true 用警告图标
pub fn balloon(host: HWND, title: &str, body: &str, warn: bool) {
    let mut nid = base(host);
    nid.uFlags = NIF_INFO;
    copy_into(&mut nid.szInfoTitle, title);
    copy_into(&mut nid.szInfo, if body.is_empty() { " " } else { body });
    nid.dwInfoFlags = (if warn { NIIF_WARNING } else { NIIF_INFO }) | NIIF_NOSOUND;
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &nid) };
}
