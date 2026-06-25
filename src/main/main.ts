/**
 * [INPUT]: 依赖 electron 应用 API, ../core 的 capture/config-store, ./tray ./icon ./windows ./shortcuts ./ipc, ../shared(types/i18n)
 * [OUTPUT]: 应用入口, 无导出。装配托盘/快捷键/窗口/IPC, 持有运行时配置; 托盘图标热更新(对所有人开放) + 左键托盘直呼输入框·右键弹自绘品牌菜单(Logo+广告+快速捕获/设置/退出) + 外链落点(课程/主页/GitHub) + i18n(currentLocale 解析, 托盘/通知/对话框本地化)
 * [POS]: main 的合成根(composition root), 整个进程从这里启动并把各部件粘合成产品
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import { app, clipboard, Notification, shell, Tray } from 'electron';
import * as path from 'path';
import { AppConfig, Profile } from '../shared/types';
import { Locale, resolveLocale, normalizeLanguage, tMain, PRODUCT_NAME } from '../shared/i18n';
import { loadConfig, saveConfig, normalizeConfig } from '../core/config-store';
import { capture } from '../core/capture';
import { createTray, applyTrayVisual, applyTrayTooltip, TrayHandlers } from './tray';
import { trayVisual } from './icon';
import { registerShortcuts } from './shortcuts';
import { showQuickInput, hideQuickInput, showSettings, showOnboarding, closeOnboarding, toggleTrayMenu, hideTrayMenu, resizeTrayMenu } from './windows';
import { registerIpc } from './ipc';

// ============================================================================
//  main - 合成根
//
//  纯菜单栏常驻应用: 隐藏 dock, 关窗不退出。单实例锁: 落败实例直接退出,
//  绝不继续装配。运行时状态仅一份 config + pendingProfileId,
//  一切变更经 applyConfig 归一(净化 + 保存 + 重注册快捷键 + 同步自启)。
//  免费开源: 无登录/激活/会员分支, 托盘图标自定义对所有人开放, 顶部课程入口外链。
// ============================================================================

let config: AppConfig;
let pendingProfileId: string;
let tray: Tray;
let trayHandlers: TrayHandlers; // 托盘点击处理器(弹出品牌菜单)
const userDataDir = app.getPath('userData');

/** 当前生效 locale: config.language + 系统语言 解析为具体 Locale(唯一裁决处) */
function currentLocale(): Locale {
  return resolveLocale(config.language, app.getLocale());
}

// 课程入口(广告位)落点: 作者公开课飞书 wiki, 单一固定外链, 对所有人恒显
const AD_URL = 'https://my.feishu.cn/wiki/VzguwklrZi272ukWRCccp6kMnre';
// 托盘菜单副卡外链落点: 作者主页 / GitHub, 落点 URL 全在主进程(渲染层零导航)
const HOMEPAGE_URL = 'https://zhaozimin.com';
const GITHUB_URL = 'https://github.com/zhaozimin';

// 单实例: 已有实例则让出, 落败实例直接退出, 不装配任何东西
if (!app.requestSingleInstanceLock()) {
  app.quit();
} else {
  app.on('second-instance', () => showSettings()); // 再次启动 -> 唤起设置窗
  app.whenReady().then(bootstrap);
  app.on('window-all-closed', () => { /* 托盘常驻, 关窗不退出 */ });
}

function bootstrap(): void {
  if (process.platform === 'darwin') app.dock?.hide(); // 纯菜单栏应用

  config = loadConfig(userDataDir);
  localizeFreshProfileName(); // 首启(未引导)时出厂 profile 名跟随系统语言
  pendingProfileId = config.activeProfileId;
  applyLoginItem(config.launchAtLogin);

  trayHandlers = {
    capture: () => triggerCapture(config.activeProfileId), // 左键 -> 直接呼出输入框(同快捷键路径)
    menu: (anchor) => toggleTrayMenu(anchor),              // 右键 -> 弹/收品牌广告菜单
  };
  tray = createTray(trayHandlers, trayVisual(config.trayIcon), currentLocale());

  registerIpc({
    getConfig: () => config,
    locale: currentLocale,
    resolveLanguage: (lang) => resolveLocale(normalizeLanguage(lang), app.getLocale()),
    applyConfig,
    submitCapture,
    cancelCapture: hideQuickInput,
    finishOnboarding,
    openAd: () => shell.openExternal(AD_URL),
    // 托盘菜单: 外链(主页/GitHub) + 动作(捕获/设置/退出) + 关闭/定高, 全收口主进程
    openHomepage: () => shell.openExternal(HOMEPAGE_URL),
    openGithub: () => shell.openExternal(GITHUB_URL),
    // 先彻底收菜单, 再延一帧从"无聚焦窗"干净态弹目标窗 —— 复刻可用的全局快捷键路径:
    // 同帧"藏菜单 + 弹窗"会抢焦点, 致输入框一弹即失焦自隐; 错开一帧即规避此竞态。
    trayCapture: () => { hideTrayMenu(); setTimeout(() => triggerCapture(config.activeProfileId), 150); },
    traySettings: () => { hideTrayMenu(); setTimeout(() => showSettings(), 150); },
    trayQuit: () => app.quit(),
    closeTrayMenu: hideTrayMenu,
    resizeTrayMenu,
  });

  reloadShortcuts();

  // 首次启动 -> 进入引导向导; 已引导但默认配置缺 vault(异常) -> 设置窗
  if (!config.onboarded) showOnboarding();
  else if (!findProfile(config.activeProfileId).vaultPath) showSettings();
}

