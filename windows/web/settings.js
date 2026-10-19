/*
 * [INPUT]: window.quickly、I18N 与 HotkeyRecorder
 * [OUTPUT]: 设置读写、预览与配置切换
 * [POS]: Windows 设置逻辑
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */
// ============================================================================
//  settings.js - 设置窗交互逻辑 (iOS 17 多配置标签页)
//
//  内存持整份 config + currentIndex; 标签栏 = Profile 选择器(切 Tab 即切 Profile)。
//  「常规」面板: 应用级(语言/自启/激活); 「配置N」面板: 该 Profile 完整配方
//  (绑定库 + 写到哪里 + 插到哪 + 内容模板 + 快捷键/名称/设为默认)。
//  库下沉进 Profile —— vault 取自 config.profiles[i].vaultPath, 不同配置可写不同库。
//  readForm/writeForm 双向同步; 分段控件(seg)/开关(switch)/快捷键录制(共享 HotkeyRecorder)/实时预览。
//  字段问号点击弹单一浮层气泡(HELP 数据驱动); 预览 token 渲染是 core/text 轻量镜像。
//  状态栏图标(initIconAndAd): 预设/字符/图片三态(对所有人开放) + 顶部课程入口外链。
//  Windows 版只绘制 4 个预设: 隐藏「来源」与字符/图片两行; Mac 版写入的字符/图片设置, 用户没改预设就原样保留。
//  POS: 设置界面逻辑, 经 window.quickly(Windows 版由 win/web/bridge 注入)读写配置/探测 Obsidian/打开课程入口外链。
//  [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
// ============================================================================
'use strict';

const $ = (id) => document.getElementById(id);
const api = window.quickly;
const T = (k, p) => window.I18N.t(k, p);
const HK = () => window.HotkeyRecorder;

let config = null;
let currentIndex = 0;       // 当前编辑的 profile 下标
let activePanel = 'general'; // 'general' | 'profile' —— 决定 Tab 高亮与配方栏显隐
let detectedVaults = [];    // 启动时探测一次, 各配置共用候选
let uploadedDataUrl = '';   // 当前自定义状态栏图片(44² data URL)
let originalTrayIcon = null; // 打开设置时的状态栏图标配置(Windows 版据此保留 Mac 版的字符/图片设置)

const isWin = () => document.body.classList.contains('platform-win');

const curProfile = () => config.profiles[currentIndex];

// --------- 分段控件助手 ---------
function segVal(name) {
  const b = document.querySelector(`.seg[data-name="${name}"] button.on`);
  return b ? b.dataset.val : null;
}
function setSeg(name, val) {
  document.querySelectorAll(`.seg[data-name="${name}"] button`).forEach((b) => {
    b.classList.toggle('on', b.dataset.val === val);
  });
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
  await window.I18N.init(); // 先按生效 locale 注入静态文案
  config = await api.getConfig();
  detectedVaults = await api.detectVaults();

  // 宿主可经 ?profile=<id> 指定落在哪个配置(库失效时直接打开那个配置), 否则落在默认配置
  const wanted = new URLSearchParams(location.search).get('profile') || config.activeProfileId;
  currentIndex = Math.max(0, config.profiles.findIndex((p) => p.id === wanted));
  $('launchAtLogin').checked = !!config.launchAtLogin;
  $('language').value = config.language || 'system';

  bindEvents();
  writeForm(curProfile());
  showPanel('profile'); // 开窗即落在默认配置页, 一眼看见自己的配方
  initIconAndAd();
}

// ---------------------------------------------------------------------------
//  标签栏: 常规(静态) | 配置组(动态, 末尾「+」) —— 标签即 Profile 选择器
// ---------------------------------------------------------------------------
function renderProfileTabs() {
  const box = $('profileTabs');
  box.innerHTML = '';
  config.profiles.forEach((p, i) => {
    const b = document.createElement('button');
    b.className = 'tab' + (activePanel === 'profile' && i === currentIndex ? ' on' : '');
    b.dataset.idx = String(i);
    b.textContent = p.name || T('common.unnamed');
    if (p.id === config.activeProfileId) b.classList.add('is-default'); // 默认配置标记(小圆点)
    b.addEventListener('click', () => switchToProfile(i));
    box.appendChild(b);
  });
  const add = document.createElement('button');
  add.className = 'tab tab-add';
  add.id = 'addProfile';
  add.textContent = '+';
  add.title = T('set.p.add');
  add.addEventListener('click', addProfile);
  box.appendChild(add);
}

