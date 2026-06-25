/**
 * [INPUT]: 依赖 electron 的 Tray/Rectangle, ./icon 的 TrayVisual, ../shared/i18n 的 Locale/PRODUCT_NAME
 * [OUTPUT]: 对外提供 createTray(handlers, visual, locale) / applyTrayVisual(tray, visual) / applyTrayTooltip(tray, locale)
 * [POS]: main 的常驻入口, 无 dock/任务栏时用户的唯一可见锚点; 左键图标直呼输入框, 右键弹自绘品牌菜单(非原生 Menu)
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import { Tray, Rectangle } from 'electron';
import { TrayVisual } from './icon';
import { Locale, PRODUCT_NAME } from '../shared/i18n';

// ============================================================================
//  tray - 系统托盘
//
//  左键点击图标 -> 直接呼出快速捕获输入框(Quickly 习惯, 走与全局快捷键同一条
//  干净路径: 无菜单介入, 不存在"藏菜单与弹窗抢焦点"的竞态, 故稳)。
//  右键点击图标 -> 弹出/收起自绘的 Quiet Dark 品牌广告菜单(Logo + 广告 + 设置/退出);
//  原生 Menu 无法上玻璃/圆角/广告, 故弃用 setContextMenu, 改由 handlers.menu
//  携图标屏幕矩形定位一个无边框透明窗。图标/文字仍由 TrayVisual 一处热更新。
// ============================================================================

export interface TrayHandlers {
  /** 左键: 直接呼出快速捕获输入框 */
  capture: () => void;
  /** 右键: 携图标屏幕矩形(供定位)弹出/收起品牌广告菜单 */
  menu: (anchor: Rectangle) => void;
}

export function createTray(handlers: TrayHandlers, visual: TrayVisual, locale: Locale): Tray {
  const tray = new Tray(visual.image);
  applyTrayVisual(tray, visual);
  applyTrayTooltip(tray, locale);
  tray.on('click', () => handlers.capture());
  tray.on('right-click', (_e, bounds) => handlers.menu(bounds));
  return tray;
}

/** 热更新菜单栏视觉: 图标 + 文字(title 为空则清除文字) */
export function applyTrayVisual(tray: Tray, visual: TrayVisual): void {
  tray.setImage(visual.image);
  tray.setTitle(visual.title);
}

/** 语言切换时刷新 tooltip(菜单文字已下沉渲染层, 随窗口自身 i18n 重渲染) */
export function applyTrayTooltip(tray: Tray, locale: Locale): void {
  tray.setToolTip(PRODUCT_NAME[locale]);
}
