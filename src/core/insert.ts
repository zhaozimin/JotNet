/**
 * [INPUT]: 依赖 ../shared/types 的 InsertionSpec
 * [OUTPUT]: 对外提供 insertContent(existing, spec, entry) — 把条目插入文件内容, 返回新全文
 * [POS]: core 管线"位置相"纯逻辑, 不碰文件系统, 被 writer 调用, 是 HOW 维度的实现
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import { InsertionSpec } from '../shared/types';

// ============================================================================
//  insert - 插入策略 (纯字符串变换, 无副作用, 易测)
//
//  三种位置: 文末追加 / 正文开头(避开 frontmatter) / 标题段内。
//  标题插入是最考究处: 定位标题(跳过代码围栏) -> 划定段落边界 -> 顶部或底部插入;
//  标题缺失则按需自动创建。
// ============================================================================

export function insertContent(existing: string, spec: InsertionSpec, entry: string): string {
  switch (spec.position) {
    case 'append':
      return appendToEnd(existing, entry);
    case 'prepend':
      return prependToBody(existing, entry);
    case 'heading':
      return insertUnderHeading(existing, spec, entry);
  }
}

// ----------------------------------------------------------------------------
//  文末追加
// ----------------------------------------------------------------------------
function appendToEnd(existing: string, entry: string): string {
  if (existing.trim() === '') return entry + '\n';
  return existing.replace(/\n+$/, '') + '\n' + entry + '\n';
}

// ----------------------------------------------------------------------------
//  正文开头插入 (frontmatter 之后, 正文之前)
// ----------------------------------------------------------------------------
function prependToBody(existing: string, entry: string): string {
  if (existing.trim() === '') return entry + '\n';
  const { frontmatter, body } = splitFrontmatter(existing);
  // 纯 frontmatter(EOF 无尾换行)时补一个换行, 避免条目与闭合 --- 黏在一行
  const fm = frontmatter && !frontmatter.endsWith('\n') ? frontmatter + '\n' : frontmatter;
  return fm + entry + '\n' + body.replace(/^(\r?\n)+/, '');
}

// 容忍 CRLF、闭合 --- 行尾空格、以及纯 frontmatter(无正文/无尾换行)
function splitFrontmatter(text: string): { frontmatter: string; body: string } {
  const m = text.match(/^(---\r?\n[\s\S]*?\r?\n---[ \t]*(?:\r?\n|$))/);
  return m ? { frontmatter: m[1], body: text.slice(m[1].length) } : { frontmatter: '', body: text };
}

// ----------------------------------------------------------------------------
//  标题段内插入
// ----------------------------------------------------------------------------
function insertUnderHeading(existing: string, spec: InsertionSpec, entry: string): string {
  const heading = (spec.heading ?? '').trim();
  // 空标题无从定位, 退化为文末追加 (消除"空标题命中任意空标题"的特殊情况)
  if (heading === '') return appendToEnd(existing, entry);

  const lines = existing.split('\n');
  const mask = fenceMask(lines);
  const found = findHeading(lines, heading, mask);

  // 标题不存在
  if (!found) {
    if (spec.createHeadingIfMissing === false) return appendToEnd(existing, entry);
    const headingLine = normalizeHeading(heading);
    const base = existing.replace(/\n+$/, '');
    const prefix = base === '' ? '' : base + '\n\n';
    return prefix + headingLine + '\n' + entry + '\n';
  }

  // 标题存在: 计算段落边界, 顶部/底部插入
  let end = findSectionEnd(lines, found.index, found.level, mask);
  let at: number;
  if (spec.headingOrder === 'top') {
    at = found.index + 1;
  } else {
    // 底部: 回退掉段尾空行, 紧贴最后一条内容之后
    while (end - 1 > found.index && lines[end - 1].trim() === '') end--;
    at = end;
  }
  lines.splice(at, 0, ...entry.split('\n'));
  return lines.join('\n');
}

/** 逐行标注是否处于 ``` / ~~~ 代码围栏内(含围栏行本身), 避免把代码里的 # 当标题 */
function fenceMask(lines: string[]): boolean[] {
  const mask = new Array(lines.length).fill(false);
  let open = false;
  for (let i = 0; i < lines.length; i++) {
    if (/^\s*(```|~~~)/.test(lines[i])) {
      mask[i] = true;
      open = !open;
    } else {
      mask[i] = open;
    }
  }
  return mask;
}

/** 定位 markdown 标题行, 文本相等即命中, 跳过代码围栏, 返回行号与标题级别 */
function findHeading(
  lines: string[],
  target: string,
  mask: boolean[]
): { index: number; level: number } | null {
  const wanted = target.replace(/^#+\s*/, '').trim();
  for (let i = 0; i < lines.length; i++) {
    if (mask[i]) continue;
    const m = lines[i].match(/^(#{1,6})\s+(.*)$/);
    if (m && m[2].trim() === wanted) return { index: i, level: m[1].length };
  }
  return null;
}

/** 段落终点: 下一个 <= 当前级别的标题行(跳过代码围栏), 否则文件末尾 */
function findSectionEnd(lines: string[], index: number, level: number, mask: boolean[]): number {
  for (let i = index + 1; i < lines.length; i++) {
    if (mask[i]) continue;
    const m = lines[i].match(/^(#{1,6})\s+/);
    if (m && m[1].length <= level) return i;
  }
  return lines.length;
}

/** 无 # 前缀的标题文本默认补为二级标题 */
function normalizeHeading(h: string): string {
  return /^#{1,6}\s/.test(h) ? h : '## ' + h.replace(/^#+\s*/, '');
}
