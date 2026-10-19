//! [INPUT]: 依赖 std::fs / std::env, serde_json 的 Value, ./config 的 Profile/TargetSpec
//! [OUTPUT]: 对外提供 VaultInfo / DailyNoteSettings / detect_vaults() / detect_vaults_in(file) / detect_daily_note_settings(vault) / seed_profile_vault(profile, vaults)
//! [POS]: engine 与 Obsidian 既有配置的桥接层, 移植自 v8 core/vault.ts + main.ts 的 autoSeedVault; 让首次运行不必手动找库
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::config::{Profile, TargetSpec};

// ============================================================================
//  vault - 读取 Obsidian 已有的设置, 顺应用户习惯而非另起炉灶
//
//  库列表   : <配置目录>/obsidian/obsidian.json 的 vaults 字段
//  日记设置 : <库>/.obsidian/daily-notes.json 的 folder / format
//  format 为空串时 Obsidian 按 YYYY-MM-DD 命名, 这里与之对齐(v8 会生成名为 ".md" 的文件)。
// ============================================================================

#[derive(Clone, Debug, PartialEq)]
pub struct VaultInfo {
    pub id: String,
    pub name: String,
    pub path: String,
    /// Obsidian 当前打开着这个库
    pub open: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DailyNoteSettings {
    pub folder: String,
    pub format: String,
}

/// Obsidian 全局配置文件路径(按平台)
pub fn obsidian_config_path() -> PathBuf {
    let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_default();
    if cfg!(windows) {
        let appdata = std::env::var("APPDATA").unwrap_or_else(|_| format!("{home}\\AppData\\Roaming"));
        Path::new(&appdata).join("obsidian").join("obsidian.json")
    } else if cfg!(target_os = "macos") {
        Path::new(&home).join("Library/Application Support/obsidian/obsidian.json")
    } else {
        Path::new(&home).join(".config/obsidian/obsidian.json")
    }
}

/// 本机所有 Obsidian 库; 探测失败返回空列表
pub fn detect_vaults() -> Vec<VaultInfo> {
    detect_vaults_in(&obsidian_config_path())
}

pub fn detect_vaults_in(file: &Path) -> Vec<VaultInfo> {
    let Some(raw) = fs::read_to_string(file).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()) else {
        return Vec::new();
    };
    let Some(vaults) = raw.get("vaults").and_then(Value::as_object) else {
        return Vec::new();
    };
    vaults
        .iter()
        .filter_map(|(id, v)| {
            let path = v.get("path").and_then(Value::as_str).filter(|p| !p.is_empty())?;
            Some(VaultInfo {
                id: id.clone(),
                name: basename(path).to_string(),
                path: path.to_string(),
                open: v.get("open").and_then(Value::as_bool).unwrap_or(false),
            })
        })
        .collect()
}

/// 读取某库的日记核心插件设置, 缺失时给出 Obsidian 默认值
pub fn detect_daily_note_settings(vault: &str) -> DailyNoteSettings {
    let file = Path::new(vault).join(".obsidian").join("daily-notes.json");
    let raw = fs::read_to_string(file).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok());
    let get = |k: &str| raw.as_ref().and_then(|r| r.get(k)).and_then(Value::as_str).unwrap_or("").to_string();
    let format = get("format");
    DailyNoteSettings { folder: get("folder"), format: if format.is_empty() { "YYYY-MM-DD".into() } else { format } }
}

/// profile 没有可用的库时, 自动绑定本机的 Obsidian 库(优先 Obsidian 正打开的那个)。
/// 日记模式下顺带套用该库的日记插件设置。返回 true = profile 现在有可用的库。
pub fn seed_profile_vault(profile: &mut Profile, vaults: &[VaultInfo]) -> bool {
    if !profile.vault_path.is_empty() && Path::new(&profile.vault_path).exists() {
        return true;
    }
    let valid: Vec<&VaultInfo> = vaults.iter().filter(|v| Path::new(&v.path).exists()).collect();
    let Some(picked) = valid.iter().find(|v| v.open).or(valid.first()) else {
        return false;
    };
    profile.vault_path = picked.path.clone();
    if matches!(profile.target, TargetSpec::Daily { .. }) {
        let daily = detect_daily_note_settings(&picked.path);
        profile.target = TargetSpec::Daily { folder: daily.folder, format: daily.format };
    }
    true
}

/// 同时认 / 与 \ 的文件名提取(Windows 路径在任何平台上都能取对)
pub fn basename(path: &str) -> &str {
    path.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or(path)
}
