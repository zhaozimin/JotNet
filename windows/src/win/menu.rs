//! [INPUT]: 依赖 windows-sys 的 WindowsAndMessaging 菜单 API, ../engine/i18n 的 Strings, ./util 的 wide
//! [OUTPUT]: 对外提供 MenuCmd 与 popup(host, x, y, strings) — 弹出托盘右键菜单并返回所选命令
//! [POS]: win 层的托盘右键菜单。v8 用无边框网页窗自绘玻璃菜单; 这里回归系统原生菜单, 课程/主页/GitHub 外链保留为菜单项
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, MF_SEPARATOR, MF_STRING, PostMessageW, SetForegroundWindow, SetMenuDefaultItem,
    TPM_BOTTOMALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenuEx, WM_NULL,
};

use super::util::wide;
use crate::engine::i18n::Strings;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuCmd {
    Capture = 1,
    Settings,
    Course,
    Homepage,
    Github,
    Quit,
}

impl MenuCmd {
    fn from_id(id: i32) -> Option<Self> {
        [MenuCmd::Capture, MenuCmd::Settings, MenuCmd::Course, MenuCmd::Homepage, MenuCmd::Github, MenuCmd::Quit].into_iter().find(|c| *c as i32 == id)
    }
}

/// 在 (x, y) 弹出菜单; 用户点空白处关闭时返回 None
pub fn popup(host: HWND, x: i32, y: i32, s: &Strings) -> Option<MenuCmd> {
    unsafe {
        let menu = CreatePopupMenu();
        let item = |cmd: MenuCmd, text: &str| {
            let t = wide(text);
            AppendMenuW(menu, MF_STRING, cmd as usize, t.as_ptr());
        };
        let sep = || {
            AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        };
        item(MenuCmd::Capture, s.menu_capture);
        item(MenuCmd::Settings, s.menu_settings);
        sep();
        item(MenuCmd::Course, s.menu_course);
        item(MenuCmd::Homepage, s.menu_homepage);
        item(MenuCmd::Github, s.menu_github);
        sep();
        item(MenuCmd::Quit, s.menu_quit);
        SetMenuDefaultItem(menu, MenuCmd::Capture as u32, 0);

        // 文档要求: 弹菜单前把宿主窗设为前台, 否则点别处时菜单不会消失
        SetForegroundWindow(host);
        let id = TrackPopupMenuEx(menu, TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_BOTTOMALIGN, x, y, host, std::ptr::null());
        PostMessageW(host, WM_NULL, 0, 0);
        DestroyMenu(menu);
        MenuCmd::from_id(id)
    }
}
