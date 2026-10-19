//! [INPUT]: 依赖 std::fs / std::path, ./insert 的 insert_content, ./config 的 InsertionSpec
//! [OUTPUT]: 对外提供 write_entry(vault, rel_file, insertion, entry) 与 WriteError
//! [POS]: engine 捕获管线中唯一触碰文件系统的环节, 移植自 v8 core/writer.ts: 越界拦截 → 建目录 → 读旧文 → 插入 → 原子写
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::config::InsertionSpec;
use super::insert::insert_content;

// ============================================================================
//  writer - 落盘
//
//  越界拦截: 相对路径逐段解析, 任何把路径带出库根目录的 '..' 都拒绝写入。
//  原子写  : 先写 <文件>.tmp-<pid>, 再 rename 覆盖; 失败时删除临时文件。
//  编码    : 旧文件不是合法 UTF-8 时拒绝写入(v8 会有损转换后覆盖原文件)。
// ============================================================================

#[derive(Debug)]
pub enum WriteError {
    /// 目标越出笔记库范围
    OutsideVault(String),
    /// 已有文件不是 UTF-8 文本
    NotUtf8(PathBuf),
    Io(io::Error),
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WriteError::OutsideVault(rel) => write!(f, "目标越出笔记库范围: {rel}"),
            WriteError::NotUtf8(p) => write!(f, "文件不是 UTF-8 文本, 已停止写入: {}", p.display()),
            WriteError::Io(e) => write!(f, "{e}"),
        }
    }
}

impl From<io::Error> for WriteError {
    fn from(e: io::Error) -> Self {
        WriteError::Io(e)
    }
}

pub fn write_entry(vault: &Path, rel_file: &str, insertion: &InsertionSpec, entry: &str) -> Result<PathBuf, WriteError> {
    let abs = resolve_within_vault(vault, rel_file)?;
    if let Some(dir) = abs.parent() {
        fs::create_dir_all(dir)?;
    }
    let existing = match fs::read(&abs) {
        Ok(bytes) => String::from_utf8(bytes).map_err(|_| WriteError::NotUtf8(abs.clone()))?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.into()),
    };
    atomic_write(&abs, &insert_content(&existing, insertion, entry))?;
    Ok(abs)
}

/// rel_file 用 / 分隔(target 已归一); 逐段下钻, 退到库根之上即越界
fn resolve_within_vault(vault: &Path, rel_file: &str) -> Result<PathBuf, WriteError> {
    let outside = || WriteError::OutsideVault(rel_file.to_string());
    let mut parts: Vec<&str> = Vec::new();
    for seg in rel_file.split(['/', '\\']) {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop().ok_or_else(outside)?;
            }
            s => parts.push(s),
        }
    }
    if parts.is_empty() {
        return Err(outside());
    }
    let root = if vault.is_absolute() { vault.to_path_buf() } else { std::env::current_dir()?.join(vault) };
    Ok(parts.iter().fold(root, |acc, p| acc.join(p)))
}

fn atomic_write(abs: &Path, data: &str) -> io::Result<()> {
    let mut tmp = abs.as_os_str().to_owned();
    tmp.push(format!(".tmp-{}", std::process::id()));
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, data).and_then(|_| fs::rename(&tmp, abs)).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}
