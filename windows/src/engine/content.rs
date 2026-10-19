//! [INPUT]: 依赖 ./config 的 ContentSpec/LineFormat/TimestampPosition, ./template 的 render_template/TemplateContext, ./date_format 的 format_date
//! [OUTPUT]: 对外提供 process_content(text, spec, ctx) — 原始文本加工成最终条目
//! [POS]: engine 捕获管线第一站(内容相), 移植自 v8 core/content-processor.ts; 设置页预览也调用它, 预览与落盘同源
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use super::config::{ContentSpec, LineFormat, TimestampPosition};
use super::date_format::format_date;
use super::template::{TemplateContext, render_template};

// ============================================================================
//  content - 拼装顺序: [时间戳] 前缀 正文 后缀 [时间戳] 标签, 以空格相连;
//  再给每一行加行首标记。plain 的标记是空串, 无需特殊分支。
// ============================================================================

fn line_marker(f: LineFormat) -> &'static str {
    match f {
        LineFormat::Plain => "",
        LineFormat::Bullet => "- ",
        LineFormat::Task => "- [ ] ",
        LineFormat::Quote => "> ",
    }
}

pub fn process_content(text: &str, spec: &ContentSpec, ctx: &TemplateContext) -> String {
    let ts = match spec.timestamp_position {
        TimestampPosition::None => String::new(),
        _ => format_date(&ctx.now, &spec.timestamp_format),
    };

    let mut segments: Vec<String> = Vec::with_capacity(6);
    if spec.timestamp_position == TimestampPosition::Prefix && !ts.is_empty() {
        segments.push(ts.clone());
    }
    if !spec.prefix.is_empty() {
        segments.push(render_template(&spec.prefix, ctx));
    }
    segments.push(text.to_string());
    if !spec.suffix.is_empty() {
        segments.push(render_template(&spec.suffix, ctx));
    }
    if spec.timestamp_position == TimestampPosition::Suffix && !ts.is_empty() {
        segments.push(ts);
    }
    if !spec.tags.is_empty() {
        let tags: Vec<String> = spec.tags.iter().map(|t| format!("#{}", t.trim_start_matches('#'))).collect();
        segments.push(tags.join(" "));
    }

    let marker = line_marker(spec.line_format);
    segments.join(" ").split('\n').map(|line| format!("{marker}{line}")).collect::<Vec<_>>().join("\n")
}
