/*
 * [INPUT]: engine 日期、内容、插入与配置模块
 * [OUTPUT]: 纯逻辑回归断言
 * [POS]: Windows 核心逻辑测试
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */
// ============================================================================
//  engine.rs - 引擎纯逻辑测试, 逐条移植自 v8 test/core.test.js
//
//  验证四块基石: 日期格式化 / 内容加工 / 插入策略 / 目标解析, 外加配置归一。
//  每条断言与 v8 原测试一致; 新增断言在名字里标明「v9」。
//  [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
// ============================================================================

use jotnet::engine::config::*;
use jotnet::engine::content::process_content;
use jotnet::engine::date_format::format_date;
use jotnet::engine::insert::insert_content;
use jotnet::engine::target::resolve_target_file;
use jotnet::engine::template::{TemplateContext, render_template};
use jotnet::engine::time::LocalTime;
use serde_json::json;

/// 2026-06-15 09:30:05 (星期一)
const D: LocalTime = LocalTime { year: 2026, month: 6, day: 15, hour: 9, minute: 30, second: 5 };

fn ctx(clipboard: &str) -> TemplateContext<'_> {
    TemplateContext { now: D, clipboard }
}

fn content(ts: TimestampPosition, fmt: &str, lf: LineFormat, tags: &[&str], prefix: &str, suffix: &str) -> ContentSpec {
    ContentSpec {
        prefix: prefix.into(),
        suffix: suffix.into(),
        timestamp_position: ts,
        timestamp_format: fmt.into(),
        line_format: lf,
        tags: tags.iter().map(|t| t.to_string()).collect(),
    }
}

fn ins(position: Position, heading: &str, order: HeadingOrder, create: bool) -> InsertionSpec {
    InsertionSpec { position, heading: heading.into(), heading_order: order, create_heading_if_missing: create }
}

fn append() -> InsertionSpec {
    ins(Position::Append, "", HeadingOrder::Bottom, true)
}

fn prepend() -> InsertionSpec {
    ins(Position::Prepend, "", HeadingOrder::Bottom, true)
}

// ---------------------------------------------------------------------------
#[test]
fn format_date_common_tokens_and_literals() {
    assert_eq!(format_date(&D, "YYYY-MM-DD"), "2026-06-15");
    assert_eq!(format_date(&D, "YYYY/M/D"), "2026/6/15");
    assert_eq!(format_date(&D, "HH:mm:ss"), "09:30:05");
    assert_eq!(format_date(&D, "YY"), "26");
    assert_eq!(format_date(&D, "[创建于]YYYY[年]"), "创建于2026年");
    assert_eq!(format_date(&D, "a"), "am");
}

#[test]
fn format_date_weekday_and_12h_v9() {
    assert_eq!(format_date(&D, "dddd ddd"), "Monday Mon");
    assert_eq!(format_date(&LocalTime::new(2026, 1, 1, 0, 5, 0), "dddd h:mm A"), "Thursday 12:05 AM");
    assert_eq!(format_date(&LocalTime::new(2024, 2, 29, 13, 0, 0), "ddd hh A"), "Thu 01 PM");
    assert_eq!(format_date(&D, "[未闭合"), "[未闭合", "缺右括号时余下原样输出(与 v8 一致)");
}

#[test]
fn render_template_tokens() {
    let c = ctx("剪贴内容");
    assert_eq!(render_template("{{date}}", &c), "2026-06-15");
    assert_eq!(render_template("{{time}} 灵感", &c), "09:30 灵感");
    assert_eq!(render_template("{{clipboard}}", &c), "剪贴内容");
    assert_eq!(render_template("{{date:YYYY年MM月}}", &c), "2026年06月");
    assert_eq!(render_template("{{unknown}}x", &c), "x");
}

#[test]
fn render_template_edge_cases_v9() {
    let c = ctx("");
    assert_eq!(render_template("{{ weekday }}", &c), "Monday");
    assert_eq!(render_template("{{datetime}}", &c), "2026-06-15 09:30");
    assert_eq!(render_template("{{}} {single} {{date", &c), "{{}} {single} {{date");
}

// ---------------------------------------------------------------------------
#[test]
fn process_content_timestamp_prefix_line_format_and_tags() {
    let spec = content(TimestampPosition::Prefix, "HH:mm", LineFormat::Bullet, &["灵感", "#inbox"], "", "");
    assert_eq!(process_content("买牛奶", &spec, &ctx("")), "- 09:30 买牛奶 #灵感 #inbox");
}

