//! [INPUT]: 依赖 ../../engine/bridge 的 dispatch/Outcome/UiHost, webview2-com 的 ICoreWebView2, windows 的 IFileOpenDialog/PostMessageW
//! [OUTPUT]: 对外提供 SCRIPT(注入页面的 window.quickly) / on_message(host, hwnd, webview, json) / reply(webview, id, result) / pick_folder(owner) / WM_WEB_PICK / WM_WEB_CLOSE
//! [POS]: web 模块的消息收发层: 页面 postMessage → 解析 → engine::bridge::dispatch 路由 → PostWebMessageAsJson 应答;
//!        需要模态对话框或关窗的结果投递回窗口过程处理, 绝不在 WebView2 回调里跑嵌套消息循环
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use std::ffi::c_void;

use serde_json::{Value, json};
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::UI::Shell::{FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
use windows::core::HSTRING;

use crate::engine::bridge::{Outcome, UiHost, dispatch};

/// 投递给网页窗口: 弹出文件夹选择框, wParam = 请求 id
pub const WM_WEB_PICK: u32 = WM_APP + 20;
/// 投递给网页窗口: 关闭自己(引导完成后)
pub const WM_WEB_CLOSE: u32 = WM_APP + 21;

/// 注入每个页面、先于页面脚本执行: 取代 v8 Electron 的 preload, 方法名与 v8 一一对应
pub const SCRIPT: &str = r#"
(() => {
  const pending = new Map();
  let seq = 0;
  window.chrome.webview.addEventListener('message', (e) => {
    const m = e.data;
    const p = pending.get(m.id);
    if (!p) return;
    pending.delete(m.id);
    m.ok ? p.resolve(m.result) : p.reject(new Error(m.error));
  });
  const call = (method, ...args) => new Promise((resolve, reject) => {
    const id = ++seq;
    pending.set(id, { resolve, reject });
    window.chrome.webview.postMessage({ id, method, args });
  });
  window.quickly = {
    getConfig: () => call('config:get'),
    saveConfig: (c) => call('config:save', c),
    getLocale: () => call('i18n:locale'),
    resolveLocale: (l) => call('i18n:resolve', l),
    detectVaults: () => call('vaults:detect'),
    detectDaily: (p) => call('daily:detect', p),
    pickFolder: () => call('dialog:pickFolder'),
    newProfile: (e) => call('profile:new', e),
    finishOnboarding: (c) => call('onboarding:finish', c),
    openAd: () => call('app:openAd'),
    suspendHotkeys: (on) => call('hotkeys:suspend', on),
  };
})();
"#;

/// 页面发来的一条消息: { id, method, args }
pub fn on_message(host: &dyn UiHost, hwnd: HWND, webview: &ICoreWebView2, text: &str) {
    let msg: Value = serde_json::from_str(text).unwrap_or(Value::Null);
    let id = msg["id"].as_u64().unwrap_or(0);
    let method = msg["method"].as_str().unwrap_or("");
    let args = msg["args"].as_array().cloned().unwrap_or_default();
    match dispatch(host, method, &args) {
        Outcome::Reply(result) => reply(webview, id, result),
        Outcome::ReplyThenClose(v) => {
            reply(webview, id, Ok(v));
            post(hwnd, WM_WEB_CLOSE, 0);
        }
        Outcome::PickFolder => post(hwnd, WM_WEB_PICK, id as usize),
    }
}

pub fn reply(webview: &ICoreWebView2, id: u64, result: Result<Value, String>) {
    let body = match result {
        Ok(v) => json!({ "id": id, "ok": true, "result": v }),
        Err(e) => json!({ "id": id, "ok": false, "error": e }),
    };
    unsafe {
        let _ = webview.PostWebMessageAsJson(&HSTRING::from(body.to_string()));
    }
}

fn post(hwnd: HWND, msg: u32, wparam: usize) {
    unsafe {
        let _ = PostMessageW(Some(hwnd), msg, WPARAM(wparam), LPARAM(0));
    }
}

/// 现代文件夹选择框(IFileOpenDialog); 取消返回空串, 与 v8 dialog:pickFolder 语义一致
pub fn pick_folder(owner: HWND) -> String {
    unsafe {
        let Ok(dialog) = CoCreateInstance::<_, IFileOpenDialog>(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) else {
            return String::new();
        };
        let options = dialog.GetOptions().unwrap_or_default();
        let _ = dialog.SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM);
        if dialog.Show(Some(owner)).is_err() {
            return String::new();
        }
        let Ok(item) = dialog.GetResult() else { return String::new() };
        let Ok(path) = item.GetDisplayName(SIGDN_FILESYSPATH) else { return String::new() };
        let s = path.to_string().unwrap_or_default();
        CoTaskMemFree(Some(path.0 as *const c_void));
        s
    }
}
