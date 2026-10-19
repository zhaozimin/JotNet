/**
 * [INPUT]: 依赖 electron 的 contextBridge / ipcRenderer
 * [OUTPUT]: 在渲染层 window.quickly 上暴露受控 API (配置读写 / 生效 locale / Obsidian 探测 / 捕获提交 / 实时预览 / 课程入口外链 / 托盘菜单动作与外链)
 * [POS]: main 与 renderer 之间的安全桥, contextIsolation 下渲染层访问主进程的唯一通道
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import { contextBridge, ipcRenderer } from 'electron';

// ============================================================================
//  preload - 受控能力桥
//
//  契约隔离: 渲染层永不直接拿到 ipcRenderer/node, 只见到 window.quickly
//  这组白名单方法。最小暴露面 = 最小攻击面。
// ============================================================================

contextBridge.exposeInMainWorld('quickly', {
  // 配置
  getConfig: () => ipcRenderer.invoke('config:get'),
  saveConfig: (cfg: unknown) => ipcRenderer.invoke('config:save', cfg),
  // 当前生效 locale(主进程裁决), 渲染层据此选 i18n 字典
  getLocale: () => ipcRenderer.invoke('i18n:locale'),
  // 把某个 language 选项(含 'system')解析为具体 locale, 供设置页即时切换预览
  resolveLocale: (lang: string) => ipcRenderer.invoke('i18n:resolve', lang),
  // Obsidian 探测
  detectVaults: () => ipcRenderer.invoke('vaults:detect'),
  detectDaily: (vaultPath: string) => ipcRenderer.invoke('daily:detect', vaultPath),
  pickFolder: () => ipcRenderer.invoke('dialog:pickFolder'),
  // 新建 profile (默认形态由主进程提供, 保持单一真相源)
  newProfile: (existing: unknown) => ipcRenderer.invoke('profile:new', existing),
  // 实时预览: 把编辑中的 ContentSpec 交给 core 真正的加工管线, 预览即落盘结果(渲染层不再自造格式化)
  previewLine: (spec: unknown, sampleText: string, clipboard: string) =>
    ipcRenderer.invoke('preview:line', spec, sampleText, clipboard),
  // 捕获弹窗
  submit: (text: string) => ipcRenderer.invoke('quick:submit', text),
  cancel: () => ipcRenderer.send('quick:cancel'),
  onProfile: (cb: (info: { name: string }) => void) =>
    ipcRenderer.on('quick:profile', (_e, info) => cb(info)),
  // 引导向导完成
  finishOnboarding: (cfg: unknown) => ipcRenderer.invoke('onboarding:finish', cfg),
  // 打开课程入口(公开课飞书 wiki, 外链经主进程, 渲染层不直接导航)
  openAd: () => ipcRenderer.invoke('app:openAd'),
  // 托盘菜单: 外链(主页/GitHub)与动作(捕获/设置/退出/关闭), 落点 URL 全在主进程
  openHomepage: () => ipcRenderer.invoke('app:openHomepage'),
  openGithub: () => ipcRenderer.invoke('app:openGithub'),
  trayCapture: () => ipcRenderer.invoke('traymenu:capture'),
  traySettings: () => ipcRenderer.invoke('traymenu:settings'),
  trayQuit: () => ipcRenderer.invoke('traymenu:quit'),
  trayClose: () => ipcRenderer.send('traymenu:close'),
  trayResize: (height: number) => ipcRenderer.send('traymenu:resize', height),
});
