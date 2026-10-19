//! [INPUT]: 依赖 ./host 的窗口宿主, ../../engine/bridge 的 UiHost
//! [OUTPUT]: 对外提供 Page 与 open(host, page)
//! [POS]: win 层的网页界面入口: 设置窗与引导都经 open 打开, 由 WebView2 加载 web/ 下复用自 v8 的页面;
//!        热路径(快捷键 → 捕获窗)从不经过本模块
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

mod assets;
mod bridge;
mod host;
mod loader;

use crate::engine::bridge::UiHost;

pub enum Page {
    /// 设置窗; profile 指定落在哪个配置(库失效时直接定位到它), None = 默认配置
    Settings { profile: Option<String> },
    /// 首次运行的六步引导
    Onboarding,
}

/// 打开网页窗口; 同一时刻最多一个, 已打开则前置。缺少 WebView2 运行时则提示并打开下载页
pub fn open(host: &'static dyn UiHost, page: Page) {
    host::open(host, page);
}
