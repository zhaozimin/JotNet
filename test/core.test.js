// ============================================================================
//  core.test.js - core 纯逻辑单元测试 (node --test, 无需 Electron)
//
//  验证四块基石: 日期格式化 / 内容加工 / 插入策略 / 目标解析。
//  好品味的代码必须可测 —— core 不依赖 electron, 故能在纯 node 下自证。
// ============================================================================
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const path = require('path');

const { formatDate } = require('../dist/core/text/date-format');
const { renderTemplate } = require('../dist/core/text/template');
const { processContent } = require('../dist/core/content-processor');
const { insertContent } = require('../dist/core/insert');
const { resolveTargetFile } = require('../dist/core/target-resolver');
const { normalizeConfig } = require('../dist/core/config-store');

// 2026-06-15 09:30:05 (本地时间)
const D = new Date(2026, 5, 15, 9, 30, 5);

// ---------------------------------------------------------------------------
test('formatDate: 常用 token 与字面量转义', () => {
  assert.equal(formatDate(D, 'YYYY-MM-DD'), '2026-06-15');
  assert.equal(formatDate(D, 'YYYY/M/D'), '2026/6/15');
  assert.equal(formatDate(D, 'HH:mm:ss'), '09:30:05');
  assert.equal(formatDate(D, 'YY'), '26');
  assert.equal(formatDate(D, '[创建于]YYYY[年]'), '创建于2026年');
  assert.equal(formatDate(D, 'a'), 'am');
});

// ---------------------------------------------------------------------------
// Obsidian 链接高于 moment 转义: [[..]] 内的 token 必须继续解析, 否则写进库里
// 就是一条指向名为 "YYYY-MM-DD" 的死链 —— 这正是 v8.7.0 修掉的那个 bug。
test('formatDate: [[..]] 存为 Obsidian 链接, 不吃 token', () => {
  assert.equal(formatDate(D, '[[YYYY-MM-DD]]'), '[[2026-06-15]]');
  assert.equal(formatDate(D, '[[YYYY-MM-DD]] HH:mm'), '[[2026-06-15]] 09:30');
  assert.equal(formatDate(D, '[[日记/YYYY-MM-DD|DD日]]'), '[[日记/2026-06-15|15日]]');
  // 单方括号仍是 moment 字面量转义, 两种语义共存不打架
  assert.equal(formatDate(D, '[[YYYY]] [年]MM'), '[[2026]] 年06');
});

// ---------------------------------------------------------------------------
test('renderTemplate: token 替换', () => {
  const ctx = { now: D, clipboard: '剪贴内容' };
  assert.equal(renderTemplate('{{date}}', ctx), '2026-06-15');
  assert.equal(renderTemplate('{{time}} 灵感', ctx), '09:30 灵感');
  assert.equal(renderTemplate('{{clipboard}}', ctx), '剪贴内容');
  assert.equal(renderTemplate('{{date:YYYY年MM月}}', ctx), '2026年06月');
  assert.equal(renderTemplate('{{unknown}}x', ctx), 'x'); // 未知 token -> 空
});

// ---------------------------------------------------------------------------
test('processContent: 时间戳放前 + 行格式 + 标签', () => {
  const ctx = { now: D, clipboard: '' };
  const spec = {
    prefix: '', suffix: '', timestampPosition: 'prefix', timestampFormat: 'HH:mm',
    lineFormat: 'bullet', tags: ['灵感', '#inbox'],
  };
  assert.equal(processContent('买牛奶', spec, ctx), '- 09:30 买牛奶 #灵感 #inbox');
});

test('processContent: 时间戳放后, 内容优先一眼可见', () => {
  const ctx = { now: D, clipboard: '' };
  const spec = {
    prefix: '', suffix: '', timestampPosition: 'suffix', timestampFormat: 'HH:mm',
    lineFormat: 'bullet', tags: [],
  };
  assert.equal(processContent('买牛奶', spec, ctx), '- 买牛奶 09:30');
});

test('processContent: 任务格式多行, 行首标记落在每行最前', () => {
  const ctx = { now: D, clipboard: '' };
  const spec = { prefix: '', suffix: '', timestampPosition: 'none', timestampFormat: 'HH:mm', lineFormat: 'task', tags: [] };
  assert.equal(processContent('第一行\n第二行', spec, ctx), '- [ ] 第一行\n- [ ] 第二行');
});

