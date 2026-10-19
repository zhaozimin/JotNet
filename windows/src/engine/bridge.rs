//! [INPUT]: 依赖 serde_json 的 Value, ./config 的 AppConfig/normalize_config/default_profile/new_profile_id, ./i18n 的 resolve_locale/Language/strings/fill, ./vault 的 VaultInfo/DailyNoteSettings
//! [OUTPUT]: 对外提供 UiHost(网页界面对应用的全部诉求) / Outcome / dispatch(host, method, args)
//! [POS]: engine 的网页桥路由: 把 v8 src/main/ipc.ts 的处理器逐一翻译为对 UiHost 的调用。纯函数(JSON 进, JSON 出),
//!        win/web/bridge 负责收发消息, App 实现 UiHost; 因不碰 Windows API, 路由规则在 Mac 上可测
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use std::path::Path;

use serde_json::{Value, json};

use super::config::{AppConfig, default_profile, new_profile_id, normalize_config};
use super::i18n::{Language, fill, resolve_locale, strings};
use super::vault::{DailyNoteSettings, VaultInfo};

// ============================================================================
//  bridge - 网页界面(设置窗 / 引导)与应用之间的唯一边界
//
//  页面里的 window.quickly.xxx() 变成 { id, method, args } 消息, 到这里按 method 路由。
//  方法名与 v8 ipc.ts 完全一致, 页面代码因此无需改动; 新增 hotkeys:suspend 一项。
//  选文件夹要弹模态对话框, 不能在 WebView2 回调里同步完成, 故返回 Outcome::PickFolder 由外壳延后应答。
// ============================================================================

/// 网页界面对应用的全部诉求(依赖倒置: 页面只认识它, 不认识 App)
pub trait UiHost {
    fn config(&self) -> AppConfig;
    /// 系统界面语言(BCP-47), 供"跟随系统"解析
    fn system_language(&self) -> &str;
    /// 便携数据目录: WebView2 加载器与缓存放在这里
    fn data_dir(&self) -> &Path;
    /// 唯一的配置应用入口; 返回注册失败的快捷键
    fn apply(&self, next: AppConfig) -> Vec<String>;
    /// 引导完成: 应用配置并标记已引导、提示快捷键
    fn finish_onboarding(&self, next: AppConfig);
    /// 录制快捷键期间暂停全局快捷键
    fn suspend_hotkeys(&self, on: bool);
    fn open_course(&self);
    fn detect_vaults(&self) -> Vec<VaultInfo>;
    fn detect_daily(&self, vault: &str) -> DailyNoteSettings;
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// 立即应答
    Reply(Result<Value, String>),
    /// 应答后关闭网页窗口(引导完成)
    ReplyThenClose(Value),
    /// 需要弹出文件夹选择框, 由外壳在窗口过程中完成后再应答
    PickFolder,
}

pub fn dispatch(host: &dyn UiHost, method: &str, args: &[Value]) -> Outcome {
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Null);
    let locale = || resolve_locale(host.config().language, host.system_language());
    let ok = |v: Value| Outcome::Reply(Ok(v));
    match method {
        "config:get" => ok(serde_json::to_value(host.config()).unwrap_or(Value::Null)),
        "config:save" => {
            host.apply(normalize_config(&arg(0)));
            ok(json!(true))
        }
        "i18n:locale" => ok(json!(locale().code())),
        "i18n:resolve" => ok(json!(resolve_locale(Language::normalize(Some(&arg(0))), host.system_language()).code())),
        "vaults:detect" => ok(Value::Array(
            host.detect_vaults().into_iter().map(|v| json!({ "id": v.id, "name": v.name, "path": v.path, "open": v.open })).collect(),
        )),
        "daily:detect" => {
            let d = host.detect_daily(arg(0).as_str().unwrap_or(""));
            ok(json!({ "folder": d.folder, "format": d.format }))
        }
        "profile:new" => {
            // 形态取自出厂配方(单一真相源), 名称随当前语言; existing 只用于避开已占用的 id
            let existing = normalize_config(&json!({ "profiles": arg(0) })).profiles;
            let mut p = default_profile();
            p.id = new_profile_id(&existing);
            p.name = fill(strings(locale()).profile_new, &[("n", &(existing.len() + 1).to_string())]);
            ok(serde_json::to_value(p).unwrap_or(Value::Null))
        }
        "dialog:pickFolder" => Outcome::PickFolder,
        "onboarding:finish" => {
            host.finish_onboarding(normalize_config(&arg(0)));
            Outcome::ReplyThenClose(json!(true))
        }
        "app:openAd" => {
            host.open_course();
            ok(json!(true))
        }
        "hotkeys:suspend" => {
            host.suspend_hotkeys(arg(0).as_bool().unwrap_or(false));
            ok(json!(true))
        }
        other => Outcome::Reply(Err(format!("unknown method: {other}"))),
    }
}
