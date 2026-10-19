//! [INPUT]: 依赖 jotnet-win/web/ 下的页面资源(编译期内嵌), windows 的 SHCreateMemStream, webview2-com 的资源请求类型
//! [OUTPUT]: 对外提供 ORIGIN / url(page) / serve(env, args)
//! [POS]: web 模块的资源服务器: 页面请求 https://jotnet.local/* 时从内存应答, 磁盘上不铺任何网页文件
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use webview2_com::CoTaskMemPWSTR;
use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2Environment, ICoreWebView2WebResourceRequestedEventArgs};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::core::{HSTRING, PWSTR};

// ============================================================================
//  assets - 内嵌网页资源
//
//  web/ 目录是 Windows 版界面的唯一真相源(由 v8 src/renderer 改造而来), 编译时整体编进 exe。
//  页面用相对路径互相引用(style.css / i18n.js …), 统一挂在虚拟源 ORIGIN 下,
//  WebView2 每请求一个文件, 这里按文件名查表应答; 查不到返回 404。
// ============================================================================

pub const ORIGIN: &str = "https://jotnet.local/";

const JS: &str = "text/javascript; charset=utf-8";

static ASSETS: &[(&str, &str, &[u8])] = &[
    ("settings.html", "text/html; charset=utf-8", include_bytes!("../../../web/settings.html")),
    ("onboarding.html", "text/html; charset=utf-8", include_bytes!("../../../web/onboarding.html")),
    ("style.css", "text/css; charset=utf-8", include_bytes!("../../../web/style.css")),
    ("settings.js", JS, include_bytes!("../../../web/settings.js")),
    ("onboarding.js", JS, include_bytes!("../../../web/onboarding.js")),
    ("i18n.js", JS, include_bytes!("../../../web/i18n.js")),
    ("combobox.js", JS, include_bytes!("../../../web/combobox.js")),
    ("hotkey.js", JS, include_bytes!("../../../web/hotkey.js")),
    ("obsidian-logo.png", "image/png", include_bytes!("../../../web/obsidian-logo.png")),
    ("brand-logo.png", "image/png", include_bytes!("../../../web/brand-logo.png")),
];

/// 页面的完整地址; query 形如 "profile=default", 为空则不带
pub fn url(page: &str, query: &str) -> String {
    if query.is_empty() { format!("{ORIGIN}{page}") } else { format!("{ORIGIN}{page}?{query}") }
}

/// WebResourceRequested 的应答: 按路径查表, 从内存流返回
pub fn serve(env: &ICoreWebView2Environment, args: &ICoreWebView2WebResourceRequestedEventArgs) -> windows::core::Result<()> {
    unsafe {
        let mut uri = PWSTR::null();
        args.Request()?.Uri(&mut uri)?;
        let uri = CoTaskMemPWSTR::from(uri).to_string();
        let path = uri.strip_prefix(ORIGIN).unwrap_or("").split(['?', '#']).next().unwrap_or("");
        let (status, reason, mime, body): (i32, &str, &str, &[u8]) = match ASSETS.iter().find(|(name, _, _)| *name == path) {
            Some((_, mime, body)) => (200, "OK", mime, body),
            None => (404, "Not Found", "text/plain", b"not found"),
        };
        let stream = SHCreateMemStream(Some(body));
        let headers = HSTRING::from(format!("Content-Type: {mime}\r\nCache-Control: no-store"));
        let response = env.CreateWebResourceResponse(stream.as_ref(), status, &HSTRING::from(reason), &headers)?;
        args.SetResponse(&response)
    }
}
