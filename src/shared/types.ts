/**
 * [INPUT]: 依赖 ./i18n 的 Language 类型
 * [OUTPUT]: 对外提供 AppConfig / Profile(自带 vaultPath) / TargetSpec / InsertionSpec / ContentSpec / TrayIconSpec 全部配置契约类型
 * [POS]: shared 的单一真相源(single source of truth), 被 core / main / preload / renderer 全员消费
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import { Language } from './i18n';

// ============================================================================
//  配置契约 - 整个应用的数据骨架
//
//  设计哲学: 一次"捕获"由 库 + 两个正交问题 决定 ——
//    WHERE-库: 写进哪个笔记库 (Profile.vaultPath, 每个配置自带, 互不干扰)
//    WHERE-文件: 库内写进哪个文件 (TargetSpec)
//    HOW  : 插到文件的哪个位置 (InsertionSpec)
//  外加内容加工 (ContentSpec)。四者组合成一个完全自描述的 Profile, 一个 Profile 一个快捷键。
// ============================================================================

/** 目标文件解析规则: 回答"写进哪个文件" */
export type TargetSpec =
  // 固定文件: vault 相对路径, 如 "收集箱/灵感.md"
  | { mode: 'fixed'; file: string }
  // 当天日记: 文件夹 + moment 日期格式, 不存在则自动创建 (粒度=天, 全天复用同一文件)
  | { mode: 'daily'; folder: string; format: string }
  // 文件夹新笔记: 每次捕获按命名模板新建一篇 (粒度=秒, 每次都是新文件)
  | { mode: 'folder'; folder: string; namePattern: string };

/** 插入位置规则: 回答"插到文件的哪个位置" */
export interface InsertionSpec {
  position: 'append' | 'prepend' | 'heading';
  /** position==='heading' 时生效, 目标标题文本, 如 "## 收集箱" 或 "收集箱" */
  heading?: string;
  /** 标题段内插在顶部(紧随标题)还是底部(下个同级标题前) */
  headingOrder?: 'top' | 'bottom';
  /** 标题不存在时是否自动创建 (默认 true) */
  createHeadingIfMissing?: boolean;
}

/** 内容加工规则: 前后缀 / 时间戳 / 行格式 / 标签 */
export interface ContentSpec {
  /** 前缀模板, 支持 {{date}} {{time}} {{datetime}} {{date:FMT}} {{clipboard}} {{weekday}} */
  prefix: string;
  /** 后缀模板, 同上 token 体系 */
  suffix: string;
  /** 时间戳位置: 不加 / 放内容前 / 放内容后(内容优先, 一眼看清主体) */
  timestampPosition: 'none' | 'prefix' | 'suffix';
  /** 时间戳格式 (moment 子集), 如 "HH:mm" */
  timestampFormat: string;
  /** 逐行行首格式: 纯文本 / 无序列表 / 任务 / 引用 */
  lineFormat: 'plain' | 'bullet' | 'task' | 'quote';
  /** 追加的标签 (不含 #), 如 ["灵感","inbox"] */
  tags: string[];
}

/** 状态栏图标: 内置预设 / 任意字符 / 自有图片三态合一(对所有人免费开放) */
export type TrayPreset = 'star' | 'avatar' | 'gem' | 'notepad';
export type TrayIconSpec =
  // 代码绘制的内置预设(模板图, 自动适配深浅色菜单栏)
  | { kind: 'preset'; preset: TrayPreset }
  // 任意 emoji/文字, 经 Tray.setTitle 直接显示在菜单栏
  | { kind: 'glyph'; char: string }
  // 用户上传的图片, 以 data URL 持久化(渲染层已降采样到 44²)
  | { kind: 'image'; dataUrl: string };

/** 一个捕获配置 = 绑定库(vaultPath) + WHERE + HOW + 内容加工 + 一个全局快捷键 */
export interface Profile {
  id: string;
  name: string;
  /** Electron accelerator, 如 "CommandOrControl+Shift+I" */
  hotkey: string;
  /** 绑定的笔记库根目录绝对路径; 每个配置自带一个, 故不同配置可写入不同库 */
  vaultPath: string;
  target: TargetSpec;
  insertion: InsertionSpec;
  content: ContentSpec;
}

/** 应用全局配置, 持久化于 userData/config.json */
export interface AppConfig {
  /** schema 版本, 供未来迁移 */
  version: number;
  /** 界面语言: 'system' 跟随系统(默认), 或 5 种具体 locale 之一; 由 i18n.resolveLocale 解析 */
  language: Language;
  /** 是否已完成首次引导, false 时启动直接进入引导向导 */
  onboarded: boolean;
  /** 托盘"快速捕获"与单击默认触发的 profile */
  activeProfileId: string;
  profiles: Profile[];
  /** 开机自启 */
  launchAtLogin: boolean;
  /** 状态栏图标选择(预设 / 字符 / 图片, 对所有人开放) */
  trayIcon: TrayIconSpec;
}
