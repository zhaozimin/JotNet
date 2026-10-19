/**
 * [INPUT]: 依赖 electron 的 BrowserWindow/screen/Rectangle, node:path
 * [OUTPUT]: 对外提供 showQuickInput(info) / hideQuickInput() / getQuickWindow() / showSettings() / showOnboarding() / closeOnboarding() / toggleTrayMenu(anchor) / hideTrayMenu() / resizeTrayMenu(h)
 * [POS]: main 的窗口生命周期层，创建、显隐并销毁捕获、设置、引导、托盘菜单四类单例。
 * 设置窗与引导窗的红绿灯对齐渲染层 46px 标题栏。
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import { BrowserWindow, nativeTheme, screen, Rectangle } from 'electron';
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
let trayMenuWin: BrowserWindow | null = null;
const TRAY_MENU_WIDTH = 300;
let lastTrayAnchor: Rectangle | null = null;
let trayMenuHiddenAt = 0; // 用于"再点托盘即收起": 刚隐藏的极短窗口内不再重开
// 当前要推送给弹窗的 profile 信息。用模块级状态而非闭包捕获, 避免 did-finish-load
// 回调锁死首次 info 造成的竞态 —— 首帧就绪时读到的永远是最新值。
let lastInfo: { name: string } = { name: '快速捕获' };
// 输入窗呼出时间戳: 呼出后极短窗口内的失焦视为"焦点交接的安置性抖动", 不收窗。
// 从托盘菜单弹出时, 菜单收起→app 失活→输入窗夺焦 的交接过程会瞬时失焦, 不可据此自隐。
let quickShownAt = 0;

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
    quickWin.on('blur', () => {
      if (Date.now() - quickShownAt < 450) return; // 呼出瞬间的焦点交接抖动, 不据此自隐
      quickWin?.hide();
    });
    quickWin.on('closed', () => { quickWin = null; });
    // 首帧加载完成前推送会丢失, 故首帧就绪后读最新 lastInfo 补推
    quickWin.webContents.once('did-finish-load', () => quickWin?.webContents.send('quick:profile', lastInfo));
  } else {
    quickWin.webContents.send('quick:profile', lastInfo);
  }
  quickWin.center();
  quickShownAt = Date.now();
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
    trafficLightPosition: { x: 16, y: 16 }, // 与设置窗一致，居中于共享的 46px 标题栏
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

// ============================================================================
//  托盘菜单窗 - 无边框透明玻璃面板, 锚定托盘图标下方, 失焦即隐
//  品牌曝光入口(Logo + 课程/主页/GitHub 广告 + 快速捕获/设置/退出)。
// ============================================================================

/** 点托盘图标: 弹出/收起品牌菜单。anchor=托盘图标屏幕矩形(用于定位) */
export function toggleTrayMenu(anchor: Rectangle): void {
  // 已展开 -> 收起。两种事件顺序都收口为关闭:
  //   click 先于 blur: 此处 isVisible 命中, 直接隐藏;
  //   blur 先于 click: 窗口已隐, 由下方时间戳兜底不重开。
  if (trayMenuWin && trayMenuWin.isVisible()) { hideTrayMenu(); return; }
  if (Date.now() - trayMenuHiddenAt < 280) return;
  lastTrayAnchor = anchor;

  if (!trayMenuWin) {
    trayMenuWin = new BrowserWindow({
      width: TRAY_MENU_WIDTH,
      height: 360, // 初值; 首帧就绪后渲染层回传真实高度精确定高
      frame: false,
      transparent: true,
      resizable: false,
      show: false,
      alwaysOnTop: true,
      skipTaskbar: true,
      fullscreenable: false,
      hasShadow: true,
      backgroundColor: '#00000000',
      webPreferences: {
        preload: PRELOAD,
        contextIsolation: true,
        nodeIntegration: false,
      },
    });
    trayMenuWin.loadFile(path.join(RENDERER, 'tray-menu.html'));
    trayMenuWin.on('blur', () => { trayMenuHiddenAt = Date.now(); trayMenuWin?.hide(); });
    trayMenuWin.on('closed', () => { trayMenuWin = null; });
  }

  positionTrayMenu();
  trayMenuWin.show();
  trayMenuWin.focus();
}

export function hideTrayMenu(): void {
  if (trayMenuWin?.isVisible()) { trayMenuHiddenAt = Date.now(); trayMenuWin.hide(); }
}

/** 渲染层量出内容真高后回传, 精确定高并重新锚定(杜绝跨语言文案被裁切) */
export function resizeTrayMenu(height: number): void {
  if (!trayMenuWin) return;
  const h = Math.max(120, Math.min(900, Math.round(height)));
  trayMenuWin.setContentSize(TRAY_MENU_WIDTH, h);
  positionTrayMenu();
}

/** 把菜单锚定在托盘图标正下方居中, 并夹紧在所在屏工作区内(留 8px 边距) */
function positionTrayMenu(): void {
  if (!trayMenuWin || !lastTrayAnchor) return;
  const a = lastTrayAnchor;
  const { width, height } = trayMenuWin.getBounds();
  const display = screen.getDisplayNearestPoint({ x: Math.round(a.x + a.width / 2), y: Math.round(a.y) });
  const area = display.workArea;
  let x = Math.round(a.x + a.width / 2 - width / 2);
  let y = Math.round(a.y + a.height + 4); // 图标下方(mac 托盘在顶部)
  x = Math.max(area.x + 8, Math.min(x, area.x + area.width - width - 8));
  y = Math.max(area.y + 8, Math.min(y, area.y + area.height - height - 8));
  trayMenuWin.setPosition(x, y, false);
}
