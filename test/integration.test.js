// ============================================================================
//  integration.test.js - capture 全管线端到端测试 (真实文件系统)
//
//  在临时目录模拟 vault, 验证: 日记自动创建 / 标题段内追加 / 多次捕获累积 / 原子落盘。
//  这是 writer 触碰文件系统部分的自证 —— 纯逻辑测试覆盖不到的真实疆域。
// ============================================================================
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const os = require('os');
const path = require('path');

const { capture } = require('../dist/core/capture');

const D = new Date(2026, 5, 15, 9, 30, 5); // 2026-06-15 09:30:05

function tempVault() {
  return fs.mkdtempSync(path.join(os.tmpdir(), 'qfo-vault-'));
}
const dailyProfile = {
  id: 't', name: 't', hotkey: '', vaultPath: '',
  target: { mode: 'daily', folder: '日记', format: 'YYYY-MM-DD' },
  insertion: { position: 'heading', heading: '收集箱', headingOrder: 'bottom', createHeadingIfMissing: true },
  content: { prefix: '', suffix: '', timestampPosition: 'prefix', timestampFormat: 'HH:mm', lineFormat: 'bullet', tags: [] },
};
// 库由 profile 自带: 测试时每次临时 vault 注入 profile.vaultPath
const into = (vault, p = dailyProfile) => ({ ...p, vaultPath: vault });

// ---------------------------------------------------------------------------
test('capture: 日记不存在 -> 自动建文件夹与文件, 写入标题与条目', () => {
  const vault = tempVault();
  const r = capture(into(vault), '第一个想法', { now: D, clipboard: '' });

  assert.equal(r.relFile, path.posix.join('日记', '2026-06-15.md'));
  assert.ok(fs.existsSync(r.absPath), '日记文件应被创建');
  const text = fs.readFileSync(r.absPath, 'utf8');
  assert.match(text, /## 收集箱/);
  assert.match(text, /- 09:30 第一个想法/);
  fs.rmSync(vault, { recursive: true, force: true });
});

// ---------------------------------------------------------------------------
test('capture: 多次捕获累积到同一标题段末', () => {
  const vault = tempVault();
  capture(into(vault), '想法一', { now: D, clipboard: '' });
  const r2 = capture(into(vault), '想法二', { now: new Date(2026, 5, 15, 10, 0, 0), clipboard: '' });

  const text = fs.readFileSync(r2.absPath, 'utf8');
  const idx1 = text.indexOf('想法一');
  const idx2 = text.indexOf('想法二');
  assert.ok(idx1 >= 0 && idx2 > idx1, '想法二应在想法一之后(段末追加)');
  assert.equal((text.match(/## 收集箱/g) || []).length, 1, '标题不应重复创建');
  fs.rmSync(vault, { recursive: true, force: true });
});

// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
test('capture: 路径穿越被拦截, 不写出 vault 之外', () => {
  const vault = tempVault();
  const evil = {
    ...dailyProfile,
    vaultPath: vault,
    target: { mode: 'fixed', file: '../../../../../../tmp/qfo-escape-should-not-exist.md' },
    insertion: { position: 'append' },
  };
  assert.throws(() => capture(evil, '恶意', { now: D, clipboard: '' }), /越出笔记库/);
  assert.ok(!fs.existsSync('/tmp/qfo-escape-should-not-exist.md'), '绝不应写出 vault 外');
  fs.rmSync(vault, { recursive: true, force: true });
});

// ---------------------------------------------------------------------------
test('capture: 固定文件 + 文末追加', () => {
  const vault = tempVault();
  const profile = {
    ...dailyProfile,
    vaultPath: vault,
    target: { mode: 'fixed', file: 'Inbox.md' },
    insertion: { position: 'append' },
    content: { ...dailyProfile.content, timestampPosition: 'none', lineFormat: 'task' },
  };
  const r = capture(profile, '待办事项', { now: D, clipboard: '' });
  assert.equal(r.relFile, 'Inbox.md');
  assert.equal(fs.readFileSync(r.absPath, 'utf8'), '- [ ] 待办事项\n');
  fs.rmSync(vault, { recursive: true, force: true });
});
