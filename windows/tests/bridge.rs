/*
 * [INPUT]: engine::bridge 路由与假宿主
 * [OUTPUT]: 网页请求到宿主动作的回归断言
 * [POS]: Windows 桥路由契约测试
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */
// ============================================================================
//  bridge.rs - 网页桥路由测试(v9.1 新增)
//
//  用一个记录调用的假宿主驱动 engine::bridge::dispatch, 验证 v8 页面的
//  11 个请求(10 个沿用 ipc.ts + hotkeys:suspend)各自落到正确的宿主动作、返回正确的 JSON。
//  [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
// ============================================================================

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use jotnet::engine::bridge::{Outcome, UiHost, dispatch};
use jotnet::engine::config::{AppConfig, default_config};
use jotnet::engine::i18n::{Language, Locale};
use jotnet::engine::vault::{DailyNoteSettings, VaultInfo};
use serde_json::{Value, json};

#[derive(Default)]
struct FakeHost {
    config: RefCell<Option<AppConfig>>,
    applied: RefCell<Vec<AppConfig>>,
    onboarded: RefCell<Option<AppConfig>>,
    suspended: RefCell<Vec<bool>>,
    course_opened: RefCell<u32>,
    dir: PathBuf,
}

impl FakeHost {
    fn with_language(lang: Language) -> Self {
        let mut cfg = default_config();
        cfg.language = lang;
        FakeHost { config: RefCell::new(Some(cfg)), ..Default::default() }
    }
}

impl UiHost for FakeHost {
    fn config(&self) -> AppConfig {
        self.config.borrow().clone().unwrap_or_else(default_config)
    }
    fn system_language(&self) -> &str {
        "zh-CN"
    }
    fn data_dir(&self) -> &Path {
        &self.dir
    }
    fn apply(&self, next: AppConfig) -> Vec<String> {
        self.applied.borrow_mut().push(next.clone());
        *self.config.borrow_mut() = Some(next);
        Vec::new()
    }
    fn finish_onboarding(&self, next: AppConfig) {
        *self.onboarded.borrow_mut() = Some(next);
    }
    fn suspend_hotkeys(&self, on: bool) {
        self.suspended.borrow_mut().push(on);
    }
    fn open_course(&self) {
        *self.course_opened.borrow_mut() += 1;
    }
    fn detect_vaults(&self) -> Vec<VaultInfo> {
        vec![VaultInfo { id: "v1".into(), name: "工作库".into(), path: "D:\\Notes\\工作库".into(), open: true }]
    }
    fn detect_daily(&self, vault: &str) -> DailyNoteSettings {
        DailyNoteSettings { folder: format!("{vault}-Daily"), format: "YYYY/MM/DD".into() }
    }
}

fn reply(o: Outcome) -> Value {
    match o {
        Outcome::Reply(Ok(v)) => v,
        other => panic!("期望立即应答, 实际 {other:?}"),
    }
}

#[test]
fn config_get_returns_v8_camel_case_shape() {
    let host = FakeHost::default();
    let v = reply(dispatch(&host, "config:get", &[]));
    assert_eq!(v["activeProfileId"], "default");
    assert_eq!(v["profiles"][0]["target"]["mode"], "daily");
    assert_eq!(v["trayIcon"], json!({ "kind": "preset", "preset": "star" }));
}

#[test]
fn config_save_normalizes_then_applies() {
    let host = FakeHost::default();
    let page_config = json!({ "language": "ja", "profiles": [{ "id": "a", "name": "A", "hotkey": "Control+Alt+J" }], "activeProfileId": "missing" });
    assert_eq!(reply(dispatch(&host, "config:save", &[page_config])), json!(true));
    let applied = host.applied.borrow();
    assert_eq!(applied.len(), 1);
    assert_eq!(applied[0].language, Language::Fixed(Locale::Ja));
    assert_eq!(applied[0].active_profile_id, "a", "孤立的 activeProfileId 经归一修正");
    assert_eq!(applied[0].profiles[0].hotkey, "Control+Alt+J");
}

#[test]
fn locale_follows_system_and_resolves_choices() {
    let host = FakeHost::default();
    assert_eq!(reply(dispatch(&host, "i18n:locale", &[])), json!("zh-Hans"));
    assert_eq!(reply(dispatch(&host, "i18n:resolve", &[json!("system")])), json!("zh-Hans"));
    assert_eq!(reply(dispatch(&host, "i18n:resolve", &[json!("ko")])), json!("ko"));
    assert_eq!(reply(dispatch(&host, "i18n:resolve", &[json!("fr")])), json!("zh-Hans"), "非法值回落跟随系统");
    let en = FakeHost::with_language(Language::Fixed(Locale::En));
    assert_eq!(reply(dispatch(&en, "i18n:locale", &[])), json!("en"));
}

#[test]
fn vault_and_daily_detection_pass_through() {
    let host = FakeHost::default();
    let vaults = reply(dispatch(&host, "vaults:detect", &[]));
    assert_eq!(vaults, json!([{ "id": "v1", "name": "工作库", "path": "D:\\Notes\\工作库", "open": true }]));
    let daily = reply(dispatch(&host, "daily:detect", &[json!("D:\\库")]));
    assert_eq!(daily, json!({ "folder": "D:\\库-Daily", "format": "YYYY/MM/DD" }));
}

#[test]
fn profile_new_uses_factory_recipe_and_free_id() {
    let host = FakeHost::with_language(Language::Fixed(Locale::En));
    let existing = json!([{ "id": "default" }, { "id": "profile-3" }]);
    let p = reply(dispatch(&host, "profile:new", &[existing]));
    assert_eq!(p["id"], "profile-4", "跳过已占用的 id");
    assert_eq!(p["name"], "New Capture 3");
    assert_eq!(p["insertion"]["heading"], "收集箱", "结构性默认值保持字面量");
}

#[test]
fn pick_folder_is_deferred_to_window_procedure() {
    assert_eq!(dispatch(&FakeHost::default(), "dialog:pickFolder", &[]), Outcome::PickFolder);
}

#[test]
fn onboarding_finish_applies_and_closes() {
    let host = FakeHost::default();
    let out = dispatch(&host, "onboarding:finish", &[json!({ "profiles": [{ "id": "default", "vaultPath": "D:\\库" }] })]);
    assert_eq!(out, Outcome::ReplyThenClose(json!(true)));
    assert_eq!(host.onboarded.borrow().as_ref().unwrap().profiles[0].vault_path, "D:\\库");
}

#[test]
fn course_and_hotkey_suspension_reach_host() {
    let host = FakeHost::default();
    reply(dispatch(&host, "app:openAd", &[]));
    reply(dispatch(&host, "hotkeys:suspend", &[json!(true)]));
    reply(dispatch(&host, "hotkeys:suspend", &[json!(false)]));
    assert_eq!(*host.course_opened.borrow(), 1);
    assert_eq!(*host.suspended.borrow(), vec![true, false]);
}

#[test]
fn unknown_method_is_an_error_reply() {
    match dispatch(&FakeHost::default(), "traymenu:quit", &[]) {
        Outcome::Reply(Err(e)) => assert!(e.contains("traymenu:quit")),
        other => panic!("{other:?}"),
    }
}
