//! [INPUT]: 依赖 windows-sys 的 SystemInformation / Globalization / DataExchange / Memory / Registry / Shell, ../engine 的 LocalTime, ./util 的 wide/from_wide
//! [OUTPUT]: 对外提供 local_now / ui_language / clipboard_text / apps_dark / taskbar_dark / open_url / reveal_in_explorer
//! [POS]: win 层对操作系统的只读查询与外部动作; engine 需要的时刻与剪贴板都从这里注入
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use windows_sys::Win32::Foundation::SYSTEMTIME;
use windows_sys::Win32::Globalization::{GetUserDefaultLocaleName, GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
use windows_sys::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard};
use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows_sys::Win32::System::Ole::CF_UNICODETEXT;
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows_sys::core::w;

use super::util::{from_wide, wide};
use crate::engine::time::LocalTime;

pub fn local_now() -> LocalTime {
    let mut st: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut st) };
    LocalTime::new(st.wYear as i32, st.wMonth as u32, st.wDay as u32, st.wHour as u32, st.wMinute as u32, st.wSecond as u32)
}

/// 用户界面语言的 BCP-47 名(如 "zh-CN"), 供 i18n 的"跟随系统"解析
pub fn ui_language() -> String {
    unsafe {
        let mut count = 0u32;
        let mut buf = [0u16; 256];
        let mut len = buf.len() as u32;
        if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, buf.as_mut_ptr(), &mut len) != 0 && buf[0] != 0 {
            return from_wide(&buf);
        }
        let mut loc = [0u16; 85];
        GetUserDefaultLocaleName(loc.as_mut_ptr(), loc.len() as i32);
        from_wide(&loc)
    }
}

/// 剪贴板中的 Unicode 文本; 无文本或被占用时返回空串
pub fn clipboard_text() -> String {
    unsafe {
        if IsClipboardFormatAvailable(CF_UNICODETEXT as u32) == 0 || OpenClipboard(std::ptr::null_mut()) == 0 {
            return String::new();
        }
        let mut out = String::new();
        let h = GetClipboardData(CF_UNICODETEXT as u32);
        if !h.is_null() {
            let p = GlobalLock(h) as *const u16;
            if !p.is_null() {
                let mut n = 0;
                while *p.add(n) != 0 {
                    n += 1;
                }
                out = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
                GlobalUnlock(h);
            }
        }
        CloseClipboard();
        out
    }
}

fn personalize_dword(name: &str) -> Option<u32> {
    let value = wide(name);
    let mut data = 0u32;
    let mut size = size_of::<u32>() as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            &mut data as *mut u32 as *mut _,
            &mut size,
        )
    };
    (rc == 0).then_some(data)
}

/// 应用是否使用深色模式(决定捕获窗配色)
pub fn apps_dark() -> bool {
    personalize_dword("AppsUseLightTheme") == Some(0)
}

/// 任务栏是否深色(决定单色托盘图标画白还是画黑)。Win10 默认深色任务栏
pub fn taskbar_dark() -> bool {
    personalize_dword("SystemUsesLightTheme") != Some(1)
}

pub fn open_url(url: &str) {
    let u = wide(url);
    unsafe { ShellExecuteW(std::ptr::null_mut(), w!("open"), u.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
}

/// 在资源管理器中定位并选中文件
pub fn reveal_in_explorer(path: &std::path::Path) {
    let args = wide(&format!("/select,\"{}\"", path.display()));
    unsafe { ShellExecuteW(std::ptr::null_mut(), w!("open"), w!("explorer.exe"), args.as_ptr(), std::ptr::null(), SW_SHOWNORMAL) };
}
