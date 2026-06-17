/**
 * [INPUT]: 无外部依赖, 纯函数
 * [OUTPUT]: 对外提供 formatDate(date, pattern) — moment 格式子集的日期格式化
 * [POS]: core/text 的底层基元, 被 template / content-processor / target-resolver 复用
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

// ============================================================================
//  date-format - moment 风格格式化的最小实现
//
//  为何自造而非引入 moment/dayjs:
//    Obsidian 日记格式仅用到极少数 token, 一个 800 字节的函数即可覆盖,
//    引入数十 KB 依赖是过度工程。简化是最高形式的复杂。
//
//  支持 token: YYYY YY MM M DD D HH H hh h mm m ss s dddd ddd A a
//  字面量转义: [文字] -> 原样输出方括号内文字
// ============================================================================

const WEEK_LONG = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];
const WEEK_SHORT = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];

const pad = (n: number): string => String(n).padStart(2, '0');

export function formatDate(d: Date, pattern: string): string {
  // token -> 取值函数。键按长度降序匹配, 保证 "YYYY" 先于 "YY"。
  const tokens: Record<string, () => string> = {
    YYYY: () => String(d.getFullYear()),
    YY: () => pad(d.getFullYear() % 100),
    MM: () => pad(d.getMonth() + 1),
    M: () => String(d.getMonth() + 1),
    DD: () => pad(d.getDate()),
    D: () => String(d.getDate()),
    HH: () => pad(d.getHours()),
    H: () => String(d.getHours()),
    hh: () => pad(((d.getHours() + 11) % 12) + 1),
    h: () => String(((d.getHours() + 11) % 12) + 1),
    mm: () => pad(d.getMinutes()),
    m: () => String(d.getMinutes()),
    ss: () => pad(d.getSeconds()),
    s: () => String(d.getSeconds()),
    dddd: () => WEEK_LONG[d.getDay()],
    ddd: () => WEEK_SHORT[d.getDay()],
    A: () => (d.getHours() < 12 ? 'AM' : 'PM'),
    a: () => (d.getHours() < 12 ? 'am' : 'pm'),
  };
  const keys = Object.keys(tokens).sort((a, b) => b.length - a.length);

  let out = '';
  for (let i = 0; i < pattern.length; ) {
    // 字面量块 [..] 原样输出
    if (pattern[i] === '[') {
      const end = pattern.indexOf(']', i);
      if (end === -1) { out += pattern.slice(i); break; }
      out += pattern.slice(i + 1, end);
      i = end + 1;
      continue;
    }
    // 贪婪匹配 token
    const key = keys.find((k) => pattern.startsWith(k, i));
    if (key) { out += tokens[key](); i += key.length; }
    else { out += pattern[i]; i++; }
  }
  return out;
}