// 首启出厂 profile 名跟随系统语言: 仅在"未引导 + 唯一默认 profile"的纯净态生效,
// 已引导/用户改过名一律不动(profile 名是用户数据, 不被本地化覆盖)。
function localizeFreshProfileName(): void {
  const ps = config.profiles;
  if (config.onboarded || ps.length !== 1 || ps[0].id !== 'default') return;
  ps[0].name = tMain(currentLocale(), 'profile.default');
}

// ----------------------------------------------------------------------------
//  配置应用: 净化 + 保存 + 重注册快捷键 + 同步开机自启
// ----------------------------------------------------------------------------
function applyConfig(next: AppConfig): void {
  config = normalizeConfig(next);
  saveConfig(userDataDir, config);
  applyLoginItem(config.launchAtLogin);
  reloadShortcuts();
  if (tray) {
    applyTrayVisual(tray, trayVisual(config.trayIcon));
    applyTrayTooltip(tray, currentLocale()); // 语言可能已变, 刷新 tooltip(菜单文字随窗口自身 i18n 重渲染)
  }
}

function reloadShortcuts(): void {
  const failed = registerShortcuts(config.profiles, triggerCapture);
  if (failed.length) {
    const loc = currentLocale();
    notify(tMain(loc, 'notify.shortcutFail.title'), tMain(loc, 'notify.shortcutFail.body', { keys: failed.join(', ') }));
  }
}

// ----------------------------------------------------------------------------
//  引导完成: 落配置(标记已引导) + 关闭引导窗 + 知行合一地提示如何使用
// ----------------------------------------------------------------------------
function finishOnboarding(cfg: AppConfig): void {
  applyConfig({ ...cfg, onboarded: true });
  closeOnboarding();
  const loc = currentLocale();
  const hk = findProfile(config.activeProfileId).hotkey;
  notify(tMain(loc, 'notify.done.title'),
    hk ? tMain(loc, 'notify.done.body', { key: prettyHotkey(hk) }) : tMain(loc, 'notify.done.bodyNoKey'));
}

/** 把 Electron accelerator 转成 mac 符号形式, 便于通知里展示 */
function prettyHotkey(accel: string): string {
  if (process.platform !== 'darwin') return accel;
  return accel
    .replace(/CommandOrControl|CmdOrCtrl|Command|Cmd|Meta/g, '⌘')
    .replace(/Control|Ctrl/g, '⌃')
    .replace(/Option|Alt/g, '⌥')
    .replace(/Shift/g, '⇧')
    .replace(/\+/g, '');
}

function applyLoginItem(enabled: boolean): void {
  app.setLoginItemSettings({ openAtLogin: enabled, openAsHidden: true });
}

// ----------------------------------------------------------------------------
//  捕获流程
// ----------------------------------------------------------------------------
function triggerCapture(profileId: string): void {
  const profile = findProfile(profileId);
  if (!profile.vaultPath) { showSettings(); return; } // 该配置尚未绑定库 -> 引导去设置
  pendingProfileId = profile.id;
  showQuickInput({ name: profile.name });
}

function submitCapture(text: string): { ok: boolean; message: string } {
  const trimmed = text.trim();
  if (!trimmed) { hideQuickInput(); return { ok: false, message: '空内容' }; }

  const profile = findProfile(pendingProfileId);
  const loc = currentLocale();
  try {
    const result = capture(profile, trimmed, {
      now: new Date(),
      clipboard: clipboard.readText(),
    });
    hideQuickInput();
    notify(tMain(loc, 'notify.saved.title'), path.basename(result.relFile), result.absPath);
    return { ok: true, message: result.relFile };
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err);
    notify(tMain(loc, 'notify.writeFail.title'), message);
    return { ok: false, message };
  }
}

function findProfile(id: string): Profile {
  return config.profiles.find((p) => p.id === id) ?? config.profiles[0];
}

// ----------------------------------------------------------------------------
//  通知: 点击可在系统中定位目标文件
// ----------------------------------------------------------------------------
function notify(title: string, body: string, openPath?: string): void {
  if (!Notification.isSupported()) return;
  const n = new Notification({ title: `${PRODUCT_NAME[currentLocale()]} · ${title}`, body });
  if (openPath) n.on('click', () => shell.showItemInFolder(openPath));
  n.show();
}
