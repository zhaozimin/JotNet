/*
 * [INPUT]: engine 语言与快捷键模块
 * [OUTPUT]: 语言选择与快捷键转换断言
 * [POS]: Windows 输入与语言契约测试
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */
// ============================================================================
//  i18n_hotkey.rs - 语言解析(移植自 v8 test/i18n.test.js) + 快捷键翻译(v9 新增)
//  [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
// ============================================================================

use jotnet::engine::hotkey::*;
use jotnet::engine::i18n::*;
use serde_json::json;

#[test]
fn resolve_locale_explicit_choice_wins() {
    for l in Locale::ALL {
        assert_eq!(resolve_locale(Language::Fixed(l), "whatever"), l);
    }
}

#[test]
fn normalize_language_rejects_invalid() {
    // v8 中「显式选择非法回落英文」在 v9 由归一化承担: 非法值进不了 Language
    assert_eq!(Language::normalize(Some(&json!("fr"))), Language::System);
    assert_eq!(Language::normalize(Some(&json!(""))), Language::System);
}

#[test]
fn resolve_locale_system_chinese_split() {
    for s in ["zh-Hans-CN", "zh-CN", "zh"] {
        assert_eq!(resolve_locale(Language::System, s), Locale::ZhHans, "{s}");
    }
    for s in ["zh-Hant-TW", "zh-TW", "zh-HK", "zh-MO"] {
        assert_eq!(resolve_locale(Language::System, s), Locale::ZhHant, "{s}");
    }
}

#[test]
fn resolve_locale_system_ja_ko_en() {
    assert_eq!(resolve_locale(Language::System, "ja-JP"), Locale::Ja);
    assert_eq!(resolve_locale(Language::System, "ja"), Locale::Ja);
    assert_eq!(resolve_locale(Language::System, "ko-KR"), Locale::Ko);
    assert_eq!(resolve_locale(Language::System, "en-US"), Locale::En);
}

#[test]
fn resolve_locale_system_unknown_falls_back_to_english() {
    assert_eq!(resolve_locale(Language::System, "fr-FR"), Locale::En);
    assert_eq!(resolve_locale(Language::System, ""), Locale::En);
}

#[test]
fn normalize_language_dirty_input() {
    assert_eq!(Language::normalize(Some(&json!("system"))), Language::System);
    assert_eq!(Language::normalize(Some(&json!("zh-Hant"))), Language::Fixed(Locale::ZhHant));
    assert_eq!(Language::normalize(Some(&json!("en"))), Language::Fixed(Locale::En));
    assert_eq!(Language::normalize(Some(&json!("xx"))), Language::System);
    assert_eq!(Language::normalize(None), Language::System);
    assert_eq!(Language::normalize(Some(&json!(123))), Language::System);
    assert_eq!(Language::normalize(Some(&json!(null))), Language::System);
}

#[test]
fn fill_placeholders() {
    assert_eq!(fill(strings(Locale::ZhHans).notify_hotkey_fail_body, &[("keys", "Ctrl+Shift+I")]), "可能被占用：Ctrl+Shift+I");
    assert_eq!(strings(Locale::En).menu_capture, "Quick Capture");
    // 不传参数时, {{date}} 这类模板 token 原样保留
    assert_eq!(fill("正文之前，支持 {{date}}", &[]), "正文之前，支持 {{date}}");
    assert_eq!(fill(strings(Locale::Ja).notify_done_body, &[("key", "Ctrl+Shift+I")]), "Ctrl+Shift+I でいつでもアイデアを記録");
}

#[test]
fn product_name() {
    assert_eq!(strings(Locale::ZhHans).product, "兜网");
    assert_eq!(strings(Locale::ZhHant).product, "兜網");
    assert_eq!(strings(Locale::En).product, "JotNet");
}

// ===== 快捷键翻译 =====

#[test]
fn parse_default_accelerator() {
    let hk = parse_accelerator("CommandOrControl+Shift+I").unwrap();
    assert_eq!(hk, Hotkey { mods: MOD_CONTROL | MOD_SHIFT, vk: 0x49 });
    assert_eq!(to_accelerator(hk), "CommandOrControl+Shift+I");
    assert_eq!(display(hk), "Ctrl+Shift+I");
}

#[test]
fn parse_accelerator_variants() {
    assert_eq!(parse_accelerator("Ctrl+Alt+Space"), Some(Hotkey { mods: MOD_CONTROL | MOD_ALT, vk: 0x20 }));
    assert_eq!(parse_accelerator("Alt+F12"), Some(Hotkey { mods: MOD_ALT, vk: 0x7B }));
    assert_eq!(parse_accelerator("Super+Shift+3"), Some(Hotkey { mods: MOD_WIN | MOD_SHIFT, vk: 0x33 }));
    assert_eq!(parse_accelerator("CmdOrCtrl+num5"), Some(Hotkey { mods: MOD_CONTROL, vk: 0x65 }));
    assert_eq!(parse_accelerator("Ctrl+;"), Some(Hotkey { mods: MOD_CONTROL, vk: 0xBA }));
    assert_eq!(parse_accelerator("Ctrl++"), Some(Hotkey { mods: MOD_CONTROL, vk: 0xBB }));
}

#[test]
fn parse_accelerator_rejects_invalid() {
    assert_eq!(parse_accelerator(""), None);
    assert_eq!(parse_accelerator("I"), None, "没有修饰键的单键会吞掉正常打字");
    assert_eq!(parse_accelerator("Ctrl+Shift"), None);
    assert_eq!(parse_accelerator("Hyper+K"), None);
    assert_eq!(parse_accelerator("Ctrl+F25"), None);
}

#[test]
fn display_accelerator_keeps_unparsable_text() {
    assert_eq!(display_accelerator("CommandOrControl+Alt+T"), "Ctrl+Alt+T");
    assert_eq!(display_accelerator("Hyper+K"), "Hyper+K");
}