// 切面板: 收敛 panel 显隐 + Tab 高亮 + 配方栏显隐 于一处
function showPanel(name) {
  activePanel = name;
  document.querySelectorAll('.panel').forEach((p) => p.classList.toggle('hidden', p.dataset.panel !== name));
  $('recipeBar').classList.toggle('hidden', name !== 'profile');
  document.querySelector('.tab[data-tab="general"]').classList.toggle('on', name === 'general');
  renderProfileTabs();
}

function switchToProfile(i) {
  readForm();
  currentIndex = i;
  writeForm(curProfile());
  showPanel('profile');
}

async function addProfile() {
  readForm();
  const np = await api.newProfile(config.profiles);
  np.name = T('set.p.newName', { n: config.profiles.length + 1 });
  np.vaultPath = curProfile().vaultPath || ''; // 继承当前配置的库作种子, 省一次重选
  config.profiles.push(np);
  currentIndex = config.profiles.length - 1;
  writeForm(curProfile());
  showPanel('profile');
}

function delProfile() {
  if (config.profiles.length <= 1) { toast(T('set.toast.keepOne')); return; }
  const removed = config.profiles.splice(currentIndex, 1)[0];
  if (config.activeProfileId === removed.id) config.activeProfileId = config.profiles[0].id;
  currentIndex = 0;
  writeForm(curProfile());
  showPanel('profile');
}

// 仅刷新当前 Tab 的文字(改名时即时, 不重建整条标签栏)
function updateCurrentTabLabel() {
  const tab = $('profileTabs').querySelector(`.tab[data-idx="${currentIndex}"]`);
  if (tab) tab.textContent = $('pName').value.trim() || T('common.unnamed');
}

// ---------------------------------------------------------------------------
//  Vault (每配置自带; 候选来自启动时探测, 同步选中当前配置的库)
// ---------------------------------------------------------------------------
function populateVaults(selected) {
  const sel = $('vaultSelect');
  sel.innerHTML = '';
  sel.add(new Option(T('set.g.vaultPlaceholder'), ''));
  for (const v of detectedVaults) sel.add(new Option(v.name, v.path));
  if (selected && !detectedVaults.some((v) => v.path === selected)) {
    sel.add(new Option(T('common.custom'), selected));
  }
  sel.value = selected || '';
}
function updateVaultDisplay(p) {
  $('vaultPath').textContent = p || T('set.g.notSet');
}

// ---------------------------------------------------------------------------
//  表单 <-> 模型
// ---------------------------------------------------------------------------
function writeForm(p) {
  $('pName').value = p.name;
  $('isActive').checked = config.activeProfileId === p.id;
  $('hotkeyDisplay').textContent = HK().prettyKeys(p.hotkey || 'CommandOrControl+Shift+I');
  $('hotkeyHint').textContent = '';

  populateVaults(p.vaultPath);
  updateVaultDisplay(p.vaultPath);

  const t = p.target || {};
  setSeg('tMode', t.mode || 'daily');
  $('tFile').value = t.mode === 'fixed' ? (t.file || '') : '';
  $('tFolder').value = t.mode === 'daily' || t.mode === 'folder' ? (t.folder || '') : '';
  $('tFormat').value = t.mode === 'daily' ? (t.format || 'YYYY-MM-DD') : 'YYYY-MM-DD';
  $('tNamePattern').value = t.mode === 'folder' ? (t.namePattern || 'YYYY-MM-DD HHmmss') : 'YYYY-MM-DD HHmmss';

  const ins = p.insertion || {};
  setSeg('iPosition', ins.position || 'heading');
  $('iHeading').value = ins.heading || '';
  setSeg('iOrder', ins.headingOrder || 'bottom');
  $('iCreate').checked = ins.createHeadingIfMissing !== false;

  const c = p.content || {};
  setSeg('cLineFormat', c.lineFormat || 'bullet');
  setSeg('cTimestampPos', c.timestampPosition || 'none');
  $('cTimestampFormat').value = c.timestampFormat || 'HH:mm';
  $('cPrefix').value = c.prefix || '';
  $('cSuffix').value = c.suffix || '';
  $('cTags').value = (c.tags || []).join(', ');

  applyVisibility();
  updatePreview();
  updateRecipe();
}

