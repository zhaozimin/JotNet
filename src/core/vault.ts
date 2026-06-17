/**
 * [INPUT]: 依赖 node:fs / node:path / node:os
 * [OUTPUT]: 对外提供 detectVaults() / detectDailyNoteSettings(vaultPath) 及 VaultInfo / DailyNoteSettings 类型
 * [POS]: core 与 Obsidian 既有配置的桥接层, 顺应用户已有设置而非另起炉灶
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import * as fs from 'fs';
import * as path from 'path';
import * as os from 'os';

// ============================================================================
//  vault - 探测 Obsidian 既有配置
//
//  设计哲学: 不让用户重复劳动。Obsidian 已把 vault 列表写在 obsidian.json,
//  把日记的文件夹/格式写在 .obsidian/daily-notes.json —— 我们读它、顺应它。
//  好工具让已有习惯自然延续, 而非强加新约定。
// ============================================================================

export interface VaultInfo {
  id: string;
  name: string;
  path: string;
  open: boolean;
}

/** Obsidian 全局配置文件路径 (按平台) */
function obsidianConfigPath(): string {
  const home = os.homedir();
  switch (process.platform) {
    case 'darwin':
      return path.join(home, 'Library/Application Support/obsidian/obsidian.json');
    case 'win32':
      return path.join(process.env.APPDATA ?? home, 'obsidian/obsidian.json');
    default:
      return path.join(home, '.config/obsidian/obsidian.json');
  }
}

/** 列出本机所有 Obsidian vault, 探测失败返回空数组 */
export function detectVaults(): VaultInfo[] {
  try {
    const raw = JSON.parse(fs.readFileSync(obsidianConfigPath(), 'utf8'));
    const vaults = raw.vaults ?? {};
    return Object.entries<any>(vaults)
      .filter(([, v]) => v && typeof v.path === 'string' && v.path)
      .map(([id, v]) => ({
        id,
        path: v.path,
        name: path.basename(v.path),
        open: !!v.open,
      }));
  } catch {
    return [];
  }
}

export interface DailyNoteSettings {
  folder: string;
  format: string;
}

/** 读取某 vault 的日记核心插件设置, 缺失则给出 Obsidian 默认值 */
export function detectDailyNoteSettings(vaultPath: string): DailyNoteSettings {
  const file = path.join(vaultPath, '.obsidian', 'daily-notes.json');
  try {
    const raw = JSON.parse(fs.readFileSync(file, 'utf8'));
    return { folder: raw.folder ?? '', format: raw.format ?? 'YYYY-MM-DD' };
  } catch {
    return { folder: '', format: 'YYYY-MM-DD' };
  }
}
