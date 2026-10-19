/*
 * [INPUT]: window.quickly、I18N 与 HotkeyRecorder
 * [OUTPUT]: 首次引导配置与完成动作
 * [POS]: Windows 首次引导逻辑
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */
// ============================================================================
//  onboarding.js - 首次引导向导逻辑 · iOS 17
//
//  六步线性向导, 字段即时回写。快捷键录制走共享 HotkeyRecorder;
//  记录样式含时间戳位置(前/后)与实时预览; 完成即落配置。
//  POS: 引导界面逻辑, 经 window.quickly(Windows 版由 win/web/bridge 注入)读写配置并完成引导。
//  [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
// ============================================================================
'use strict';

const $ = (id) => document.getElementById(id);
const api = window.quickly;
const HK = window.HotkeyRecorder;
const T = (k, p) => window.I18N.t(k, p);
const LAST_STEP = 5;

let config = null;
let profile = null;
let step = 0;

// --------- 分段控件助手 ---------
function segVal(name) {
  const b = document.querySelector(`.seg[data-name="${name}"] button.on`);
  return b ? b.dataset.val : null;
}
function setSeg(name, val) {
  document.querySelectorAll(`.seg[data-name="${name}"] button`).forEach((b) => b.classList.toggle('on', b.dataset.val === val));
}
function bindSeg(name, cb) {
  document.querySelectorAll(`.seg[data-name="${name}"] button`).forEach((b) => {
    b.addEventListener('click', () => { setSeg(name, b.dataset.val); cb && cb(b.dataset.val); });
  });
}

// ---------------------------------------------------------------------------
//  启动
// ---------------------------------------------------------------------------
async function init() {
  if (navigator.userAgent.includes('Windows') || navigator.platform.includes('Win')) {
    document.body.classList.add('platform-win');
  }
  await window.I18N.init(); // 先按 locale 注入静态文案(默认跟随系统)
  config = await api.getConfig();
  profile = config.profiles[0];
  config.activeProfileId = profile.id;

  await populateVaults();
  prefill();
  bindNav();
  bindVault();
  bindHotkey();
  bindLocation();
  bindContent();
  render();
}

function prefill() {
  $('hotkeyDisplay').textContent = HK.prettyKeys(profile.hotkey || 'CommandOrControl+Shift+I');
  const t = profile.target || {};
  $('tMode').value = t.mode === 'fixed' ? 'fixed' : 'daily';
  $('tFile').value = t.mode === 'fixed' ? (t.file || '') : '收集箱/灵感.md';
  const ins = profile.insertion || {};
  $('iPosition').value = ins.position || 'heading';
  $('iHeading').value = ins.heading || '收集箱';
  $('iOrder').value = ins.headingOrder || 'bottom';
  const c = profile.content || {};
  $('cLineFormat').value = c.lineFormat || 'bullet';
  setSeg('cTimestampPos', c.timestampPosition || 'suffix');
  $('cTimestampFormat').value = c.timestampFormat || 'HH:mm';
  syncLocationRows();
  syncTsRow();
  updatePreview();
}

// ---------------------------------------------------------------------------
//  导航
// ---------------------------------------------------------------------------
function render() {
  document.querySelectorAll('.step').forEach((el) => { el.hidden = Number(el.dataset.step) !== step; });
  $('bar').style.transform = `scaleX(${step / LAST_STEP})`; // 只动 transform, 不触发重排
  $('backBtn').hidden = step === 0;
  $('nextBtn').textContent = step === 0 ? T('onb.start') : step === LAST_STEP ? T('onb.finish') : T('onb.next');
  $('dots').textContent = Array.from({ length: LAST_STEP + 1 }, (_, i) => (i === step ? '●' : '○')).join(' ');
  if (step === LAST_STEP) renderSummary();
}

function bindNav() {
  $('nextBtn').addEventListener('click', onNext);
  $('backBtn').addEventListener('click', () => { step = Math.max(0, step - 1); render(); });
}
async function onNext() {
  if (!validateStep()) return;
  if (step === LAST_STEP) { await api.finishOnboarding(config); return; }
  step++;
  render();
}
function validateStep() {
  if (step === 1 && !profile.vaultPath) { $('vaultWarn').textContent = T('onb.s1.warn'); return false; }
  return true;
}

// ---------------------------------------------------------------------------
//  Step 1 · 笔记库
// ---------------------------------------------------------------------------
async function populateVaults() {
  const vaults = await api.detectVaults();
  const sel = $('vaultSelect');
  sel.innerHTML = '';
  sel.add(new Option(T('onb.s1.selectPlaceholder'), ''));
  for (const v of vaults) sel.add(new Option(`${v.name}  (${v.path})`, v.path));
  if (!profile.vaultPath && vaults.length > 0) {
    const picked = vaults.find((v) => v.open) || vaults[0];
    await setVault(picked.path);
  }
  sel.value = profile.vaultPath || '';
}
function bindVault() {
  $('vaultSelect').addEventListener('change', (e) => setVault(e.target.value));
  $('browseVault').addEventListener('click', async () => {
    const p = await api.pickFolder();
    if (!p) return;
    if (![...$('vaultSelect').options].some((o) => o.value === p)) $('vaultSelect').add(new Option(`${p} (${T('common.custom')})`, p));
    $('vaultSelect').value = p;
    setVault(p);
  });
}
async function setVault(p) {
  profile.vaultPath = p; // 库下沉进 profile: 引导期绑定的就是默认配置的库
  $('vaultPath').textContent = p || T('onb.s1.notSelected');
  $('vaultWarn').textContent = '';
  if (p && profile.target.mode === 'daily') {
    const d = await api.detectDaily(p);
    profile.target = { mode: 'daily', folder: d.folder, format: d.format };
  }
}

