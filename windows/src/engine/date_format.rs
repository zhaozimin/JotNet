//! [INPUT]: 依赖 ./time 的 LocalTime
//! [OUTPUT]: 对外提供 format_date(t, pattern) — moment 风格日期格式化
//! [POS]: engine 的文本基元, 被 template / content / target 共用, 移植自 v8 core/text/date-format.ts
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use super::time::LocalTime;

// ============================================================================
//  date_format - moment 风格格式化的最小实现
//
//  Obsidian 日记格式只用到极少数 token, 一张 token 表即可覆盖, 不引入日期库。
//  支持: YYYY YY MM M DD D HH H hh h mm m ss s dddd ddd A a
//  字面量: [文字] 原样输出方括号内文字
//  token 表按长度降序排列, 保证 "YYYY" 先于 "YY"、"dddd" 先于 "ddd"。
// ============================================================================

const WEEK_LONG: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const WEEK_SHORT: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

const TOKENS: [&str; 18] = [
    "YYYY", "dddd", "ddd", "YY", "MM", "DD", "HH", "hh", "mm", "ss", "M", "D", "H", "h", "m", "s", "A", "a",
];

pub fn format_date(t: &LocalTime, pattern: &str) -> String {
    let mut out = String::with_capacity(pattern.len() + 8);
    let mut i = 0;
    while i < pattern.len() {
        let rest = &pattern[i..];
        // 字面量块 [..] 原样输出; 缺右括号则余下全部原样输出
        if rest.starts_with('[') {
            match rest.find(']') {
                Some(end) => {
                    out.push_str(&rest[1..end]);
                    i += end + 1;
                }
                None => {
                    out.push_str(rest);
                    break;
                }
            }
            continue;
        }
        match TOKENS.iter().find(|k| rest.starts_with(**k)) {
            Some(k) => {
                out.push_str(&token_value(t, k));
                i += k.len();
            }
            None => {
                let ch = rest.chars().next().unwrap_or_default();
                out.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    out
}

fn token_value(t: &LocalTime, token: &str) -> String {
    let h12 = (t.hour + 11) % 12 + 1;
    match token {
        "YYYY" => t.year.to_string(),
        "YY" => format!("{:02}", t.year.rem_euclid(100)),
        "MM" => format!("{:02}", t.month),
        "M" => t.month.to_string(),
        "DD" => format!("{:02}", t.day),
        "D" => t.day.to_string(),
        "HH" => format!("{:02}", t.hour),
        "H" => t.hour.to_string(),
        "hh" => format!("{h12:02}"),
        "h" => h12.to_string(),
        "mm" => format!("{:02}", t.minute),
        "m" => t.minute.to_string(),
        "ss" => format!("{:02}", t.second),
        "s" => t.second.to_string(),
        "dddd" => WEEK_LONG[t.weekday()].to_string(),
        "ddd" => WEEK_SHORT[t.weekday()].to_string(),
        "A" => if t.hour < 12 { "AM" } else { "PM" }.to_string(),
        "a" => if t.hour < 12 { "am" } else { "pm" }.to_string(),
        _ => String::new(),
    }
}
