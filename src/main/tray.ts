/**
 * [INPUT]: 依赖 electron 的 Tray / Menu, ./icon 的 TrayVisual, ../shared/i18n 的 Locale/tMain/PRODUCT_NAME
 * [OUTPUT]: 对外提供 createTray(handlers, visual, locale) / applyTrayVisual(tray, visual) / applyTrayMenu(tray, handlers, locale)
 * [POS]: main 的常驻入口, 无 dock/任务栏时用户的唯一可见锚点; 图标与菜单文字随配置(图标/语言)实时变更
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import { Tray, Menu } from 'electron';
import { TrayVisual } from './icon';
import { Locale, tMain, PRODUCT_NAME } from '../shared/i18n';

// ============================================================================
//  tray - 系统托盘
//
//  菜单: 快速捕获 / 设置 / 退出, 文字随语言变。单击图标直接捕获(Windows 习惯友好)。
//  图标与菜单栏文字由 TrayVisual 统一承载, applyTrayVisual 一处热更新;
//  菜单文字由 applyTrayMenu 在语言切换时一处重建。
// ============================================================================

export interface TrayHandlers {
  capture: () => void;
  settings: () => void;
  quit: () => void;
}

export function createTray(handlers: TrayHandlers, visual: TrayVisual, locale: Locale): Tray {
  const tray = new Tray(visual.image);
  applyTrayVisual(tray, visual);
  applyTrayMenu(tray, handlers, locale);
  tray.on('click', handlers.capture);
  return tray;
}

/** 热更新菜单栏视觉: 图标 + 文字(title 为空则清除文字) */
export function applyTrayVisual(tray: Tray, visual: TrayVisual): void {
  tray.setImage(visual.image);
  tray.setTitle(visual.title);
}

/** 重建右键菜单与 tooltip(语言切换时调用), 文字由当前 locale 决定 */
export function applyTrayMenu(tray: Tray, handlers: TrayHandlers, locale: Locale): void {
  tray.setToolTip(PRODUCT_NAME[locale]);
  tray.setContextMenu(Menu.buildFromTemplate([
    { label: tMain(locale, 'tray.capture'), click: handlers.capture },
    { label: tMain(locale, 'tray.settings'), click: handlers.settings },
    { type: 'separator' },
    { label: tMain(locale, 'tray.quit'), click: handlers.quit },
  ]));
}
