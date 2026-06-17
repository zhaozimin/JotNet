/**
 * [INPUT]: 依赖 electron 的 globalShortcut, ../shared/types 的 Profile
 * [OUTPUT]: 对外提供 registerShortcuts(profiles, onTrigger) — 注册全局快捷键, 返回失败列表
 * [POS]: main 的全局热键层, 把每个 profile 的 hotkey 绑定到捕获触发
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import { globalShortcut } from 'electron';
import { Profile } from '../shared/types';

// ============================================================================
//  shortcuts - 全局快捷键注册
//
//  每次重注册先全清, 保证配置变更后无残留绑定。
//  注册失败(被系统或他人占用)不抛错, 收集成列表回传给 UI 提示。
// ============================================================================

export function registerShortcuts(
  profiles: Profile[],
  onTrigger: (profileId: string) => void
): string[] {
  globalShortcut.unregisterAll();
  const failed: string[] = [];

  for (const p of profiles) {
    if (!p.hotkey) continue;
    if (!safeRegister(p.hotkey, () => onTrigger(p.id))) {
      failed.push(`${p.name} (${p.hotkey})`);
    }
  }
  return failed;
}

function safeRegister(accelerator: string, cb: () => void): boolean {
  try {
    return globalShortcut.register(accelerator, cb);
  } catch {
    return false;
  }
}
