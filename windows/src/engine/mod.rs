//! [INPUT]: 依赖 serde / serde_json; 不依赖任何 Windows API
//! [OUTPUT]: 对外提供捕获管线(capture)、配置契约(config)、多语言(i18n)、库探测(vault)、快捷键翻译(hotkey)、网页桥路由(bridge) 等子模块
//! [POS]: jotnet 库的纯逻辑层, 是 v8 TypeScript core/ + shared/ 的 Rust 移植; win 层只调用它, 它从不调用 win 层
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

pub mod bridge;
pub mod capture;
pub mod config;
pub mod content;
pub mod date_format;
pub mod hotkey;
pub mod i18n;
pub mod insert;
pub mod shapes;
pub mod target;
pub mod template;
pub mod time;
pub mod vault;
pub mod writer;
