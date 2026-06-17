/**
 * [INPUT]: 依赖 ./types 的 AppConfig / Profile 类型
 * [OUTPUT]: 对外提供 DEFAULT_PROFILE / DEFAULT_CONFIG 默认配置, 以及 newProfileId 工厂
 * [POS]: shared 的"出厂设置", 首次启动与新建 profile 时的初始形态
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import { AppConfig, Profile } from './types';

// ============================================================================
//  默认配置 - 开箱即用的合理形态
//  默认: 写入当天日记的"## 收集箱"标题下, 行首加无序列表符与 HH:mm 时间戳
// ============================================================================

export const DEFAULT_PROFILE: Profile = {
  id: 'default',
  name: '快速捕获',
  hotkey: 'CommandOrControl+Shift+I',
  vaultPath: '', // 待引导/设置时绑定; 空 = 尚未选择笔记库
  target: { mode: 'daily', folder: '', format: 'YYYY-MM-DD' },
  insertion: {
    position: 'heading',
    heading: '收集箱',
    headingOrder: 'bottom',
    createHeadingIfMissing: true,
  },
  content: {
    prefix: '',
    suffix: '',
    timestampPosition: 'suffix', // 默认放内容后 —— 内容优先, 一眼看清主体
    timestampFormat: 'HH:mm',
    lineFormat: 'bullet',
    tags: [],
  },
};

export const DEFAULT_CONFIG: AppConfig = {
  version: 1,
  language: 'system', // 默认跟随系统, 用户可在设置中手动改为任一语言
  onboarded: false,
  activeProfileId: 'default',
  profiles: [DEFAULT_PROFILE],
  launchAtLogin: false,
  trayIcon: { kind: 'preset', preset: 'star' },
};

/** 生成一个新的 profile id (基于序号, 避免依赖随机源) */
export function newProfileId(existing: Profile[]): string {
  let n = existing.length + 1;
  const ids = new Set(existing.map((p) => p.id));
  while (ids.has(`profile-${n}`)) n++;
  return `profile-${n}`;
}
