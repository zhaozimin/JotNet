/**
 * [INPUT]: 依赖 node:fs / node:path, ./insert 的 insertContent, ../shared/types 的 InsertionSpec
 * [OUTPUT]: 对外提供 writeEntry(vaultPath, relFile, insertion, entry) — 落盘并返回绝对路径
 * [POS]: core 管线唯一触碰文件系统的环节, 容器守门 + 建目录 + 读旧文 + 插入 + 原子写
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import * as fs from 'fs';
import * as path from 'path';
import { InsertionSpec } from '../shared/types';
import { insertContent } from './insert';

// ============================================================================
//  writer - 把条目写入 vault 内的目标文件
//
//  容器守门(不可绕过的最后防线): relFile 实为用户在设置界面填写的外部输入,
//  落盘前必须确认解析后的绝对路径仍在 vault 根之内, 否则 '../' 可写出库外、
//  覆盖任意文件 -> 安全失守。path.resolve 规范化后做前缀比对, 而非字符串包含。
//
//  原子写: 临时文件 + rename, 避免 Obsidian 监听时读到半截; 失败清理临时残留。
//  目录与文件缺失时自动创建 —— "当天日记不存在则创建" 在此自然满足。
// ============================================================================

export function writeEntry(
  vaultPath: string,
  relFile: string,
  insertion: InsertionSpec,
  entry: string
): string {
  const absPath = resolveWithinVault(vaultPath, relFile);
  fs.mkdirSync(path.dirname(absPath), { recursive: true });

  const existing = fs.existsSync(absPath) ? fs.readFileSync(absPath, 'utf8') : '';
  const next = insertContent(existing, insertion, entry);

  atomicWrite(absPath, next);
  return absPath;
}

/** 容器守门: 解析后的绝对路径必须落在 vault 根之内 */
function resolveWithinVault(vaultPath: string, relFile: string): string {
  const root = path.resolve(vaultPath);
  const abs = path.resolve(root, relFile);
  if (abs !== root && !abs.startsWith(root + path.sep)) {
    throw new Error(`目标越出笔记库范围: ${relFile}`);
  }
  return abs;
}

/** 临时文件 + rename 原子替换, 失败时清理临时残留 */
function atomicWrite(absPath: string, data: string): void {
  const tmp = `${absPath}.tmp-${process.pid}`;
  try {
    fs.writeFileSync(tmp, data, 'utf8');
    fs.renameSync(tmp, absPath);
  } catch (err) {
    try {
      fs.rmSync(tmp, { force: true });
    } catch {
      /* 清理失败不掩盖原始错误 */
    }
    throw err;
  }
}
