//! [INPUT]: 依赖 serde/serde_json 的序列化, ./i18n 的 Language
//! [OUTPUT]: 对外提供 AppConfig/Profile/TargetSpec/InsertionSpec/ContentSpec/TrayIconSpec 契约类型, normalize_config/load_config/save_config, default_config/default_profile/new_profile_id
//! [POS]: engine 的配置单一真相源, 合并了 v8 shared/types.ts + shared/defaults.ts + core/config-store.ts; 磁盘格式与 v8 的 config.json 逐字段一致
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use std::fs;
use std::io;
use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use super::i18n::Language;

// ============================================================================
//  契约类型 - 一次捕获由三个正交问题决定:
//    WHERE-库  : Profile.vault_path
//    WHERE-文件: TargetSpec   (固定文件 / 当天日记 / 文件夹新笔记)
//    HOW       : InsertionSpec(文末 / 开头 / 标题段内)
//  外加内容加工 ContentSpec。字段名经 serde 输出为 v8 的 camelCase, 新旧版本共用同一份文件。
// ============================================================================

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub enum TargetSpec {
    Fixed { file: String },
    Daily { folder: String, format: String },
    Folder {
        folder: String,
        #[serde(rename = "namePattern")]
        name_pattern: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Position {
    Append,
    Prepend,
    Heading,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HeadingOrder {
    Top,
    Bottom,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InsertionSpec {
    pub position: Position,
    /// position == Heading 时生效, 如 "## 收集箱" 或 "收集箱"
    pub heading: String,
    /// 段首(紧随标题)还是段末(下一个同级标题之前)
    pub heading_order: HeadingOrder,
    /// 标题不存在时是否自动创建
    pub create_heading_if_missing: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TimestampPosition {
    None,
    Prefix,
    Suffix,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LineFormat {
    Plain,
    Bullet,
    Task,
    Quote,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentSpec {
    /// 前缀模板, 支持 {{date}} {{time}} {{datetime}} {{date:FMT}} {{clipboard}} {{weekday}}
    pub prefix: String,
    pub suffix: String,
    pub timestamp_position: TimestampPosition,
    /// moment 子集, 如 "HH:mm"
    pub timestamp_format: String,
    pub line_format: LineFormat,
    /// 不含 #, 如 ["灵感","inbox"]
    pub tags: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TrayPreset {
    Star,
    Avatar,
    Gem,
    Notepad,
}

impl TrayPreset {
    pub const ALL: [TrayPreset; 4] = [TrayPreset::Star, TrayPreset::Avatar, TrayPreset::Gem, TrayPreset::Notepad];

    fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.code() == s)
    }

    pub fn code(self) -> &'static str {
        match self {
            TrayPreset::Star => "star",
            TrayPreset::Avatar => "avatar",
            TrayPreset::Gem => "gem",
            TrayPreset::Notepad => "notepad",
        }
    }
}

/// 状态栏图标。Windows 版只渲染预设; glyph / image 来自 Mac 版, 原样保存, 显示时回落为星
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum TrayIconSpec {
    Preset { preset: TrayPreset },
    Glyph { char: String },
    Image {
        #[serde(rename = "dataUrl")]
        data_url: String,
    },
}

impl TrayIconSpec {
    /// Windows 上实际绘制的预设
    pub fn effective_preset(&self) -> TrayPreset {
        match self {
            TrayIconSpec::Preset { preset } => *preset,
            _ => TrayPreset::Star,
        }
    }
}

/// 一个捕获配置 = 绑定库 + WHERE + HOW + 内容加工 + 一个全局快捷键
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    /// Electron accelerator 字符串, 如 "CommandOrControl+Shift+I"; 空串 = 不绑定
    pub hotkey: String,
    /// 笔记库根目录绝对路径; 空串 = 尚未选择
    pub vault_path: String,
    pub target: TargetSpec,
    pub insertion: InsertionSpec,
    pub content: ContentSpec,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub version: u32,
    pub language: Language,
    pub onboarded: bool,
    /// 托盘单击与"再次启动"默认触发的 profile
    pub active_profile_id: String,
    pub profiles: Vec<Profile>,
    pub launch_at_login: bool,
    pub tray_icon: TrayIconSpec,
}

impl AppConfig {
    /// 按 id 取 profile, 找不到回落首个(normalize 保证至少有一个)
    pub fn profile(&self, id: &str) -> &Profile {
        self.profiles.iter().find(|p| p.id == id).unwrap_or(&self.profiles[0])
    }

    pub fn profile_index(&self, id: &str) -> usize {
        self.profiles.iter().position(|p| p.id == id).unwrap_or(0)
    }
}

// ============================================================================
//  默认值 - 写入当天日记的"## 收集箱"标题段末, 行首无序列表, 时间戳放内容后
//  结构性默认值(收集箱 / 日期 token)映射真实文件名, 跨语言保持字面量
// ============================================================================

pub const DEFAULT_HOTKEY: &str = "CommandOrControl+Shift+I";

pub fn default_profile() -> Profile {
    Profile {
        id: "default".into(),
        name: "快速捕获".into(),
        hotkey: DEFAULT_HOTKEY.into(),
        vault_path: String::new(),
        target: TargetSpec::Daily { folder: String::new(), format: "YYYY-MM-DD".into() },
        insertion: InsertionSpec {
            position: Position::Heading,
            heading: "收集箱".into(),
            heading_order: HeadingOrder::Bottom,
            create_heading_if_missing: true,
        },
        content: ContentSpec {
            prefix: String::new(),
            suffix: String::new(),
            timestamp_position: TimestampPosition::Suffix,
            timestamp_format: "HH:mm".into(),
            line_format: LineFormat::Bullet,
            tags: Vec::new(),
        },
    }
}

pub fn default_config() -> AppConfig {
    AppConfig {
        version: 1,
        language: Language::System,
        onboarded: false,
        active_profile_id: "default".into(),
        profiles: vec![default_profile()],
        launch_at_login: false,
        tray_icon: TrayIconSpec::Preset { preset: TrayPreset::Star },
    }
}

/// 新 profile id: 基于序号, 跳过已占用的
pub fn new_profile_id(existing: &[Profile]) -> String {
    let mut n = existing.len() + 1;
    while existing.iter().any(|p| p.id == format!("profile-{n}")) {
        n += 1;
    }
    format!("profile-{n}")
}

// ============================================================================
//  读写 - 文件损坏或缺失一律回落默认配置; 写入走临时文件 + rename 原子替换
// ============================================================================

const FILE: &str = "config.json";

pub fn load_config(dir: &Path) -> AppConfig {
    fs::read_to_string(dir.join(FILE))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .map(|v| normalize_config(&v))
        .unwrap_or_else(default_config)
}

pub fn save_config(dir: &Path, cfg: &AppConfig) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let json = serde_json::to_string_pretty(cfg).map_err(io::Error::other)?;
    let tmp = dir.join(format!("{FILE}.tmp-{}", std::process::id()));
    fs::write(&tmp, json)?;
    fs::rename(&tmp, dir.join(FILE)).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

// ============================================================================
//  归一化 - 任何来源的 JSON 都收敛为合法 AppConfig(幂等)
//
//  不信任输入: 文件可能被手改。缺字段补默认、坏 profile 补全、空列表回落、
//  孤立的 activeProfileId 指回首个 profile, 让"配置损坏"不成为运行时分支。
//  迁移: 旧版库挂在顶层 vaultPath, 作为种子喂给没有自带库的 profile;
//        旧版 content.timestamp 布尔值迁移为 timestampPosition。
// ============================================================================

pub fn normalize_config(raw: &Value) -> AppConfig {
    let def = default_config();
    let legacy_vault = raw.get("vaultPath").and_then(Value::as_str).unwrap_or("");

    let mut profiles: Vec<Profile> = match raw.get("profiles") {
        Some(Value::Array(list)) => list.iter().filter(|p| p.is_object()).map(|p| normalize_profile(p, legacy_vault)).collect(),
        Some(_) => Vec::new(),
        None => def.profiles.clone(),
    };
    if profiles.is_empty() {
        profiles.push(default_profile());
    }

    let active = raw.get("activeProfileId").and_then(Value::as_str).unwrap_or(&def.active_profile_id);
    let active_profile_id = if profiles.iter().any(|p| p.id == active) { active.to_string() } else { profiles[0].id.clone() };

    AppConfig {
        version: 1,
        language: Language::normalize(raw.get("language")),
        onboarded: truthy(raw.get("onboarded")),
        active_profile_id,
        profiles,
        launch_at_login: truthy(raw.get("launchAtLogin")),
        tray_icon: normalize_tray_icon(raw.get("trayIcon")),
    }
}

/// 已是强类型的配置再过一遍归一(设置页提交时用), 保证与磁盘读入同一套规则
pub fn renormalize(cfg: &AppConfig) -> AppConfig {
    let v = serde_json::to_value(cfg).unwrap_or(Value::Null);
    normalize_config(&v)
}

fn normalize_profile(p: &Value, legacy_vault: &str) -> Profile {
    let def = default_profile();
    let own = p.get("vaultPath").and_then(Value::as_str).unwrap_or("");
    Profile {
        id: js_string(p.get("id"), "profile"),
        name: js_string(p.get("name"), "未命名"),
        hotkey: p.get("hotkey").and_then(Value::as_str).unwrap_or("").to_string(),
        vault_path: if own.is_empty() { legacy_vault.to_string() } else { own.to_string() },
        target: normalize_target(p.get("target")),
        insertion: normalize_insertion(p.get("insertion"), &def.insertion),
        content: normalize_content(p.get("content"), &def.content),
    }
}

fn normalize_target(t: Option<&Value>) -> TargetSpec {
    let field = |k: &str, d: &str| js_string(t.and_then(|t| t.get(k)), d);
    match t.and_then(|t| t.get("mode")).and_then(Value::as_str) {
        Some("fixed") => TargetSpec::Fixed { file: field("file", "") },
        Some("folder") => TargetSpec::Folder { folder: field("folder", ""), name_pattern: field("namePattern", "YYYY-MM-DD HHmmss") },
        _ => TargetSpec::Daily { folder: field("folder", ""), format: field("format", "YYYY-MM-DD") },
    }
}

fn normalize_insertion(i: Option<&Value>, def: &InsertionSpec) -> InsertionSpec {
    let get = |k: &str| i.and_then(|i| i.get(k));
    InsertionSpec {
        position: match get("position").and_then(Value::as_str) {
            Some("append") => Position::Append,
            Some("prepend") => Position::Prepend,
            Some("heading") => Position::Heading,
            _ => def.position,
        },
        heading: match get("heading") {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Null) => String::new(),
            _ => def.heading.clone(),
        },
        heading_order: if get("headingOrder").and_then(Value::as_str) == Some("top") { HeadingOrder::Top } else { HeadingOrder::Bottom },
        // v8 只认字面量 false 为"不创建"
        create_heading_if_missing: get("createHeadingIfMissing") != Some(&Value::Bool(false)),
    }
}

fn normalize_content(c: Option<&Value>, def: &ContentSpec) -> ContentSpec {
    let get = |k: &str| c.and_then(|c| c.get(k));
    let text = |k: &str, d: &str| get(k).and_then(Value::as_str).unwrap_or(d).to_string();
    let timestamp_position = match get("timestampPosition").and_then(Value::as_str) {
        Some("none") => TimestampPosition::None,
        Some("prefix") => TimestampPosition::Prefix,
        Some("suffix") => TimestampPosition::Suffix,
        _ => match get("timestamp") {
            Some(Value::Bool(true)) => TimestampPosition::Prefix,
            Some(Value::Bool(false)) => TimestampPosition::None,
            _ => def.timestamp_position,
        },
    };
    let line_format = match get("lineFormat").and_then(Value::as_str) {
        Some("plain") => LineFormat::Plain,
        Some("task") => LineFormat::Task,
        Some("quote") => LineFormat::Quote,
        _ => LineFormat::Bullet,
    };
    let tags = match get("tags") {
        Some(Value::Array(list)) => list.iter().map(|t| js_string(Some(t), "")).collect(),
        _ => Vec::new(),
    };
    ContentSpec {
        prefix: text("prefix", ""),
        suffix: text("suffix", ""),
        timestamp_position,
        timestamp_format: text("timestampFormat", "HH:mm"),
        line_format,
        tags,
    }
}

fn normalize_tray_icon(t: Option<&Value>) -> TrayIconSpec {
    let star = TrayIconSpec::Preset { preset: TrayPreset::Star };
    let Some(t) = t.filter(|t| t.is_object()) else { return star };
    match t.get("kind").and_then(Value::as_str) {
        Some("glyph") => {
            let ch = js_string(t.get("char"), "").trim().to_string();
            if ch.is_empty() { star } else { TrayIconSpec::Glyph { char: ch } }
        }
        Some("image") => {
            let url = js_string(t.get("dataUrl"), "");
            if url.starts_with("data:image/") { TrayIconSpec::Image { data_url: url } } else { star }
        }
        _ => {
            let preset = t.get("preset").and_then(Value::as_str).and_then(TrayPreset::parse).unwrap_or(TrayPreset::Star);
            TrayIconSpec::Preset { preset }
        }
    }
}

/// JS 的 String(v ?? d): 缺失或 null 取默认值, 数字与布尔转成文本
fn js_string(v: Option<&Value>, d: &str) -> String {
    match v {
        None | Some(Value::Null) => d.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(_) => d.to_string(),
    }
}

/// JS 的 !!v 真值规则
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}