test('processContent: plain 无标记退化', () => {
  const ctx = { now: D, clipboard: '' };
  const spec = { prefix: '前缀', suffix: '后缀', timestampPosition: 'none', timestampFormat: '', lineFormat: 'plain', tags: [] };
  assert.equal(processContent('正文', spec, ctx), '前缀 正文 后缀');
});

// ---------------------------------------------------------------------------
test('insertContent: 文末追加', () => {
  const out = insertContent('已有内容\n', { position: 'append' }, '- 新条目');
  assert.equal(out, '已有内容\n- 新条目\n');
});

test('insertContent: 空文件追加', () => {
  assert.equal(insertContent('', { position: 'append' }, '- 新条目'), '- 新条目\n');
});

test('insertContent: 正文开头插入, 跳过 frontmatter', () => {
  const file = '---\ntags: a\n---\n正文第一行\n';
  const out = insertContent(file, { position: 'prepend' }, '- 置顶');
  assert.equal(out, '---\ntags: a\n---\n- 置顶\n正文第一行\n');
});

test('insertContent: 标题段末追加', () => {
  const file = '## 收集箱\n- 旧条目\n\n## 其他\n内容\n';
  const out = insertContent(file, { position: 'heading', heading: '收集箱', headingOrder: 'bottom' }, '- 新条目');
  assert.equal(out, '## 收集箱\n- 旧条目\n- 新条目\n\n## 其他\n内容\n');
});

test('insertContent: 标题段首插入', () => {
  const file = '## 收集箱\n- 旧条目\n';
  const out = insertContent(file, { position: 'heading', heading: '收集箱', headingOrder: 'top' }, '- 新条目');
  assert.equal(out, '## 收集箱\n- 新条目\n- 旧条目\n');
});

test('insertContent: 标题不存在则自动创建', () => {
  const file = '已有正文\n';
  const out = insertContent(file, { position: 'heading', heading: '收集箱', createHeadingIfMissing: true }, '- 新条目');
  assert.equal(out, '已有正文\n\n## 收集箱\n- 新条目\n');
});

test('insertContent: 标题不存在且禁止创建 -> 退回文末追加', () => {
  const file = '已有正文\n';
  const out = insertContent(file, { position: 'heading', heading: '收集箱', createHeadingIfMissing: false }, '- 新条目');
  assert.equal(out, '已有正文\n- 新条目\n');
});

// ---------------------------------------------------------------------------
test('resolveTargetFile: 三种模式收敛为路径', () => {
  assert.equal(resolveTargetFile({ mode: 'fixed', file: '收集箱/灵感.md' }, D), '收集箱/灵感.md');
  assert.equal(resolveTargetFile({ mode: 'fixed', file: '灵感' }, D), '灵感.md'); // 自动补 .md
  assert.equal(resolveTargetFile({ mode: 'daily', folder: '日记', format: 'YYYY-MM-DD' }, D), path.posix.join('日记', '2026-06-15.md'));
  assert.equal(resolveTargetFile({ mode: 'folder', folder: 'Inbox', namePattern: 'YYYY-MM-DD HHmmss' }, D), path.posix.join('Inbox', '2026-06-15 093005.md'));
});

// ===== 审查加固回归测试 =====

test('insertContent: 纯 frontmatter 无尾换行也识别, 条目独立成行', () => {
  const out = insertContent('---\ntitle: x\n---', { position: 'prepend' }, '- 置顶');
  assert.equal(out, '---\ntitle: x\n---\n- 置顶\n');
});

test('insertContent: CRLF frontmatter 不被破坏', () => {
  const out = insertContent('---\r\ntitle: x\r\n---\r\n正文\r\n', { position: 'prepend' }, '- 置顶');
  assert.match(out, /^---\r\ntitle: x\r\n---\r\n- 置顶\n/);
});

test('insertContent: 代码围栏内的 ## 不截断段落(段落正确延伸到代码块之后)', () => {
  const file = '## 收集箱\n- 真条目\n\n```sh\n## 这是注释不是标题\n```\n';
  const out = insertContent(file, { position: 'heading', heading: '收集箱', headingOrder: 'bottom' }, '- 新条目');
  // 关键: 代码块内的 ## 未被当成段落边界。若无围栏感知, 段落会在假标题处被截断,
  // 新条目会落到代码块之前; 有围栏感知则段落延伸到代码块之后, 新条目在其后。
  assert.ok(out.indexOf('- 新条目') > out.indexOf('## 这是注释不是标题'), '段落应延伸过代码块');
  assert.match(out, /```sh\n## 这是注释不是标题\n```/, '代码块须保持完整');
  assert.equal((out.match(/- 新条目/g) || []).length, 1);
});

