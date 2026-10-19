//! [INPUT]: 依赖 ./config 的 Profile, ./content 的 process_content, ./target 的 resolve_target_file, ./writer 的 write_entry, ./template 的 TemplateContext
//! [OUTPUT]: 对外提供 capture(profile, text, ctx) 与 CaptureResult
//! [POS]: engine 的编排者, 三步串起 内容相 → 位置相 → 落盘, 移植自 v8 core/capture.ts; win 层提交捕获时只调这一个函数
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use std::path::{Path, PathBuf};

use super::config::Profile;
use super::content::process_content;
use super::target::resolve_target_file;
use super::template::TemplateContext;
use super::writer::{WriteError, write_entry};

pub struct CaptureResult {
    /// 实际写入的绝对路径
    pub abs_path: PathBuf,
    /// 库内相对路径(用于提示)
    pub rel_file: String,
    /// 最终落盘的条目文本
    pub entry: String,
}

pub fn capture(profile: &Profile, text: &str, ctx: &TemplateContext) -> Result<CaptureResult, WriteError> {
    let entry = process_content(text, &profile.content, ctx);
    let rel_file = resolve_target_file(&profile.target, &ctx.now);
    let abs_path = write_entry(Path::new(&profile.vault_path), &rel_file, &profile.insertion, &entry)?;
    Ok(CaptureResult { abs_path, rel_file, entry })
}
