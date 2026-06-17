/**
 * [INPUT]: 依赖 ./content-processor, ./target-resolver, ./writer, ./text/template, ../shared/types
 * [OUTPUT]: 对外提供 capture(profile, text, ctx) 与 CaptureResult — 完整捕获管线(库由 profile 自带)
 * [POS]: core 的编排者(composition root of core), 三步串起 内容相->位置相->落盘
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import { Profile } from '../shared/types';
import { TemplateContext } from './text/template';
import { processContent } from './content-processor';
import { resolveTargetFile } from './target-resolver';
import { writeEntry } from './writer';

// ============================================================================
//  capture - 一次捕获的完整管线
//
//  现象(原始文本) -> 内容加工 -> 解析目标文件 -> 插入落盘 -> 输出结果。
//  三行道尽本质: 加工什么、写到哪、怎么插。无冗余分支, 无隐藏状态。
//  库不再外部传入: Profile 自带 vaultPath, 是完全自描述的捕获配方, 于是
//  "库归属于哪个配置"不再是调用方要操心的歧义 —— 那个参数从此消失。
// ============================================================================

export interface CaptureResult {
  /** 实际写入的绝对路径 */
  absPath: string;
  /** vault 相对路径 (用于提示) */
  relFile: string;
  /** 最终落盘的条目文本 */
  entry: string;
}

export function capture(
  profile: Profile,
  text: string,
  ctx: TemplateContext
): CaptureResult {
  const entry = processContent(text, profile.content, ctx);
  const relFile = resolveTargetFile(profile.target, ctx.now);
  const absPath = writeEntry(profile.vaultPath, relFile, profile.insertion, entry);
  return { absPath, relFile, entry };
}
