/**
 * [INPUT]: 依赖 electron 的 BrowserWindow, node:path
 * [OUTPUT]: 对外提供 showQuickInput(info) / hideQuickInput() / getQuickWindow() / showSettings() / showOnboarding() / closeOnboarding()
 * [POS]: main 的窗口管理, 持有捕获弹窗/设置窗/引导窗三个单例, 负责创建/显隐/销毁
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import { BrowserWindow, nativeTheme } from 'electron';
import * as path from 'path';

// ============================================================================
//  windows - 窗口生命周期
//
//  捕获弹窗: 无边框、置顶、跳过任务栏, 失焦即隐藏(轻量呼出/消失);
//            复用单例, 每次呼出推送当前 profile 名给渲染层。
//  设置窗  : 常规窗口, 单例复用。
// ============================================================================

const PRELOAD = path.join(__dirname, '../preload/preload.js');
const RENDERER = path.join(__dirname, '../renderer');

let quickWin: BrowserWindow | null = null;
let settingsWin: BrowserWindow | null = null;
let onboardingWin: BrowserWindow | null = null;
// 当前要推送给弹窗的 profile 信息。用模块级状态而非闭包捕获, 避免 did-finish-load
// 回调锁死首次 info 造成的竞态 —— 首帧就绪时读到的永远是最新值。
let lastInfo: { name: string } = { name: '快速捕获' };

/** 呼出捕获弹窗, info 含展示用的 profile 名 */
export function showQuickInput(info: { name: string }): void {
  lastInfo = info;
  if (!quickWin) {
    quickWin = new BrowserWindow({
      width: 580,
      height: 240,
      frame: false,
      resizable: false,
      show: false,
      alwaysOnTop: true,
      skipTaskbar: true,
      fullscreenable: false,
      webPreferences: {
        preload: PRELOAD,
        contextIsolation: true,
        nodeIntegration: false,
      },
    });
    quickWin.loadFile(path.join(RENDERER, 'quick-input.html'));
    quickWin.on('blur', () => quickWin?.hide());
    quickWin.on('closed', () => { quickWin = null; });
    // 首帧加载完成前推送会丢失, 故首帧就绪后读最新 lastInfo 补推
    quickWin.webContents.once('did-finish-load', () => quickWin?.webContents.send('quick:profile', lastInfo));
  } else {
    quickWin.webContents.send('quick:profile', lastInfo);
  }
  quickWin.center();
  quickWin.show();
  quickWin.focus();
}

export function hideQuickInput(): void {
  quickWin?.hide();
}

export function getQuickWindow(): BrowserWindow | null {
  return quickWin;
}

/** 打开/聚焦设置窗 */
export function showSettings(): void {
  if (settingsWin) {
    settingsWin.show();
    settingsWin.focus();
    return;
  }
  settingsWin = new BrowserWindow({
    width: 700,
    height: 720, // 默认高; 配置页较长由 .content 纵向滚动, 用户可拉高减少滚动
    resizable: true, // 仅高度可缩放: 宽锁 700 保持单列一致, 高度随内容/偏好伸缩
    minWidth: 700, maxWidth: 700, minHeight: 460,
    titleBarStyle: 'hiddenInset', // 统一标题栏: 内容延伸至顶部, 无分隔线
    trafficLightPosition: { x: 16, y: 16 }, // 垂直居中于 46px 紧凑标题栏
    backgroundColor: nativeTheme.shouldUseDarkColors ? '#000000' : '#f2f2f7',
    webPreferences: {
      preload: PRELOAD,
      contextIsolation: true,
      nodeIntegration: false,
    },
  });
  settingsWin.loadFile(path.join(RENDERER, 'settings.html'));
  settingsWin.on('closed', () => { settingsWin = null; });
}

/** 打开首次引导向导 */
export function showOnboarding(): void {
  if (onboardingWin) {
    onboardingWin.show();
    onboardingWin.focus();
    return;
  }
  onboardingWin = new BrowserWindow({
    width: 620,
    height: 680,
    resizable: false,
    fullscreenable: false,
    titleBarStyle: 'hiddenInset', // 统一标题栏
    trafficLightPosition: { x: 16, y: 18 },
    backgroundColor: nativeTheme.shouldUseDarkColors ? '#000000' : '#f2f2f7',
    webPreferences: {
      preload: PRELOAD,
      contextIsolation: true,
      nodeIntegration: false,
    },
  });
  onboardingWin.loadFile(path.join(RENDERER, 'onboarding.html'));
  onboardingWin.on('closed', () => { onboardingWin = null; });
}

export function closeOnboarding(): void {
  onboardingWin?.close();
}
