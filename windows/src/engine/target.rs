//! [INPUT]: 依赖 ./config 的 TargetSpec, ./date_format 的 format_date, ./time 的 LocalTime
//! [OUTPUT]: 对外提供 resolve_target_file(target, now) — 计算库内相对路径(以 / 分隔)
//! [POS]: engine 捕获管线的 WHERE-文件 维度, 移植自 v8 core/target-resolver.ts; 输出交给 writer 落盘
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use super::config::TargetSpec;
use super::date_format::format_date;
use super::time::LocalTime;

// ============================================================================
//  target - 三种定位模式收敛为一条路径计算
//
//  日记 = 按天粒度命名的文件, 文件夹新笔记 = 按秒粒度命名的文件。
//  每个路径段剔除 Windows 文件名非法字符; '..' 段保留, 交给 writer 拦截越界。
// ============================================================================

pub fn resolve_target_file(target: &TargetSpec, now: &LocalTime) -> String {
    let (folder, pattern) = match target {
        TargetSpec::Fixed { file } => {
            let joined: Vec<String> = split_rel(file).into_iter().map(sanitize_seg).collect();
            return ensure_md(joined.join("/"));
        }
        TargetSpec::Daily { folder, format } => (folder, format.as_str()),
        TargetSpec::Folder { folder, name_pattern } => (folder, name_pattern.as_str()),
    };
    let mut segs: Vec<String> = split_rel(folder).into_iter().map(sanitize_seg).collect();
    segs.push(sanitize_seg(&format_date(now, pattern)) + ".md");
    segs.join("/")
}

/// 反斜杠归一为 /, 去掉空段与 "." 段
fn split_rel(p: &str) -> Vec<&str> {
    p.split(['/', '\\']).filter(|s| !s.is_empty() && *s != ".").collect()
}

/// 单段内的 < > : " | ? * 与控制字符替换为 _
fn sanitize_seg(seg: &str) -> String {
    if seg == ".." {
        return seg.to_string();
    }
    seg.chars().map(|c| if matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') || (c as u32) < 0x20 { '_' } else { c }).collect()
}

fn ensure_md(p: String) -> String {
    if p.ends_with(".md") { p } else { p + ".md" }
}
