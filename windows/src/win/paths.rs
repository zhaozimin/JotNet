//! [INPUT]: 依赖 std::env / std::fs
//! [OUTPUT]: 对外提供 exe_path() / data_dir()
//! [POS]: win 层的便携数据目录裁决者。配置、trace 日志都落在它返回的目录
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use std::fs;
use std::path::PathBuf;

// ============================================================================
//  paths - 绿色版数据目录
//
//  首选 <exe 所在目录>\data(与 v8 便携版同一位置, 放进旧文件夹即沿用旧配置);
//  该目录不可写(如放在 Program Files)时回落 %APPDATA%\JotNet。
// ============================================================================

pub fn exe_path() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|_| PathBuf::from("JotNet.exe"))
}

pub fn data_dir() -> PathBuf {
    let portable = exe_path().parent().map(|d| d.join("data"));
    if let Some(dir) = portable.filter(writable) {
        return dir;
    }
    let appdata = std::env::var("APPDATA").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    appdata.join("JotNet")
}

fn writable(dir: &PathBuf) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".write-test");
    let ok = fs::write(&probe, b"").is_ok();
    let _ = fs::remove_file(&probe);
    ok
}
