/**
 * [INPUT]: 依赖 ./date-format 的 formatDate
 * [OUTPUT]: 对外提供 renderTemplate(tpl, ctx) 与 TemplateContext 类型
 * [POS]: core/text 的模板渲染器, 解析 {{token}} 占位符, 被 content-processor 复用
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import { formatDate } from './date-format';

// ============================================================================
//  template - {{token}} 占位符渲染
//
//  统一机制原则: 时间戳、日期、剪贴板等动态内容全部走同一套 token 系统,
//  而非为每种动态值开一个分支。能消失的分支永远比能写对的分支更优雅。
//
//  支持: {{date}} {{time}} {{datetime}} {{weekday}} {{clipboard}} {{date:自定义格式}}
// ============================================================================

export interface TemplateContext {
  /** 捕获发生的时刻 (由调用方注入, 保持 core 纯净可测) */
  now: Date;
  /** 系统剪贴板内容 (由 main 进程注入) */
  clipboard?: string;
}

const RESOLVERS: Record<string, (ctx: TemplateContext) => string> = {
  date: (c) => formatDate(c.now, 'YYYY-MM-DD'),
  time: (c) => formatDate(c.now, 'HH:mm'),
  datetime: (c) => formatDate(c.now, 'YYYY-MM-DD HH:mm'),
  weekday: (c) => formatDate(c.now, 'dddd'),
  clipboard: (c) => c.clipboard ?? '',
};

export function renderTemplate(tpl: string, ctx: TemplateContext): string {
  return tpl.replace(/\{\{([^}]+)\}\}/g, (_, raw) => {
    const expr = String(raw).trim();
    // 自定义日期格式: {{date:YYYY年MM月DD日}}
    const custom = expr.match(/^date:(.+)$/);
    if (custom) return formatDate(ctx.now, custom[1].trim());
    const resolver = RESOLVERS[expr];
    return resolver ? resolver(ctx) : ''; // 未知 token -> 空串
  });
}
