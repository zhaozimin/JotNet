/**
 * [INPUT]: 依赖 ./text/template 的 renderTemplate/TemplateContext, ./text/date-format 的 formatDate, ../shared/types 的 ContentSpec
 * [OUTPUT]: 对外提供 processContent(text, spec, ctx) — 将原始文本加工成最终条目
 * [POS]: core 管线第一站(内容相), 在写入前完成前后缀/时间戳/行格式/标签的拼装
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import { ContentSpec } from '../shared/types';
import { renderTemplate, TemplateContext } from './text/template';
import { formatDate } from './text/date-format';

// ============================================================================
//  content-processor - 内容加工
//
//  好品味要点: 行格式(列表符/任务符/引用符)用 "marker + line" 统一处理,
//  plain 即 marker='' , 于是 "无格式" 不再是特殊分支, 而是空标记的自然退化。
//  组装顺序: [时间戳] [前缀] 正文 [后缀] [标签], 空格连接; 再逐行套行首标记。
// ============================================================================

const LINE_MARKER: Record<ContentSpec['lineFormat'], string> = {
  plain: '',
  bullet: '- ',
  task: '- [ ] ',
  quote: '> ',
};

export function processContent(text: string, spec: ContentSpec, ctx: TemplateContext): string {
  const ts = spec.timestampPosition !== 'none' ? formatDate(ctx.now, spec.timestampFormat) : '';

  // 组装顺序: [时间戳前] [前缀] 正文 [后缀] [时间戳后] [标签]
  const segments: string[] = [];
  if (spec.timestampPosition === 'prefix' && ts) segments.push(ts);
  if (spec.prefix) segments.push(renderTemplate(spec.prefix, ctx));
  segments.push(text);
  if (spec.suffix) segments.push(renderTemplate(spec.suffix, ctx));
  if (spec.timestampPosition === 'suffix' && ts) segments.push(ts);
  if (spec.tags.length) {
    segments.push(spec.tags.map((t) => '#' + t.replace(/^#+/, '')).join(' '));
  }

  const inline = segments.join(' ');
  const marker = LINE_MARKER[spec.lineFormat]; // plain -> '' , 无分支退化
  return inline
    .split('\n')
    .map((line) => marker + line)
    .join('\n');
}