// ---------------------------------------------------------------------------
//  Step 2 · 快捷键录制 (共享 HotkeyRecorder)
// ---------------------------------------------------------------------------
function bindHotkey() {
  HK.attach({ btn: $('recordBtn'), display: $('hotkeyDisplay'), hint: $('hotkeyHint'), onSet: (a) => { profile.hotkey = a; } });
}

// ---------------------------------------------------------------------------
//  Step 3 · 写入位置
// ---------------------------------------------------------------------------
function bindLocation() {
  $('tMode').addEventListener('change', () => { syncLocationRows(); readLocation(); });
  $('iPosition').addEventListener('change', () => { syncLocationRows(); readLocation(); });
  ['tFile', 'iHeading'].forEach((id) => $(id).addEventListener('input', readLocation));
  $('iOrder').addEventListener('change', readLocation);
}
function syncLocationRows() {
  $('fixedRow').hidden = $('tMode').value !== 'fixed';
  $('headingRow').hidden = $('iPosition').value !== 'heading';
}
async function readLocation() {
  if ($('tMode').value === 'fixed') {
    profile.target = { mode: 'fixed', file: $('tFile').value.trim() || '收集箱/灵感.md' };
  } else if (profile.target.mode !== 'daily') {
    const d = profile.vaultPath ? await api.detectDaily(profile.vaultPath) : { folder: '', format: 'YYYY-MM-DD' };
    profile.target = { mode: 'daily', folder: d.folder, format: d.format };
  }
  profile.insertion = {
    position: $('iPosition').value,
    heading: $('iHeading').value.trim() || '收集箱',
    headingOrder: $('iOrder').value,
    createHeadingIfMissing: true,
  };
}

// ---------------------------------------------------------------------------
//  Step 4 · 记录样式
// ---------------------------------------------------------------------------
function bindContent() {
  $('cLineFormat').addEventListener('change', () => { readContent(); updatePreview(); });
  $('cTimestampFormat').addEventListener('input', () => { readContent(); updatePreview(); });
  bindSeg('cTimestampPos', () => { syncTsRow(); readContent(); updatePreview(); });
}
function syncTsRow() {
  $('onbTsFormatField').classList.toggle('hidden', segVal('cTimestampPos') === 'none');
}
function readContent() {
  profile.content = {
    ...profile.content,
    lineFormat: $('cLineFormat').value,
    timestampPosition: segVal('cTimestampPos') || 'none',
    timestampFormat: $('cTimestampFormat').value.trim() || 'HH:mm',
  };
}
function sampleTime(fmt) {
  return fmt.replace(/YYYY/g, '2026').replace(/MM/g, '06').replace(/DD/g, '15')
    .replace(/HH/g, '09').replace(/mm/g, '30').replace(/ss/g, '05');
}
function updatePreview() {
  const marker = { bullet: '- ', task: '- [ ] ', quote: '> ', plain: '' }[$('cLineFormat').value];
  const pos = segVal('cTimestampPos');
  const ts = pos !== 'none' ? sampleTime($('cTimestampFormat').value.trim() || 'HH:mm') : '';
  const segs = [];
  if (pos === 'prefix' && ts) segs.push(ts);
  segs.push(T('common.sampleText'));
  if (pos === 'suffix' && ts) segs.push(ts);
  $('preview').textContent = marker + segs.join(' ');
}

// ---------------------------------------------------------------------------
//  Step 5 · 完成摘要
// ---------------------------------------------------------------------------
function renderSummary() {
  $('doneHotkey').textContent = HK.prettyKeys(profile.hotkey || 'CommandOrControl+Shift+I');
  const t = profile.target;
  const where = t.mode === 'fixed' ? T('common.where.fixed', { file: t.file })
    : t.mode === 'folder' ? T('common.where.folder') : T('common.where.daily');
  const ins = profile.insertion;
  const order = ins.headingOrder === 'top' ? T('common.order.top') : T('common.order.bottom');
  const how = ins.position === 'heading' ? T('common.how.heading', { heading: ins.heading, order })
    : ins.position === 'prepend' ? T('common.how.prepend') : T('common.how.append');
  $('summary').innerHTML = '';
  const rows = [
    [T('onb.s5.sumHotkey'), HK.prettyKeys(profile.hotkey || 'CommandOrControl+Shift+I')],
    [T('onb.s5.sumVault'), profile.vaultPath.split('/').pop() || profile.vaultPath],
    [T('onb.s5.sumWrite'), T('common.writeSummary', { where, how })],
  ];
  for (const [k, v] of rows) {
    const row = document.createElement('div');
    row.className = 'sum-row';
    const key = document.createElement('span'); key.className = 'sum-k'; key.textContent = k;
    const val = document.createElement('span'); val.className = 'sum-v'; val.textContent = v;
    row.append(key, val);
    $('summary').append(row);
  }
}

init();