test('insertContent: 空标题退化为文末追加', () => {
  const out = insertContent('正文\n', { position: 'heading', heading: '' }, '- 条目');
  assert.equal(out, '正文\n- 条目\n');
});

test('resolveTargetFile: 文件名非法字符被净化(Windows 安全)', () => {
  // 日记格式含冒号 -> 净化为下划线, 否则 Windows 上崩溃
  assert.equal(resolveTargetFile({ mode: 'daily', folder: '', format: 'YYYY-MM-DD HH:mm' }, D), '2026-06-15 09_30.md');
});

test('resolveTargetFile: 反斜杠归一为正斜杠', () => {
  assert.equal(resolveTargetFile({ mode: 'fixed', file: '收集箱\\灵感.md' }, D), '收集箱/灵感.md');
});

// ===== 配置归一化 =====

test('normalizeConfig: 孤立 activeProfileId 自愈指向首个 profile', () => {
  const out = normalizeConfig({ activeProfileId: '不存在', profiles: [{ id: 'a', name: 'A' }] });
  assert.equal(out.activeProfileId, 'a');
});

test('normalizeConfig: 空 profiles 回落默认, 坏 profile 补全字段', () => {
  const empty = normalizeConfig({ profiles: [] });
  assert.equal(empty.profiles.length, 1);
  const bad = normalizeConfig({ profiles: [{ id: 'x' }] });
  assert.equal(bad.profiles[0].content.lineFormat, 'bullet'); // 来自默认
  assert.ok(bad.profiles[0].target.mode);
});

test('normalizeConfig: 旧 timestamp 布尔迁移为 timestampPosition', () => {
  const on = normalizeConfig({ profiles: [{ id: 'a', content: { timestamp: true } }] });
  assert.equal(on.profiles[0].content.timestampPosition, 'prefix');
  const off = normalizeConfig({ profiles: [{ id: 'a', content: { timestamp: false } }] });
  assert.equal(off.profiles[0].content.timestampPosition, 'none');
  const neu = normalizeConfig({ profiles: [{ id: 'a', content: { timestampPosition: 'suffix' } }] });
  assert.equal(neu.profiles[0].content.timestampPosition, 'suffix');
});

test('normalizeConfig: 旧版全局 vaultPath 迁移为每个 profile 自带库(仅当 profile 无自带库)', () => {
  // 老配置: 库挂顶层, profile 无 vaultPath -> 应被种子填充
  const migrated = normalizeConfig({ vaultPath: '/库/A', profiles: [{ id: 'a' }, { id: 'b' }] });
  assert.equal(migrated.profiles[0].vaultPath, '/库/A');
  assert.equal(migrated.profiles[1].vaultPath, '/库/A');
  assert.ok(!('vaultPath' in migrated), '顶层 vaultPath 不再存在于新契约');
  // profile 已自带库 -> 不被旧顶层覆盖
  const kept = normalizeConfig({ vaultPath: '/库/旧', profiles: [{ id: 'a', vaultPath: '/库/新' }] });
  assert.equal(kept.profiles[0].vaultPath, '/库/新');
});

test('normalizeConfig: trayIcon 三态净化, 非法回落默认星', () => {
  assert.deepEqual(normalizeConfig({}).trayIcon, { kind: 'preset', preset: 'star' });
  assert.deepEqual(normalizeConfig({ trayIcon: { kind: 'preset', preset: 'gem' } }).trayIcon, { kind: 'preset', preset: 'gem' });
  assert.deepEqual(normalizeConfig({ trayIcon: { kind: 'preset', preset: '不存在' } }).trayIcon, { kind: 'preset', preset: 'star' });
  assert.deepEqual(normalizeConfig({ trayIcon: { kind: 'glyph', char: '🦊' } }).trayIcon, { kind: 'glyph', char: '🦊' });
  assert.deepEqual(normalizeConfig({ trayIcon: { kind: 'glyph', char: '   ' } }).trayIcon, { kind: 'preset', preset: 'star' });
  assert.deepEqual(normalizeConfig({ trayIcon: { kind: 'image', dataUrl: 'data:image/png;base64,AAAA' } }).trayIcon, { kind: 'image', dataUrl: 'data:image/png;base64,AAAA' });
  assert.deepEqual(normalizeConfig({ trayIcon: { kind: 'image', dataUrl: 'http://evil/x.png' } }).trayIcon, { kind: 'preset', preset: 'star' });
});
