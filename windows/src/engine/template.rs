//! [INPUT]: 依赖 ./date_format 的 format_date, ./time 的 LocalTime
//! [OUTPUT]: 对外提供 render_template(tpl, ctx) 与 TemplateContext
//! [POS]: engine 的 {{token}} 渲染器, 被 content 用于前缀/后缀, 移植自 v8 core/text/template.ts
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use super::date_format::format_date;
use super::time::LocalTime;

// ============================================================================
//  template - {{token}} 占位符渲染
//
//  日期、时间、剪贴板等动态内容全部走同一套 token, 不为每种值开分支。
//  支持: {{date}} {{time}} {{datetime}} {{weekday}} {{clipboard}} {{date:自定义格式}}
//  未知 token 输出空串。匹配规则与 v8 的 /\{\{([^}]+)\}\}/g 一致。
// ============================================================================

pub struct TemplateContext<'a> {
    /// 捕获发生的时刻(调用方注入, 引擎保持纯净)
    pub now: LocalTime,
    /// 系统剪贴板文本(win 层注入)
    pub clipboard: &'a str,
}

pub fn render_template(tpl: &str, ctx: &TemplateContext) -> String {
    let mut out = String::with_capacity(tpl.len());
    let mut i = 0;
    while i < tpl.len() {
        let rest = &tpl[i..];
        if let Some(inner) = token_at(rest) {
            out.push_str(&resolve(inner.trim(), ctx));
            i += inner.len() + 4;
            continue;
        }
        let ch = rest.chars().next().unwrap_or_default();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// rest 以 "{{内容}}" 开头时返回内容; 内容非空且不含 '}'
fn token_at(rest: &str) -> Option<&str> {
    let body = rest.strip_prefix("{{")?;
    let close = body.find('}')?;
    (close > 0 && body[close..].starts_with("}}")).then(|| &body[..close])
}

fn resolve(expr: &str, ctx: &TemplateContext) -> String {
    if let Some(fmt) = expr.strip_prefix("date:").filter(|f| !f.is_empty()) {
        return format_date(&ctx.now, fmt.trim());
    }
    match expr {
        "date" => format_date(&ctx.now, "YYYY-MM-DD"),
        "time" => format_date(&ctx.now, "HH:mm"),
        "datetime" => format_date(&ctx.now, "YYYY-MM-DD HH:mm"),
        "weekday" => format_date(&ctx.now, "dddd"),
        "clipboard" => ctx.clipboard.to_string(),
        _ => String::new(),
    }
}
