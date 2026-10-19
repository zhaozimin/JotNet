//! [INPUT]: 依赖 windows-sys 的 Registry, ./paths 的 exe_path, ./util 的 wide/from_wide
//! [OUTPUT]: 对外提供 sync(enabled) — 让 HKCU Run 项与配置一致
//! [POS]: win 层的开机自启。修正 v8 便携版把临时解压路径写进 Run 项的缺陷
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW};
use windows_sys::core::{PCWSTR, w};

use super::paths::exe_path;
use super::util::{from_wide, wide};

// ============================================================================
//  autostart - HKCU\Software\Microsoft\Windows\CurrentVersion\Run\JotNet
//
//  值 = "<当前 exe 绝对路径>" --hidden。每次启动都校准一次:
//  绿色版被挪到别的文件夹后, Run 项自动跟着改到新位置。值没变就不写注册表。
// ============================================================================

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const VALUE: PCWSTR = w!("JotNet");

pub fn sync(enabled: bool) {
    let current = read();
    if !enabled {
        if current.is_some() {
            unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, VALUE) };
        }
        return;
    }
    let want = format!("\"{}\" --hidden", exe_path().display());
    if current.as_deref() != Some(want.as_str()) {
        let data = wide(&want);
        unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, RUN_KEY, VALUE, REG_SZ, data.as_ptr() as *const _, (data.len() * 2) as u32) };
    }
}

fn read() -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    let rc = unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, VALUE, RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr() as *mut _, &mut size) };
    (rc == 0).then(|| from_wide(&buf))
}