#[test]
fn process_content_timestamp_suffix() {
    let spec = content(TimestampPosition::Suffix, "HH:mm", LineFormat::Bullet, &[], "", "");
    assert_eq!(process_content("买牛奶", &spec, &ctx("")), "- 买牛奶 09:30");
}

#[test]
fn process_content_task_multiline() {
    let spec = content(TimestampPosition::None, "HH:mm", LineFormat::Task, &[], "", "");
    assert_eq!(process_content("第一行\n第二行", &spec, &ctx("")), "- [ ] 第一行\n- [ ] 第二行");
}

#[test]
fn process_content_plain() {
    let spec = content(TimestampPosition::None, "", LineFormat::Plain, &[], "前缀", "后缀");
    assert_eq!(process_content("正文", &spec, &ctx("")), "前缀 正文 后缀");
}

// ---------------------------------------------------------------------------
#[test]
fn insert_append_to_end() {
    assert_eq!(insert_content("已有内容\n", &append(), "- 新条目"), "已有内容\n- 新条目\n");
}

#[test]
fn insert_append_to_empty_file() {
    assert_eq!(insert_content("", &append(), "- 新条目"), "- 新条目\n");
}

#[test]
fn insert_prepend_skips_frontmatter() {
    let file = "---\ntags: a\n---\n正文第一行\n";
    assert_eq!(insert_content(file, &prepend(), "- 置顶"), "---\ntags: a\n---\n- 置顶\n正文第一行\n");
}

#[test]
fn insert_heading_bottom() {
    let file = "## 收集箱\n- 旧条目\n\n## 其他\n内容\n";
    let spec = ins(Position::Heading, "收集箱", HeadingOrder::Bottom, true);
    assert_eq!(insert_content(file, &spec, "- 新条目"), "## 收集箱\n- 旧条目\n- 新条目\n\n## 其他\n内容\n");
}

#[test]
fn insert_heading_top() {
    let spec = ins(Position::Heading, "收集箱", HeadingOrder::Top, true);
    assert_eq!(insert_content("## 收集箱\n- 旧条目\n", &spec, "- 新条目"), "## 收集箱\n- 新条目\n- 旧条目\n");
}

#[test]
fn insert_heading_created_when_missing() {
    let spec = ins(Position::Heading, "收集箱", HeadingOrder::Bottom, true);
    assert_eq!(insert_content("已有正文\n", &spec, "- 新条目"), "已有正文\n\n## 收集箱\n- 新条目\n");
}

#[test]
fn insert_heading_missing_and_creation_disabled_falls_back_to_append() {
    let spec = ins(Position::Heading, "收集箱", HeadingOrder::Bottom, false);
    assert_eq!(insert_content("已有正文\n", &spec, "- 新条目"), "已有正文\n- 新条目\n");
}

// ---------------------------------------------------------------------------
#[test]
fn resolve_target_three_modes() {
    let fixed = |f: &str| TargetSpec::Fixed { file: f.into() };
    assert_eq!(resolve_target_file(&fixed("收集箱/灵感.md"), &D), "收集箱/灵感.md");
    assert_eq!(resolve_target_file(&fixed("灵感"), &D), "灵感.md");
    let daily = TargetSpec::Daily { folder: "日记".into(), format: "YYYY-MM-DD".into() };
    assert_eq!(resolve_target_file(&daily, &D), "日记/2026-06-15.md");
    let folder = TargetSpec::Folder { folder: "Inbox".into(), name_pattern: "YYYY-MM-DD HHmmss".into() };
    assert_eq!(resolve_target_file(&folder, &D), "Inbox/2026-06-15 093005.md");
}

// ===== 审查加固回归测试 =====

#[test]
fn insert_frontmatter_without_trailing_newline() {
    assert_eq!(insert_content("---\ntitle: x\n---", &prepend(), "- 置顶"), "---\ntitle: x\n---\n- 置顶\n");
}

#[test]
fn insert_crlf_frontmatter_preserved() {
    let out = insert_content("---\r\ntitle: x\r\n---\r\n正文\r\n", &prepend(), "- 置顶");
    assert!(out.starts_with("---\r\ntitle: x\r\n---\r\n- 置顶\n"), "{out:?}");
}

