//! [INPUT]: 依赖 windows-sys 的 GetProcessTimes / GetSystemTimePreciseAsFileTime, std::fs
//! [OUTPUT]: 对外提供 init(dir, enabled) / log(msg)
//! [POS]: win 层的性能探针。仅在 JotNet.exe --trace 时启用, 把启动各阶段与每次呼出的耗时写到 data\trace.log, 供真机验收回传
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use std::cell::RefCell;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::System::SystemInformation::GetSystemTimePreciseAsFileTime;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

// ============================================================================
//  trace - 时间零点取进程创建时刻(GetProcessTimes), 因此日志包含 exe 加载耗时,
//  反映用户双击后真实等待的时间。未启用时 log() 是空操作。
// ============================================================================

thread_local! {
    static FILE: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

pub fn init(dir: &std::path::Path, enabled: bool) {
    if enabled {
        FILE.with(|f| *f.borrow_mut() = Some(dir.join("trace.log")));
        log(&format!("---- JotNet {} ----", env!("CARGO_PKG_VERSION")));
    }
}

pub fn log(msg: &str) {
    FILE.with(|f| {
        let Some(path) = f.borrow().clone() else { return };
        let line = format!("[{:>8.1} ms] {msg}\n", since_process_start_ms());
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
            let _ = file.write_all(line.as_bytes());
        }
    });
}

fn since_process_start_ms() -> f64 {
    unsafe {
        let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let (mut created, mut exit, mut kernel, mut user, mut now) = (zero, zero, zero, zero, zero);
        GetProcessTimes(GetCurrentProcess(), &mut created, &mut exit, &mut kernel, &mut user);
        GetSystemTimePreciseAsFileTime(&mut now);
        let ticks = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
        ticks(now).saturating_sub(ticks(created)) as f64 / 10_000.0
    }
}