function readTarget() {
  const m = segVal('tMode');
  if (m === 'fixed') return { mode: 'fixed', file: $('tFile').value.trim() };
  if (m === 'folder') return { mode: 'folder', folder: $('tFolder').value.trim(), namePattern: $('tNamePattern').value.trim() || 'YYYY-MM-DD HHmmss' };
  return { mode: 'daily', folder: $('tFolder').value.trim(), format: $('tFormat').value.trim() || 'YYYY-MM-DD' };
}

function readForm() {
  const p = config.profiles[currentIndex];
  if (!p) return;
  // 该 Profile 的完整配方
  p.name = $('pName').value.trim() || T('common.unnamed');
  p.vaultPath = $('vaultSelect').value;
  p.target = readTarget();
  p.insertion = {
    position: segVal('iPosition'),
    heading: $('iHeading').value.trim(),
    headingOrder: segVal('iOrder'),
    createHeadingIfMissing: $('iCreate').checked,
  };
  p.content = {
    prefix: $('cPrefix').value,
    suffix: $('cSuffix').value,
    timestampPosition: segVal('cTimestampPos') || 'none',
    timestampFormat: $('cTimestampFormat').value.trim() || 'HH:mm',
    lineFormat: segVal('cLineFormat') || 'bullet',
    tags: $('cTags').value.split(',').map((s) => s.trim()).filter(Boolean),
  };
  if ($('isActive').checked) config.activeProfileId = p.id; // 默认配置(radio)的兜底对齐
  // 应用级(常规面板)
  config.launchAtLogin = $('launchAtLogin').checked;
  config.language = $('language').value;
  config.trayIcon = readTrayIcon();
}

// ---------------------------------------------------------------------------
//  条件显隐 + 预览
// ---------------------------------------------------------------------------
function applyVisibility() {
  const m = segVal('tMode');
  $('tFileRow').classList.toggle('hidden', m !== 'fixed');
  $('tFolderRow').classList.toggle('hidden', m === 'fixed');
  $('tFormatRow').classList.toggle('hidden', m !== 'daily');
  $('tNameRow').classList.toggle('hidden', m !== 'folder');

  const heading = segVal('iPosition') === 'heading';
  $('iHeadingRow').classList.toggle('hidden', !heading);
  $('iOrderRow').classList.toggle('hidden', !heading);
  $('iCreateRow').classList.toggle('hidden', !heading);

  $('tsFormatRow').classList.toggle('hidden', segVal('cTimestampPos') === 'none');
}

// 日期格式示例渲染: 样本值全为数字, 故链式 replace 无字母回吃风险 (longest-first)。
function sampleTime(fmt) {
  return fmt
    .replace(/YYYY/g, '2026').replace(/YY/g, '26')
    .replace(/MM/g, '06').replace(/M/g, '6')
    .replace(/DD/g, '15').replace(/D/g, '15')
    .replace(/HH/g, '09').replace(/H/g, '9')
    .replace(/hh/g, '09').replace(/h/g, '9')
    .replace(/mm/g, '30').replace(/m/g, '30')
    .replace(/ss/g, '05').replace(/s/g, '5');
}

// {{token}} 示例值: 与 settings.html「可用变量」表同源, 命名 token 走查表(不与字母冲突),
// {{date:格式}} 复用 sampleTime。统一一处替换, 无逐 token 分支。
const PREVIEW_TOKENS = {
  date: '2026-06-15', time: '09:30', datetime: '2026-06-15 09:30',
  weekday: 'Monday', // 真实 {{weekday}} 输出即英文, 故样例固定英文
};
function renderTokens(str) {
  return str.replace(/\{\{([^}]+)\}\}/g, (_, raw) => {
    const expr = String(raw).trim();
    const custom = expr.match(/^date:(.+)$/);
    if (custom) return sampleTime(custom[1].trim());
    if (expr === 'clipboard') return T('common.sampleClipboard'); // 样例随 locale
    return PREVIEW_TOKENS[expr] ?? '…'; // 未知 token 退化为占位
  });
}