#[test]
fn insert_code_fence_heading_does_not_cut_section() {
    let file = "## 收集箱\n- 真条目\n\n```sh\n## 这是注释不是标题\n```\n";
    let spec = ins(Position::Heading, "收集箱", HeadingOrder::Bottom, true);
    let out = insert_content(file, &spec, "- 新条目");
    assert!(out.find("- 新条目").unwrap() > out.find("## 这是注释不是标题").unwrap(), "段落应延伸过代码块");
    assert!(out.contains("```sh\n## 这是注释不是标题\n```"), "代码块须保持完整");
    assert_eq!(out.matches("- 新条目").count(), 1);
}

#[test]
fn insert_empty_heading_falls_back_to_append() {
    let spec = ins(Position::Heading, "", HeadingOrder::Bottom, true);
    assert_eq!(insert_content("正文\n", &spec, "- 条目"), "正文\n- 条目\n");
}

#[test]
fn insert_crlf_heading_is_found_v9() {
    // v8 的正则因行尾 \r 认不出 CRLF 文件里的标题, 会重复创建; v9 修正
    let file = "## 收集箱\r\n- 旧条目\r\n";
    let spec = ins(Position::Heading, "收集箱", HeadingOrder::Bottom, true);
    let out = insert_content(file, &spec, "- 新条目");
    assert_eq!(out.matches("收集箱").count(), 1, "{out:?}");
    assert!(out.find("- 新条目").unwrap() > out.find("- 旧条目").unwrap());
}

#[test]
fn insert_heading_level_boundaries_v9() {
    // 子标题(### )属于本段, 同级标题(## )结束本段; 7 个 # 不是标题
    let file = "## 收集箱\n### 子节\n- a\n####### 不是标题\n## 下一节\n";
    let spec = ins(Position::Heading, "## 收集箱", HeadingOrder::Bottom, true);
    assert_eq!(insert_content(file, &spec, "- 新"), "## 收集箱\n### 子节\n- a\n####### 不是标题\n- 新\n## 下一节\n");
}

#[test]
fn resolve_target_sanitizes_illegal_chars() {
    let daily = TargetSpec::Daily { folder: String::new(), format: "YYYY-MM-DD HH:mm".into() };
    assert_eq!(resolve_target_file(&daily, &D), "2026-06-15 09_30.md");
}

#[test]
fn resolve_target_backslash_normalized() {
    assert_eq!(resolve_target_file(&TargetSpec::Fixed { file: "收集箱\\灵感.md".into() }, &D), "收集箱/灵感.md");
}

// ===== 配置归一化 =====

#[test]
fn normalize_orphan_active_profile_id() {
    let out = normalize_config(&json!({ "activeProfileId": "不存在", "profiles": [{ "id": "a", "name": "A" }] }));
    assert_eq!(out.active_profile_id, "a");
}

#[test]
fn normalize_empty_profiles_and_bad_profile() {
    assert_eq!(normalize_config(&json!({ "profiles": [] })).profiles.len(), 1);
    let bad = normalize_config(&json!({ "profiles": [{ "id": "x" }] }));
    assert_eq!(bad.profiles[0].content.line_format, LineFormat::Bullet);
    assert!(matches!(bad.profiles[0].target, TargetSpec::Daily { .. }));
}

#[test]
fn normalize_legacy_timestamp_bool() {
    let pos = |c: serde_json::Value| normalize_config(&json!({ "profiles": [{ "id": "a", "content": c }] })).profiles[0].content.timestamp_position;
    assert_eq!(pos(json!({ "timestamp": true })), TimestampPosition::Prefix);
    assert_eq!(pos(json!({ "timestamp": false })), TimestampPosition::None);
    assert_eq!(pos(json!({ "timestampPosition": "suffix" })), TimestampPosition::Suffix);
}

#[test]
fn normalize_legacy_global_vault_path() {
    let migrated = normalize_config(&json!({ "vaultPath": "/库/A", "profiles": [{ "id": "a" }, { "id": "b" }] }));
    assert_eq!(migrated.profiles[0].vault_path, "/库/A");
    assert_eq!(migrated.profiles[1].vault_path, "/库/A");
    let out = serde_json::to_value(&migrated).unwrap();
    assert!(out.get("vaultPath").is_none(), "顶层 vaultPath 不再存在于新契约");
    let kept = normalize_config(&json!({ "vaultPath": "/库/旧", "profiles": [{ "id": "a", "vaultPath": "/库/新" }] }));
    assert_eq!(kept.profiles[0].vault_path, "/库/新");
}

