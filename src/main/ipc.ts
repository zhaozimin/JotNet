/**
 * [INPUT]: 依赖 electron 的 ipcMain / dialog, ../core/vault 的探测函数, ../core/content-processor 的 processContent, ../core/config-store 的 normalizeContent, ../shared/defaults 的 DEFAULT_PROFILE/newProfileId, ../shared/types, ../shared/i18n 的 Locale/tMain
 * [OUTPUT]: 对外提供 registerIpc(ctx) 与 IpcContext 接口 — 注册全部主进程 IPC 处理器(含 i18n:locale / profile:new / preview:line 设置页实时预览 / app:openAd 课程入口外链 / 托盘菜单 app:openHomepage·app:openGithub·traymenu:capture/settings/quit/close/resize)
 * [POS]: main 与 renderer 的唯一通信边界, 把渲染层请求路由到 core 能力
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import { ipcMain, dialog } from 'electron';
import { AppConfig, Profile } from '../shared/types';
import { Locale, tMain } from '../shared/i18n';
import { DEFAULT_PROFILE, newProfileId } from '../shared/defaults';
import { detectVaults, detectDailyNoteSettings } from '../core/vault';
import { processContent } from '../core/content-processor';
import { normalizeContent } from '../core/config-store';

// ============================================================================
//  ipc - 主进程通信处理器
//
//  渲染层(设置窗/捕获弹窗)的所有能力都经此一道边界,
//  上下文以 IpcContext 注入, 处理器只做路由不持业务状态。
// ============================================================================

// 预览样例时刻: 固定值, 使预览确定可复现且与帮助文案的示例对齐(2026-06-15 09:30:05 周一)
const PREVIEW_NOW = new Date(2026, 5, 15, 9, 30, 5);

export interface IpcContext {
  getConfig(): AppConfig;
  locale(): Locale; // 当前生效 locale(由 config.language + 系统语言解析); 供渲染层取文案
  resolveLanguage(lang: string): Locale; // 把任意 language 选项(含 'system')解析为具体 locale
  applyConfig(cfg: AppConfig): void; // 保存配置 + 重注册快捷键
  submitCapture(text: string): { ok: boolean; message: string };
  cancelCapture(): void;
  finishOnboarding(cfg: AppConfig): void; // 标记已引导 + 关闭引导窗 + 提示
  openAd(): void; // 打开课程入口(公开课飞书 wiki, 单一固定外链), 经主进程不污染渲染层
  // 托盘菜单: 外链落点全在主进程, 动作收口于此(捕获/设置/退出/关闭/定高)
  openHomepage(): void;
  openGithub(): void;
  trayCapture(): void;
  traySettings(): void;
  trayQuit(): void;
  closeTrayMenu(): void;
  resizeTrayMenu(height: number): void;
}

export function registerIpc(ctx: IpcContext): void {
  ipcMain.handle('config:get', () => ctx.getConfig());
  ipcMain.handle('config:save', (_e, cfg: AppConfig) => {
    ctx.applyConfig(cfg);
    return true;
  });

  // 当前生效 locale: 渲染层据此从 renderer/i18n.js 选字典(主进程是 locale 的唯一裁决者)
  ipcMain.handle('i18n:locale', () => ctx.locale());
  // 解析某 language 选项为具体 locale(设置页改语言即时预览, 'system' 在此落地)
  ipcMain.handle('i18n:resolve', (_e, lang: string) => ctx.resolveLanguage(lang));

  ipcMain.handle('vaults:detect', () => detectVaults());
  ipcMain.handle('daily:detect', (_e, vaultPath: string) => detectDailyNoteSettings(vaultPath));

  // 新建 profile: 形态来自 shared/defaults 单一真相源, 渲染层不再复制默认值; 名称随当前语言
  ipcMain.handle('profile:new', (_e, existing: Profile[]) => ({
    ...structuredClone(DEFAULT_PROFILE),
    id: newProfileId(Array.isArray(existing) ? existing : []),
    name: tMain(ctx.locale(), 'profile.new'),
  }));

  // 设置页/引导页实时预览: 走与真实捕获同一个 processContent, 故"预览"与"落盘"是同一行代码。
  // 渲染层曾各自用链式 regex 模仿格式化, 那份模仿不认识 [文字] 转义 —— 于是预览说了谎。
  // 样例文本/剪贴板由渲染层按 locale 注入(文案真相在 renderer/i18n.js), 主进程只出算法。
  ipcMain.handle('preview:line', (_e, spec: unknown, sampleText: string, clipboard: string) =>
    processContent(String(sampleText ?? ''), normalizeContent(spec), { now: PREVIEW_NOW, clipboard: String(clipboard ?? '') })
  );

  ipcMain.handle('dialog:pickFolder', async () => {
    const r = await dialog.showOpenDialog({ properties: ['openDirectory', 'createDirectory'] });
    return r.canceled ? '' : r.filePaths[0];
  });

  ipcMain.handle('quick:submit', (_e, text: string) => ctx.submitCapture(text));
  ipcMain.on('quick:cancel', () => ctx.cancelCapture());

  ipcMain.handle('onboarding:finish', (_e, cfg: AppConfig) => {
    ctx.finishOnboarding(cfg);
    return true;
  });

  // 打开课程入口(公开课飞书 wiki, 单一固定外链)
  ipcMain.handle('app:openAd', () => { ctx.openAd(); return true; });

  // 托盘菜单: 外链(主页/GitHub 落点在主进程) + 动作(捕获/设置/退出) + 关闭/定高
  ipcMain.handle('app:openHomepage', () => { ctx.openHomepage(); return true; });
  ipcMain.handle('app:openGithub', () => { ctx.openGithub(); return true; });
  ipcMain.handle('traymenu:capture', () => { ctx.trayCapture(); return true; });
  ipcMain.handle('traymenu:settings', () => { ctx.traySettings(); return true; });
  ipcMain.handle('traymenu:quit', () => { ctx.trayQuit(); return true; });
  ipcMain.on('traymenu:close', () => ctx.closeTrayMenu());
  ipcMain.on('traymenu:resize', (_e, height: number) => ctx.resizeTrayMenu(height));
}