function updatePreview() {
  const marker = { bullet: '- ', task: '- [ ] ', quote: '> ', plain: '' }[segVal('cLineFormat')];
  const pos = segVal('cTimestampPos');
  const ts = pos !== 'none' ? sampleTime($('cTimestampFormat').value.trim() || 'HH:mm') : '';
  const tags = $('cTags').value.split(',').map((s) => s.trim()).filter(Boolean).map((t) => '#' + t.replace(/^#+/, ''));
  const prefix = renderTokens($('cPrefix').value.trim());
  const suffix = renderTokens($('cSuffix').value.trim());
  const segs = [];
  if (pos === 'prefix' && ts) segs.push(ts);
  if (prefix) segs.push(prefix);
  segs.push(T('common.sampleText'));
  if (suffix) segs.push(suffix);
  if (pos === 'suffix' && ts) segs.push(ts);
  segs.push(...tags);
  $('preview').textContent = marker + segs.join(' ');
}

// 配方栏: 把当前编辑中的 Profile 浓缩成"键 → 位置 → 格式"一行
function updateRecipe() {
  $('recipeName').textContent = $('pName').value.trim() || T('common.unnamed');
  $('recipeHotkey').textContent = HK().prettyKeys(curProfile().hotkey || 'CommandOrControl+Shift+I');

  const m = segVal('tMode');
  const where = m === 'fixed' ? T('common.where.fixed', { file: $('tFile').value.trim() || '…' })
    : m === 'folder' ? T('common.where.folder') : T('common.where.daily');

  const pos = segVal('iPosition');
  const order = segVal('iOrder') === 'top' ? T('common.order.top') : T('common.order.bottom');
  const how = pos === 'heading' ? T('common.how.heading', { heading: $('iHeading').value.trim() || '收集箱', order })
    : pos === 'prepend' ? T('common.how.prepend') : T('common.how.append');

  const lf = { bullet: T('common.lfBullet'), task: T('common.lfTask'), quote: T('common.lfQuote'), plain: T('common.lfPlain') }[segVal('cLineFormat')];
  const tp = segVal('cTimestampPos');
  const ts = tp === 'prefix' ? T('common.recipe.tsBefore') : tp === 'suffix' ? T('common.recipe.tsAfter') : T('common.recipe.tsNone');

  $('recipePath').textContent = `${where} · ${how} · ${lf} · ${ts}`;
}

// ---------------------------------------------------------------------------
//  字段帮助气泡 (Help Tooltip) — 单一浮层, 文案由 i18n 字典(help.<key>.title/body)
//  按 locale 驱动, 一份气泡服务全部字段。data-help 值即字典子键。
// ---------------------------------------------------------------------------
let helpFor = null;
function showHelp(key, btn) {
  const tip = $('helptip');
  tip.innerHTML = `<div class="ht-title">${T('help.' + key + '.title')}</div><div class="ht-body">${T('help.' + key + '.body')}</div>`;
  tip.classList.remove('hidden');
  // 定位: 默认贴问号下方左对齐; 超出右/下边界则收边或上翻 (clamp, 无方位分支)
  const r = btn.getBoundingClientRect();
  const pad = 12, gap = 8, w = tip.offsetWidth, ht = tip.offsetHeight;
  const left = Math.min(Math.max(pad, r.left), window.innerWidth - pad - w);
  let top = r.bottom + gap;
  if (top + ht > window.innerHeight - pad) top = r.top - gap - ht;
  tip.style.left = left + 'px';
  tip.style.top = Math.max(pad, top) + 'px';
  helpFor = key;
}
function hideHelp() {
  $('helptip').classList.add('hidden');
  helpFor = null;
}
function bindHelp() {
  document.querySelectorAll('.help-btn').forEach((b) => {
    b.addEventListener('click', (e) => {
      e.stopPropagation(); // 阻断冒泡, 否则下方 document 监听会立刻把刚开的气泡关掉
      if (helpFor === b.dataset.help) hideHelp();
      else showHelp(b.dataset.help, b);
    });
  });
  // 点气泡/问号之外、Esc、窗口尺寸变动 -> 关闭 (避免错位悬挂)
  document.addEventListener('click', (e) => {
    if (!e.target.closest('#helptip') && !e.target.closest('.help-btn')) hideHelp();
  });
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape') hideHelp(); });
  window.addEventListener('resize', hideHelp);
}

// ---------------------------------------------------------------------------
//  语言即时切换: setLocale 已刷新所有 [data-i18n] 静态文案, 这里补刷 JS 动态文案
// ---------------------------------------------------------------------------
function relocalize(loc) {
  window.I18N.setLocale(loc);
  renderProfileTabs();                     // 刷新「+」title 与未命名回落
  populateVaults(curProfile().vaultPath);  // 刷新「选择…」「自定义」等本地化选项(保留当前选择)
  updateVaultDisplay(curProfile().vaultPath);
  updateRecipe();
  updatePreview();
  if (helpFor) { const b = document.querySelector(`.help-btn[data-help="${helpFor}"]`); if (b) showHelp(helpFor, b); }
}

// ---------------------------------------------------------------------------
//  事件
// ---------------------------------------------------------------------------
function bindEvents() {
  bindHelp();

  // 常规 Tab(静态)
  document.querySelector('.tab[data-tab="general"]').addEventListener('click', () => { readForm(); showPanel('general'); });

  // 每配置自带的库: 选择 / 浏览
  $('vaultSelect').addEventListener('change', (e) => { curProfile().vaultPath = e.target.value; updateVaultDisplay(e.target.value); });
  $('browseVault').addEventListener('click', async () => {
    const p = await api.pickFolder();
    if (!p) return;
    curProfile().vaultPath = p;
    if (!detectedVaults.some((v) => v.path === p)) detectedVaults.push({ name: p.split('/').pop() || p, path: p });
    populateVaults(p);
    updateVaultDisplay(p);
  });

  // 语言: 即时切换(无需重启窗口); 选「跟随系统」由主进程解析出具体 locale
  $('language').addEventListener('change', async (e) => {
    config.language = e.target.value;
    relocalize(await api.resolveLocale(e.target.value));
  });

  bindSeg('tMode', () => { applyVisibility(); updateRecipe(); });
  bindSeg('iPosition', () => { applyVisibility(); updateRecipe(); });
  bindSeg('iOrder', updateRecipe);
  bindSeg('cLineFormat', () => { updatePreview(); updateRecipe(); });
  bindSeg('cTimestampPos', () => { applyVisibility(); updatePreview(); updateRecipe(); });
  ['cTimestampFormat', 'cPrefix', 'cSuffix', 'cTags'].forEach((id) => $(id).addEventListener('input', updatePreview));
  ['tFile', 'iHeading'].forEach((id) => $(id).addEventListener('input', updateRecipe));
  $('pName').addEventListener('input', () => { updateRecipe(); updateCurrentTabLabel(); });

  $('detectDaily').addEventListener('click', async () => {
    const vault = curProfile().vaultPath;
    if (!vault) { toast(T('set.toast.pickVault')); return; }
    const d = await api.detectDaily(vault);
    $('tFolder').value = d.folder;
    $('tFormat').value = d.format;
    toast(T('set.toast.detected'));
  });

  HK().attach({
    btn: $('recordHotkey'), display: $('hotkeyDisplay'), hint: $('hotkeyHint'),
    onSet: (accel) => { curProfile().hotkey = accel; updateRecipe(); },
  });

  // 设为默认(radio 语义): 勾选即设默认; 不允许取消唯一默认 -> 回弹勾选
  $('isActive').addEventListener('change', (e) => {
    if (e.target.checked) config.activeProfileId = curProfile().id;
    else { e.target.checked = true; return; }
    renderProfileTabs(); // 刷新默认标记
  });

  $('delProfile').addEventListener('click', delProfile);

  $('save').addEventListener('click', async () => {
    readForm();
    const def = config.profiles.find((p) => p.id === config.activeProfileId) || config.profiles[0];
    if (!def.vaultPath) { toast(T('set.toast.needVault')); return; } // 默认配置须有库才可用
    await api.saveConfig(config);
    toast(T('set.toast.saved'));
  });
}

// ---------------------------------------------------------------------------
//  状态栏图标 + 课程入口 (对所有人开放, 无登录/激活分支)
// ---------------------------------------------------------------------------
function initIconAndAd() {
  writeTrayIcon(config.trayIcon || { kind: 'preset', preset: 'star' });
  $('adBanner').addEventListener('click', () => api.openAd()); // 课程入口 → 公开课飞书 wiki

  bindSeg('iconKind', applyIconKindVisibility);
  bindSeg('iconPreset', () => {});
  $('iconGlyph').addEventListener('input', () => setSeg('iconKind', 'glyph'));

  $('iconUpload').addEventListener('click', () => $('iconFile').click());
  $('iconFile').addEventListener('change', (e) => {
    const file = e.target.files[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => downscale(reader.result, 44, (dataUrl) => {
      uploadedDataUrl = dataUrl;
      setSeg('iconKind', 'image');
      applyIconKindVisibility();
      updateIconPreview();
    });
    reader.readAsDataURL(file);
    e.target.value = ''; // 允许重复选同一文件
  });
}

// 状态栏图标 模型 -> 表单
function writeTrayIcon(spec) {
  originalTrayIcon = spec;
  const kind = spec.kind === 'glyph' || spec.kind === 'image' ? spec.kind : 'preset';
  setSeg('iconKind', kind);
  setSeg('iconPreset', spec.kind === 'preset' ? spec.preset : 'star');
  $('iconGlyph').value = spec.kind === 'glyph' ? spec.char : '';
  uploadedDataUrl = spec.kind === 'image' ? spec.dataUrl : '';
  updateIconPreview();
  applyIconKindVisibility();
}

// 状态栏图标 表单 -> 模型 (图片缺失则回落默认星形)
function readTrayIcon() {
  if (isWin()) {
    const preset = segVal('iconPreset') || 'star';
    const orig = originalTrayIcon || {};
    const origPreset = orig.kind === 'preset' ? orig.preset : 'star';
    return orig.kind !== 'preset' && orig.kind && preset === origPreset ? orig : { kind: 'preset', preset };
  }
  const kind = segVal('iconKind');
  if (kind === 'glyph') {
    const char = $('iconGlyph').value.trim();
    return char ? { kind: 'glyph', char } : { kind: 'preset', preset: 'star' };
  }
  if (kind === 'image') {
    return uploadedDataUrl ? { kind: 'image', dataUrl: uploadedDataUrl } : { kind: 'preset', preset: 'star' };
  }
  return { kind: 'preset', preset: segVal('iconPreset') || 'star' };
}

function applyIconKindVisibility() {
  const k = isWin() ? 'preset' : segVal('iconKind');
  $('iconKindRow').classList.toggle('hidden', isWin());
  $('iconPresetRow').classList.toggle('hidden', k !== 'preset');
  $('iconGlyphRow').classList.toggle('hidden', k !== 'glyph');
  $('iconImageRow').classList.toggle('hidden', k !== 'image');
}

function updateIconPreview() {
  const img = $('iconPreview');
  if (uploadedDataUrl) { img.src = uploadedDataUrl; img.classList.remove('hidden'); }
  else { img.removeAttribute('src'); img.classList.add('hidden'); }
}

// 图片降采样到 size² 的 PNG data URL (居中 contain), 控制配置体积
function downscale(src, size, cb) {
  const img = new Image();
  img.onload = () => {
    const cv = document.createElement('canvas');
    cv.width = cv.height = size;
    const ctx = cv.getContext('2d');
    const scale = Math.min(size / img.width, size / img.height);
    const w = img.width * scale, h = img.height * scale;
    ctx.drawImage(img, (size - w) / 2, (size - h) / 2, w, h);
    cb(cv.toDataURL('image/png'));
  };
  img.onerror = () => toast(T('set.toast.imgFail'));
  img.src = src;
}

let toastTimer = null;
function toast(msg) {
  const t = $('toast');
  t.textContent = msg;
  t.classList.add('show');
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => t.classList.remove('show'), 2200);
}

init();
