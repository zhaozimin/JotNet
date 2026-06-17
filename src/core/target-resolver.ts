/**
 * [INPUT]: 依赖 ./text/date-format 的 formatDate, ../shared/types 的 TargetSpec
 * [OUTPUT]: 对外提供 resolveTargetFile(target, now) — 计算 vault 相对的目标文件路径
 * [POS]: core 管线"位置相"之 WHERE 维度, 把三种定位模式收敛为单一路径计算
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import { formatDate } from './text/date-format';
import { TargetSpec } from '../shared/types';

// ============================================================================
//  target-resolver - "写进哪个文件"
//
//  哲学层洞察: daily 与 folder 本质同构 —— 都是 "文件夹 + 日期格式化文件名"。
//    日记 = 按天粒度(YYYY-MM-DD), 全天复用同一文件;
//    新笔记 = 按秒粒度(含 HHmmss), 每次都是新文件。
//  二者差异仅在格式粒度, 于是两个分支在此坍缩为一行。
//
//  净化: 统一反斜杠为 /, 去空段与 '.' 段, 逐段剔除文件系统非法字符。
//  '..' 段刻意保留 —— 由 writer 的容器守门统一拦截, 单一防线不绕过。
// ============================================================================

// Windows/跨平台非法文件名字符 (路径分隔符 / 在分段后单独处理)
const ILLEGAL = /[<>:"|?*\x00-\x1f]/g;

export function resolveTargetFile(target: TargetSpec, now: Date): string {
  if (target.mode === 'fixed') {
    return ensureMd(splitRel(target.file).map(sanitizeSeg).join('/'));
  }
  // daily 与 folder 共享同一条路径: 文件夹 + 日期格式化 + .md
  const fmt = target.mode === 'daily' ? target.format : target.namePattern;
  const folderSegs = splitRel(target.folder).map(sanitizeSeg);
  const fileName = sanitizeSeg(formatDate(now, fmt)) + '.md';
  return [...folderSegs, fileName].join('/');
}

/** 拆为路径段: 反斜杠归一为 /, 去掉空段与 '.' 段 (保留 '..' 交由 writer 拦截) */
function splitRel(p: string): string[] {
  return (p ?? '')
    .replace(/\\/g, '/')
    .split('/')
    .filter((s) => s !== '' && s !== '.');
}

/** 剔除单段内的文件系统非法字符 (不含 '..' 这类穿越段) */
function sanitizeSeg(seg: string): string {
  return seg === '..' ? seg : seg.replace(ILLEGAL, '_');
}

/** 确保以 .md 结尾 */
function ensureMd(p: string): string {
  return p.endsWith('.md') ? p : p + '.md';
}
