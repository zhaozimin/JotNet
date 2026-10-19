//! [INPUT]: 依赖 serde / serde_json; Windows 目标上另依赖 windows-sys
//! [OUTPUT]: 对外提供 engine(纯逻辑, 全平台) 与 win(Win32 外壳, 仅 Windows)
//! [POS]: jotnet crate 的根。main.rs 只调用 win::run; tests/ 只测试 engine
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

pub mod engine;

#[cfg(windows)]
pub mod win;
