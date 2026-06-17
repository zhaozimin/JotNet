// ============================================================================
//  i18n.test.js - 语言解析自证 (shared/i18n)
//
//  覆盖: resolveLocale 显式选择(合法/非法回落) 与 跟随系统(zh 简繁分流 / ja / ko /
//  en / 未知回落英文); normalizeLanguage 收敛脏输入; tMain 占位替换; PRODUCT_NAME 改名。
// ============================================================================
'use strict';
const test = require('node:test');
const assert = require('node:assert');

const { resolveLocale, normalizeLanguage, tMain, PRODUCT_NAME, LOCALES } = require('../dist/shared/i18n');

test('resolveLocale: 显式选择合法则原样返回', () => {
  for (const l of LOCALES) assert.equal(resolveLocale(l, 'whatever'), l);
});

test('resolveLocale: 显式选择非法回落英文', () => {
  assert.equal(resolveLocale('fr', 'zh-CN'), 'en');
  assert.equal(resolveLocale('', 'zh-CN'), 'en');
});

test('resolveLocale: 跟随系统 — 中文按简繁分流', () => {
  assert.equal(resolveLocale('system', 'zh-Hans-CN'), 'zh-Hans');
  assert.equal(resolveLocale('system', 'zh-CN'), 'zh-Hans');
  assert.equal(resolveLocale('system', 'zh'), 'zh-Hans');
  assert.equal(resolveLocale('system', 'zh-Hant-TW'), 'zh-Hant');
  assert.equal(resolveLocale('system', 'zh-TW'), 'zh-Hant');
  assert.equal(resolveLocale('system', 'zh-HK'), 'zh-Hant');
  assert.equal(resolveLocale('system', 'zh-MO'), 'zh-Hant');
});

test('resolveLocale: 跟随系统 — ja / ko / en', () => {
  assert.equal(resolveLocale('system', 'ja-JP'), 'ja');
  assert.equal(resolveLocale('system', 'ja'), 'ja');
  assert.equal(resolveLocale('system', 'ko-KR'), 'ko');
  assert.equal(resolveLocale('system', 'en-US'), 'en');
});

test('resolveLocale: 跟随系统 — 未知语言回落英文', () => {
  assert.equal(resolveLocale('system', 'fr-FR'), 'en');
  assert.equal(resolveLocale('system', ''), 'en');
  assert.equal(resolveLocale('system', undefined), 'en');
});

test('normalizeLanguage: 收敛脏输入到合法 Language', () => {
  assert.equal(normalizeLanguage('system'), 'system');
  assert.equal(normalizeLanguage('zh-Hant'), 'zh-Hant');
  assert.equal(normalizeLanguage('en'), 'en');
  assert.equal(normalizeLanguage('xx'), 'system');
  assert.equal(normalizeLanguage(undefined), 'system');
  assert.equal(normalizeLanguage(123), 'system');
  assert.equal(normalizeLanguage(null), 'system');
});

test('tMain: 占位符替换 + 缺键回落英文', () => {
  assert.equal(tMain('zh-Hans', 'notify.done.body', { key: '⌘⇧I' }), '按下 ⌘⇧I 随时记录灵感');
  assert.equal(tMain('en', 'tray.capture'), 'Quick Capture');
});

test('PRODUCT_NAME: 中文改名兜网, 英文维持品牌', () => {
  assert.equal(PRODUCT_NAME['zh-Hans'], '兜网');
  assert.equal(PRODUCT_NAME['zh-Hant'], '兜網');
  assert.equal(PRODUCT_NAME['en'], 'Quickly for Obsidian');
});
