//! [INPUT]: 依赖 windows-sys(仅在 Windows 目标上编译), ../engine
//! [OUTPUT]: 对外提供 run() — JotNet.exe 的全部界面与系统集成
//! [POS]: jotnet 库的 Win32 外壳层: 托盘、全局快捷键、捕获窗、开机自启(原生热路径) + 设置窗与引导(WebView2)。依赖 engine, engine 从不依赖它
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

mod app;
mod autostart;
mod icon;
mod menu;
mod paths;
mod quick;
mod sys;
mod trace;
mod tray;
mod util;
mod web;

pub use app::run;