#[test]
fn normalize_tray_icon_three_states() {
    let icon = |v: serde_json::Value| serde_json::to_value(normalize_config(&v).tray_icon).unwrap();
    assert_eq!(icon(json!({})), json!({ "kind": "preset", "preset": "star" }));
    assert_eq!(icon(json!({ "trayIcon": { "kind": "preset", "preset": "gem" } })), json!({ "kind": "preset", "preset": "gem" }));
    assert_eq!(icon(json!({ "trayIcon": { "kind": "preset", "preset": "不存在" } })), json!({ "kind": "preset", "preset": "star" }));
    assert_eq!(icon(json!({ "trayIcon": { "kind": "glyph", "char": "🦊" } })), json!({ "kind": "glyph", "char": "🦊" }));
    assert_eq!(icon(json!({ "trayIcon": { "kind": "glyph", "char": "   " } })), json!({ "kind": "preset", "preset": "star" }));
    assert_eq!(
        icon(json!({ "trayIcon": { "kind": "image", "dataUrl": "data:image/png;base64,AAAA" } })),
        json!({ "kind": "image", "dataUrl": "data:image/png;base64,AAAA" })
    );
    assert_eq!(icon(json!({ "trayIcon": { "kind": "image", "dataUrl": "http://evil/x.png" } })), json!({ "kind": "preset", "preset": "star" }));
}

#[test]
fn normalize_reads_real_v8_config_and_round_trips_v9() {
    // v8.6.0 写出的真实 config.json 形状(便携版 data/config.json)
    let v8 = json!({
      "version": 1, "language": "system", "onboarded": true, "activeProfileId": "default",
      "profiles": [{
        "id": "default", "name": "快速捕获", "hotkey": "CommandOrControl+Shift+I", "vaultPath": "D:\\Notes\\MyVault",
        "target": { "mode": "daily", "folder": "日记", "format": "YYYY-MM-DD" },
        "insertion": { "position": "heading", "heading": "收集箱", "headingOrder": "bottom", "createHeadingIfMissing": true },
        "content": { "prefix": "", "suffix": "", "timestampPosition": "suffix", "timestampFormat": "HH:mm", "lineFormat": "bullet", "tags": [] }
      }, {
        "id": "profile-2", "name": "待办", "hotkey": "CommandOrControl+Alt+T", "vaultPath": "D:\\Notes\\Work",
        "target": { "mode": "folder", "folder": "Inbox", "namePattern": "YYYYMMDDHHmmss" },
        "insertion": { "position": "append", "heading": "收集箱", "headingOrder": "top", "createHeadingIfMissing": false },
        "content": { "prefix": "{{date}}", "suffix": "", "timestampPosition": "none", "timestampFormat": "HH:mm", "lineFormat": "task", "tags": ["todo"] }
      }],
      "launchAtLogin": false,
      "trayIcon": { "kind": "preset", "preset": "star" }
    });
    let cfg = normalize_config(&v8);
    assert_eq!(cfg.profiles.len(), 2);
    assert_eq!(cfg.profiles[1].vault_path, "D:\\Notes\\Work");
    assert_eq!(cfg.profiles[1].insertion.heading_order, HeadingOrder::Top);
    assert!(!cfg.profiles[1].insertion.create_heading_if_missing);
    // 写回去的 JSON 与 v8 逐字段相同, Mac 版与旧版都能继续读
    assert_eq!(serde_json::to_value(&cfg).unwrap(), v8);
}

#[test]
fn normalize_is_idempotent_v9() {
    let once = normalize_config(&json!({ "profiles": [{ "id": 7, "name": null, "target": { "mode": "fixed" } }], "onboarded": "yes" }));
    assert_eq!(once.profiles[0].id, "7");
    assert_eq!(once.profiles[0].name, "未命名");
    assert!(once.onboarded);
    assert_eq!(renormalize(&once), once);
}

#[test]
fn new_profile_id_skips_taken_v9() {
    let mut a = default_profile();
    a.id = "profile-2".into();
    assert_eq!(new_profile_id(&[a]), "profile-3");
}
