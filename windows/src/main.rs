//! [INPUT]: 依赖 jotnet::win 的 run
//! [OUTPUT]: JotNet.exe 入口
//! [POS]: 二进制入口, 只做一件事: 在 Windows 上启动应用; 其他平台给出提示(engine 在任何平台都能 cargo test)
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    #[cfg(windows)]
    jotnet::win::run();
    #[cfg(not(windows))]
    eprintln!("JotNet 是 Windows 程序。在其他平台上请运行 cargo test 测试引擎。");
}
