//! [INPUT]: 依赖 ./config 的 InsertionSpec/Position/HeadingOrder
//! [OUTPUT]: 对外提供 insert_content(existing, spec, entry) — 把条目插入文件全文, 返回新全文
//! [POS]: engine 捕获管线的 HOW 维度, 纯字符串运算不碰文件系统, 移植自 v8 core/insert.ts; 被 writer 调用
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use super::config::{HeadingOrder, InsertionSpec, Position};

// ============================================================================
//  insert - 三种插入位置
//
//  文末追加 : 去掉尾部换行后接一行
//  正文开头 : 跳过 YAML frontmatter(兼容 CRLF), 插在正文第一行之前
//  标题段内 : 找到标题(跳过代码围栏里的 #), 插在段首或段末; 标题不存在时按配置创建
//  与 v8 的唯一差异: CRLF 文件里的标题行也能被识别(v8 的正则因行尾 \r 匹配失败, 会重复建标题)。
// ============================================================================

pub fn insert_content(existing: &str, spec: &InsertionSpec, entry: &str) -> String {
    match spec.position {
        Position::Append => append_to_end(existing, entry),
        Position::Prepend => prepend_to_body(existing, entry),
        Position::Heading => insert_under_heading(existing, spec, entry),
    }
}

fn append_to_end(existing: &str, entry: &str) -> String {
    if existing.trim().is_empty() {
        return format!("{entry}\n");
    }
    format!("{}\n{entry}\n", existing.trim_end_matches('\n'))
}

fn prepend_to_body(existing: &str, entry: &str) -> String {
    if existing.trim().is_empty() {
        return format!("{entry}\n");
    }
    let (fm, body) = split_frontmatter(existing);
    let sep = if !fm.is_empty() && !fm.ends_with('\n') { "\n" } else { "" };
    format!("{fm}{sep}{entry}\n{}", strip_leading_newlines(body))
}

/// 识别开头的 ---\n … \n---[空白](\n|结尾), 与 v8 的正则同义
fn split_frontmatter(text: &str) -> (&str, &str) {
    let open = if text.starts_with("---\r\n") {
        5
    } else if text.starts_with("---\n") {
        4
    } else {
        return ("", text);
    };
    let bytes = text.as_bytes();
    for k in open..bytes.len() {
        let rest = &text[k..];
        let after_close = if rest.starts_with("\r\n---") {
            k + 5
        } else if rest.starts_with("\n---") {
            k + 4
        } else {
            continue;
        };
        let mut j = after_close;
        while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
            j += 1;
        }
        let end = if j == bytes.len() {
            j
        } else if text[j..].starts_with("\r\n") {
            j + 2
        } else if bytes[j] == b'\n' {
            j + 1
        } else {
            continue;
        };
        return (&text[..end], &text[end..]);
    }
    ("", text)
}

fn strip_leading_newlines(mut s: &str) -> &str {
    loop {
        if let Some(r) = s.strip_prefix("\r\n") {
            s = r;
        } else if let Some(r) = s.strip_prefix('\n') {
            s = r;
        } else {
            return s;
        }
    }
}

fn insert_under_heading(existing: &str, spec: &InsertionSpec, entry: &str) -> String {
    let heading = spec.heading.trim();
    if heading.is_empty() {
        return append_to_end(existing, entry);
    }

    let mut lines: Vec<&str> = existing.split('\n').collect();
    let mask = fence_mask(&lines);
    let Some((index, level)) = find_heading(&lines, heading, &mask) else {
        if !spec.create_heading_if_missing {
            return append_to_end(existing, entry);
        }
        let base = existing.trim_end_matches('\n');
        let prefix = if base.is_empty() { String::new() } else { format!("{base}\n\n") };
        return format!("{prefix}{}\n{entry}\n", normalize_heading(heading));
    };

    let at = match spec.heading_order {
        HeadingOrder::Top => index + 1,
        HeadingOrder::Bottom => {
            let mut end = find_section_end(&lines, index, level, &mask);
            while end - 1 > index && lines[end - 1].trim().is_empty() {
                end -= 1;
            }
            end
        }
    };
    let new_lines: Vec<&str> = entry.split('\n').collect();
    lines.splice(at..at, new_lines);
    lines.join("\n")
}

/// 逐行标注是否处于 ``` / ~~~ 代码围栏内(含围栏行本身)
fn fence_mask(lines: &[&str]) -> Vec<bool> {
    let mut open = false;
    lines
        .iter()
        .map(|l| {
            let t = l.trim_start();
            if t.starts_with("```") || t.starts_with("~~~") {
                open = !open;
                true
            } else {
                open
            }
        })
        .collect()
}

/// 标题行 = 1–6 个 # 后跟空白; 返回 (级别, # 之后的文本)
fn heading_parts(line: &str) -> Option<(usize, &str)> {
    let n = line.bytes().take_while(|b| *b == b'#').count();
    let rest = &line[n..];
    let ws = rest.chars().next().is_some_and(char::is_whitespace);
    ((1..=6).contains(&n) && ws).then_some((n, rest))
}

/// 文本相等即命中(去掉目标里的 # 前缀), 跳过代码围栏; 返回 (行号, 级别)
fn find_heading(lines: &[&str], target: &str, mask: &[bool]) -> Option<(usize, usize)> {
    let wanted = target.trim_start_matches('#').trim();
    lines.iter().enumerate().find_map(|(i, line)| {
        if mask[i] {
            return None;
        }
        let (level, title) = heading_parts(line)?;
        (title.trim() == wanted).then_some((i, level))
    })
}

/// 段落终点: 下一个级别 <= 当前级别的标题行(跳过代码围栏), 否则文件末尾
fn find_section_end(lines: &[&str], index: usize, level: usize, mask: &[bool]) -> usize {
    (index + 1..lines.len())
        .find(|&i| !mask[i] && heading_parts(lines[i]).is_some_and(|(l, _)| l <= level))
        .unwrap_or(lines.len())
}

/// 不带 # 的标题文本默认补为二级标题
fn normalize_heading(h: &str) -> String {
    if heading_parts(h).is_some() {
        return h.to_string();
    }
    format!("## {}", h.trim_start_matches('#').trim_start())
}
