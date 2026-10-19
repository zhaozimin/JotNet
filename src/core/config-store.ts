/**
 * [INPUT]: 依赖 node:fs / node:path, ../shared/types, ../shared/defaults 的 DEFAULT_CONFIG/DEFAULT_PROFILE, ../shared/i18n 的 normalizeLanguage
 * [OUTPUT]: 对外提供 loadConfig(dir) / saveConfig(dir, cfg) / normalizeConfig(raw) / normalizeContent(raw) — 配置读写与归一
 * [POS]: core 的配置持久层, 不依赖 electron(目录由 main 注入), 是不信任输入的净化关口
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import * as fs from 'fs';
import * as path from 'path';
import { AppConfig, Profile, TargetSpec, InsertionSpec, ContentSpec, TrayIconSpec } from '../shared/types';
import { DEFAULT_CONFIG, DEFAULT_PROFILE } from '../shared/defaults';
import { normalizeLanguage } from '../shared/i18n';

// ============================================================================
//  config-store - 配置读写与归一
//
//  不信任输入: 磁盘文件可能被手改、渲染层可能传来脏数据。读与写两端都过
//  normalizeConfig —— 缺字段补默认、坏 profile 剔除、空列表回落、孤立的
//  activeProfileId 自动指回首个 profile。让"配置损坏"不再是运行时的特殊分支。
//  迁移: 旧版库挂在顶层 vaultPath(全局单库), 新版下沉进每个 profile;
//  归一时把旧顶层值作为种子, 喂给任何尚无自带库的 profile —— 老配置无缝升级。
//  原子写带 pid 临时名, 多实例并发保存不互踩。
// ============================================================================

const FILE = 'config.json';

export function loadConfig(dir: string): AppConfig {
  const file = path.join(dir, FILE);
  if (!fs.existsSync(file)) return structuredClone(DEFAULT_CONFIG);
  try {
    return normalizeConfig(JSON.parse(fs.readFileSync(file, 'utf8')));
  } catch {
    return structuredClone(DEFAULT_CONFIG);
  }
}

export function saveConfig(dir: string, cfg: AppConfig): void {
  fs.mkdirSync(dir, { recursive: true });
  const clean = normalizeConfig(cfg);
  const tmp = path.join(dir, `${FILE}.tmp-${process.pid}`);
  fs.writeFileSync(tmp, JSON.stringify(clean, null, 2), 'utf8');
  fs.renameSync(tmp, path.join(dir, FILE));
}

// ----------------------------------------------------------------------------
//  归一化: 任何来源的 raw 都被收敛为合法 AppConfig (幂等)
// ----------------------------------------------------------------------------
export function normalizeConfig(raw: any): AppConfig {
  const base = { ...DEFAULT_CONFIG, ...(raw ?? {}) };

  // 旧版顶层 vaultPath(全局单库)作为迁移种子: 喂给尚无自带库的 profile
  const legacyVault = typeof base.vaultPath === 'string' ? base.vaultPath : '';
  let profiles: Profile[] = (Array.isArray(base.profiles) ? base.profiles : [])
    .filter((p: any) => p && typeof p === 'object')
    .map((p: any) => normalizeProfile(p, legacyVault));
  if (profiles.length === 0) profiles = [structuredClone(DEFAULT_PROFILE)];

  const ids = new Set(profiles.map((p) => p.id));
  const activeProfileId = ids.has(base.activeProfileId) ? base.activeProfileId : profiles[0].id;

  return {
    version: 1,
    language: normalizeLanguage(base.language),
    onboarded: !!base.onboarded,
    activeProfileId,
    profiles,
    launchAtLogin: !!base.launchAtLogin,
    trayIcon: normalizeTrayIcon(base.trayIcon),
  };
}

// 三态合一: 非法/缺失一律回落默认星预设, 让"图标损坏"不成为运行时分支(旧 'net' 配置亦回落于此)
function normalizeTrayIcon(t: any): TrayIconSpec {
  const fallback: TrayIconSpec = { kind: 'preset', preset: 'star' };
  if (!isObj(t)) return fallback;
  if (t.kind === 'glyph') {
    const char = String(t.char ?? '').trim();
    return char ? { kind: 'glyph', char } : fallback;
  }
  if (t.kind === 'image') {
    const dataUrl = String(t.dataUrl ?? '');
    return dataUrl.startsWith('data:image/') ? { kind: 'image', dataUrl } : fallback;
  }
  const preset = ['star', 'avatar', 'gem', 'notepad'].includes(t.preset) ? t.preset : 'star';
  return { kind: 'preset', preset };
}

// legacyVault: 旧版全局库, 仅当 profile 自身无 vaultPath 时作种子(迁移)
function normalizeProfile(p: any, legacyVault = ''): Profile {
  const own = typeof p.vaultPath === 'string' ? p.vaultPath : '';
  return {
    id: String(p.id ?? 'profile'),
    name: String(p.name ?? '未命名'),
    hotkey: typeof p.hotkey === 'string' ? p.hotkey : '',
    vaultPath: own || legacyVault,
    target: normalizeTarget(p.target),
    insertion: { ...DEFAULT_PROFILE.insertion, ...(isObj(p.insertion) ? p.insertion : {}) } as InsertionSpec,
    content: normalizeContent(p.content),
  };
}

// 导出: 设置页实时预览把编辑中的裸 spec 送进主进程时, 复用同一道净化关口
export function normalizeContent(c: any): ContentSpec {
  const base = isObj(c) ? c : {};
  // 时间戳位置: 优先用新字段, 否则从旧布尔 timestamp 迁移
  let pos = base.timestampPosition;
  if (pos !== 'none' && pos !== 'prefix' && pos !== 'suffix') {
    pos = base.timestamp === true ? 'prefix' : base.timestamp === false ? 'none' : DEFAULT_PROFILE.content.timestampPosition;
  }
  const lf = ['plain', 'bullet', 'task', 'quote'].includes(base.lineFormat) ? base.lineFormat : 'bullet';
  return {
    prefix: typeof base.prefix === 'string' ? base.prefix : '',
    suffix: typeof base.suffix === 'string' ? base.suffix : '',
    timestampPosition: pos,
    timestampFormat: typeof base.timestampFormat === 'string' ? base.timestampFormat : 'HH:mm',
    lineFormat: lf,
    tags: Array.isArray(base.tags) ? base.tags.map(String) : [],
  };
}

function normalizeTarget(t: any): TargetSpec {
  if (isObj(t) && t.mode === 'fixed') return { mode: 'fixed', file: String(t.file ?? '') };
  if (isObj(t) && t.mode === 'folder') {
    return { mode: 'folder', folder: String(t.folder ?? ''), namePattern: String(t.namePattern ?? 'YYYY-MM-DD HHmmss') };
  }
  return { mode: 'daily', folder: String(t?.folder ?? ''), format: String(t?.format ?? 'YYYY-MM-DD') };
}

function isObj(v: any): boolean {
  return v != null && typeof v === 'object';
}
