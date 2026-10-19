/*
 * [INPUT]: engine 捕获管线、临时库与文件系统
 * [OUTPUT]: 捕获落盘与库探测断言
 * [POS]: Windows 纯逻辑集成测试
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */
// ============================================================================
//  capture.rs - 捕获管线落盘集成测试, 移植自 v8 test/integration.test.js
//
//  在临时目录里建一个假库, 走完整 capture(): 内容加工 → 定位 → 插入 → 原子写。
//  另含库探测(vault)的落盘测试。
//  [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
// ============================================================================

use std::fs;
use std::path::PathBuf;

use jotnet::engine::capture::capture;
use jotnet::engine::config::*;
use jotnet::engine::template::TemplateContext;
use jotnet::engine::time::LocalTime;
use jotnet::engine::vault::{basename, detect_daily_note_settings, detect_vaults_in, seed_profile_vault};
use jotnet::engine::writer::WriteError;

const D: LocalTime = LocalTime { year: 2026, month: 6, day: 15, hour: 9, minute: 30, second: 5 };

/// 测试结束自动删除的临时目录
struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!("jotnet-{tag}-{}-{:?}", std::process::id(), std::thread::current().id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        TempDir(p)
    }
    fn path(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn daily_profile(vault: &str) -> Profile {
    Profile {
        id: "t".into(),
        name: "t".into(),
        hotkey: String::new(),
        vault_path: vault.into(),
        target: TargetSpec::Daily { folder: "日记".into(), format: "YYYY-MM-DD".into() },
        insertion: InsertionSpec { position: Position::Heading, heading: "收集箱".into(), heading_order: HeadingOrder::Bottom, create_heading_if_missing: true },
        content: ContentSpec {
            prefix: String::new(),
            suffix: String::new(),
            timestamp_position: TimestampPosition::Prefix,
            timestamp_format: "HH:mm".into(),
            line_format: LineFormat::Bullet,
            tags: Vec::new(),
        },
    }
}

fn at(now: LocalTime) -> TemplateContext<'static> {
    TemplateContext { now, clipboard: "" }
}

#[test]
fn capture_creates_daily_note_with_heading() {
    let vault = TempDir::new("daily");
    let r = capture(&daily_profile(&vault.path()), "第一个想法", &at(D)).unwrap();
    assert_eq!(r.rel_file, "日记/2026-06-15.md");
    let text = fs::read_to_string(&r.abs_path).expect("日记文件应被创建");
    assert!(text.contains("## 收集箱"));
    assert!(text.contains("- 09:30 第一个想法"));
}

#[test]
fn capture_accumulates_under_same_heading() {
    let vault = TempDir::new("accum");
    let p = daily_profile(&vault.path());
    capture(&p, "想法一", &at(D)).unwrap();
    let r2 = capture(&p, "想法二", &at(LocalTime::new(2026, 6, 15, 10, 0, 0))).unwrap();
    let text = fs::read_to_string(&r2.abs_path).unwrap();
    let (i1, i2) = (text.find("想法一").unwrap(), text.find("想法二").unwrap());
    assert!(i2 > i1, "想法二应在想法一之后(段末追加)");
    assert_eq!(text.matches("## 收集箱").count(), 1, "标题不应重复创建");
}

#[test]
fn capture_blocks_path_traversal() {
    let vault = TempDir::new("evil");
    let mut p = daily_profile(&vault.path());
    p.target = TargetSpec::Fixed { file: "../../../../../../tmp/jotnet-escape-should-not-exist.md".into() };
    p.insertion.position = Position::Append;
    let err = capture(&p, "恶意", &at(D)).err().expect("应拒绝写入");
    assert!(matches!(err, WriteError::OutsideVault(_)));
    assert!(err.to_string().contains("越出笔记库"));
    assert!(!std::path::Path::new("/tmp/jotnet-escape-should-not-exist.md").exists(), "绝不应写出库外");
}

#[test]
fn capture_fixed_file_append() {
    let vault = TempDir::new("fixed");
    let mut p = daily_profile(&vault.path());
    p.target = TargetSpec::Fixed { file: "Inbox.md".into() };
    p.insertion.position = Position::Append;
    p.content.timestamp_position = TimestampPosition::None;
    p.content.line_format = LineFormat::Task;
    let r = capture(&p, "待办事项", &at(D)).unwrap();
    assert_eq!(r.rel_file, "Inbox.md");
    assert_eq!(fs::read_to_string(&r.abs_path).unwrap(), "- [ ] 待办事项\n");
}

#[test]
fn capture_refuses_non_utf8_file_v9() {
    let vault = TempDir::new("gbk");
    let file = vault.0.join("Inbox.md");
    fs::write(&file, [0xC4, 0xE3, 0xBA, 0xC3, b'\n']).unwrap(); // GBK 编码的「你好」
    let mut p = daily_profile(&vault.path());
    p.target = TargetSpec::Fixed { file: "Inbox.md".into() };
    p.insertion.position = Position::Append;
    assert!(matches!(capture(&p, "x", &at(D)), Err(WriteError::NotUtf8(_))));
    assert_eq!(fs::read(&file).unwrap(), [0xC4, 0xE3, 0xBA, 0xC3, b'\n'], "原文件不得被改写");
}

#[test]
fn capture_leaves_no_temp_files_v9() {
    let vault = TempDir::new("tmp");
    let r = capture(&daily_profile(&vault.path()), "x", &at(D)).unwrap();
    let names: Vec<String> = fs::read_dir(r.abs_path.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names, vec!["2026-06-15.md".to_string()]);
}

// ===== 库探测 =====

#[test]
fn vault_detection_and_seeding_v9() {
    let home = TempDir::new("obs");
    let open_vault = home.0.join("工作库");
    let other_vault = home.0.join("个人库");
    fs::create_dir_all(open_vault.join(".obsidian")).unwrap();
    fs::create_dir_all(&other_vault).unwrap();
    fs::write(open_vault.join(".obsidian/daily-notes.json"), r#"{"folder":"Daily","format":""}"#).unwrap();
    let cfg = home.0.join("obsidian.json");
    let json = serde_json::json!({ "vaults": {
        "a": { "path": other_vault.to_string_lossy(), "ts": 1 },
        "b": { "path": open_vault.to_string_lossy(), "ts": 2, "open": true },
        "c": { "path": home.0.join("已删除").to_string_lossy() },
        "d": { "ts": 3 }
    }});
    fs::write(&cfg, json.to_string()).unwrap();

    let vaults = detect_vaults_in(&cfg);
    assert_eq!(vaults.len(), 3, "缺 path 的条目被丢弃");

    let mut p = default_profile();
    assert!(seed_profile_vault(&mut p, &vaults));
    assert_eq!(p.vault_path, open_vault.to_string_lossy(), "优先 Obsidian 正打开的库");
    // 日记插件 format 为空串时按 Obsidian 默认 YYYY-MM-DD
    assert_eq!(p.target, TargetSpec::Daily { folder: "Daily".into(), format: "YYYY-MM-DD".into() });

    let missing = detect_daily_note_settings(&other_vault.to_string_lossy());
    assert_eq!((missing.folder.as_str(), missing.format.as_str()), ("", "YYYY-MM-DD"));
    assert!(detect_vaults_in(&home.0.join("不存在.json")).is_empty());
}

#[test]
fn basename_handles_windows_paths_v9() {
    assert_eq!(basename("D:\\Notes\\MyVault"), "MyVault");
    assert_eq!(basename("/Users/a/库/"), "库");
}
