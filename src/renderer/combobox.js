// ============================================================================
//  combobox.js - 零依赖 Combobox 组件 (window.Combobox)
//
//  [INPUT]: 依赖原生 select 的选项与 change 事件，使用 I18N 注入搜索文案。
//  [OUTPUT]: 提供 window.Combobox.enhance/enhanceAll，保留列表内滚动与键盘导航。
//  shadcn Combobox 的 vanilla 移植: 带搜索的浮层下拉 + 选中打勾 + 空态 + 键盘导航。
//  设计哲学: 渐进增强, 不夺真相源 —— 原生 <select> 仍是 value/change 的唯一真相,
//  Combobox 只是覆其上的表现皮肤。三条同步线保证皮肤永不脱节:
//    ① 用户选取 → 在 <select> 上派发真 change 事件 (业务监听器照常触发)
//    ② 劫持实例 value setter → 捕获业务 `sel.value = x` 的程序化赋值
//    ③ MutationObserver(childList+characterData) → 捕获重填充与 i18n 改文本
//  业务监听器继续使用原生 select 接口。
//  [POS]: renderer 共享选择器。引导页与设置页共用滚动边界和选中同步。
//  [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
// ============================================================================
'use strict';
(function () {
  // ----- 文案: 优先 I18N, 缺键回落(L 见下) ----------------------------------
  function L(key, fallback) {
    try { const v = window.I18N && window.I18N.t(key); return v && v !== key ? v : fallback; }
    catch (_) { return fallback; }
  }

  // ----- inline SVG (lucide 线性, 随 currentColor) ---------------------------
  const CHEVRON = '<svg class="cb-chevron" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 9 6 6 6-6"/></svg>';
  const SEARCH = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>';
  const CHECK = '<svg class="ci-check" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg>';

  let openOne = null; // 同一时刻至多一个浮层打开

  // 原生 value 描述符 —— 用它直接读写真值, 绕过被劫持的实例属性, 避免递归
  const VALUE_DESC = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value');

  function enhance(select) {
    if (select.dataset.cbDone) return;
    select.dataset.cbDone = '1';
    select.style.display = 'none';

    // ----- DOM 骨架 ---------------------------------------------------------
    const box = document.createElement('div');
    box.className = 'combobox';
    const trigger = document.createElement('button');
    trigger.type = 'button';
    trigger.className = 'combobox-trigger';
    trigger.setAttribute('role', 'combobox');
    trigger.setAttribute('aria-haspopup', 'listbox');
    trigger.setAttribute('aria-expanded', 'false');
    trigger.innerHTML = '<span class="combobox-value"></span>' + CHEVRON;
    box.appendChild(trigger);
    select.insertAdjacentElement('afterend', box);

    const valueEl = trigger.querySelector('.combobox-value');

    const pop = document.createElement('div');
    pop.className = 'combobox-pop hidden';
    pop.setAttribute('role', 'listbox');
    pop.innerHTML =
      '<div class="combobox-search-wrap">' + SEARCH +
      '<input class="combobox-search" type="text" autocomplete="off" spellcheck="false" /></div>' +
      '<div class="combobox-list"></div>';
    document.body.appendChild(pop);
    const searchInput = pop.querySelector('.combobox-search');
    const list = pop.querySelector('.combobox-list');
    searchInput.placeholder = L('cb.search', 'Search…');

    let active = -1; // 当前键盘高亮项在 visible 列表中的下标
    let visible = []; // 当前过滤后可见项 [{value,label}]

    // ----- 读真相: <select> 的选项与当前值 ----------------------------------
    const realValue = () => VALUE_DESC.get.call(select);
    const options = () => [...select.options]
      .filter((o) => o.value !== '') // value='' 仅作占位, 不入列表
      .map((o) => ({ value: o.value, label: (o.textContent || '').trim() }));
    const placeholderText = () => {
      const p = [...select.options].find((o) => o.value === '');
      return p ? (p.textContent || '').trim() : '';
    };

    // ----- 皮肤 ← 真相 ------------------------------------------------------
    function syncTrigger() {
      const cur = realValue();
      const opt = [...select.options].find((o) => o.value === cur);
      const empty = cur === '' || !opt;
      valueEl.textContent = empty ? placeholderText() : (opt.textContent || '').trim();
      trigger.title = valueEl.textContent;
      valueEl.classList.toggle('placeholder', empty);
    }

    function setActive(i, scroll = true) {
      active = i;
      [...list.children].forEach((el, k) => el.classList.toggle('active', k === i && el.dataset.value !== undefined));
      const el = list.children[i];
      if (scroll && el && el.scrollIntoView) el.scrollIntoView({ block: 'nearest' });
    }

    function render(filter) {
      const f = (filter || '').trim().toLowerCase();
      visible = options().filter((o) => !f || o.label.toLowerCase().includes(f));
      list.innerHTML = '';
      if (!visible.length) {
        const e = document.createElement('div');
        e.className = 'combobox-empty';
        e.textContent = L('cb.empty', 'No items found.');
        list.appendChild(e);
        active = -1;
        return;
      }
      const cur = realValue();
      visible.forEach((o, i) => {
        const el = document.createElement('div');
        el.className = 'combobox-item' + (o.value === cur ? ' selected' : '');
        el.setAttribute('role', 'option');
        el.dataset.value = o.value;
        el.innerHTML = '<span class="ci-label"></span>' + CHECK;
        el.querySelector('.ci-label').textContent = o.label;
        el.title = o.label;
        // mousedown 而非 click: 抢在 input 失焦前选取
        el.addEventListener('mousedown', (ev) => { ev.preventDefault(); choose(o.value); });
        el.addEventListener('mousemove', () => setActive(i, false));
        list.appendChild(el);
      });
      const sel = visible.findIndex((o) => o.value === cur);
      setActive(sel >= 0 ? sel : 0);
    }

    // ----- 真相 ← 皮肤 (用户选取) -------------------------------------------
    function choose(v) {
      VALUE_DESC.set.call(select, v);                  // 绕过劫持直写真值
      syncTrigger();
      select.dispatchEvent(new Event('change', { bubbles: true })); // 业务监听器触发
      close();
      trigger.focus();
    }

    // ----- 浮层定位/显隐 ----------------------------------------------------
    function place() {
      const r = trigger.getBoundingClientRect();
      const w = Math.max(r.width, 220);
      pop.style.width = w + 'px';
      pop.style.left = Math.max(8, Math.min(r.left, window.innerWidth - w - 8)) + 'px';
      const h = pop.offsetHeight;
      const below = window.innerHeight - r.bottom - 8;
      pop.style.top = (h <= below || r.top < h ? r.bottom + 4 : r.top - h - 4) + 'px';
    }
    function open() {
      if (openOne && openOne !== close) openOne();
      openOne = close;
      pop.classList.remove('hidden');
      trigger.setAttribute('aria-expanded', 'true');
      searchInput.value = '';
      render('');
      place();
      searchInput.focus();
    }
    function close() {
      pop.classList.add('hidden');
      trigger.setAttribute('aria-expanded', 'false');
      if (openOne === close) openOne = null;
    }

    // ----- 事件 -------------------------------------------------------------
    trigger.addEventListener('click', () => (pop.classList.contains('hidden') ? open() : close()));
    trigger.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowDown' || e.key === 'Enter' || e.key === ' ') { e.preventDefault(); open(); }
    });
    searchInput.addEventListener('input', () => render(searchInput.value));
    searchInput.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowDown') { e.preventDefault(); setActive(Math.min(active + 1, visible.length - 1)); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); setActive(Math.max(active - 1, 0)); }
      else if (e.key === 'Enter') { e.preventDefault(); if (visible[active]) choose(visible[active].value); }
      else if (e.key === 'Escape') { e.preventDefault(); close(); trigger.focus(); }
    });

    // ----- 三条同步线 -------------------------------------------------------
    Object.defineProperty(select, 'value', {
      configurable: true,
      get() { return VALUE_DESC.get.call(this); },
      set(v) { VALUE_DESC.set.call(this, v); syncTrigger(); if (openOne === close) render(searchInput.value); },
    });
    new MutationObserver(() => { syncTrigger(); if (openOne === close) render(searchInput.value); })
      .observe(select, { childList: true, subtree: true, characterData: true });

    syncTrigger(); // 首屏
  }

  function enhanceAll(root) {
    (root || document).querySelectorAll('select:not([data-cb-done])').forEach(enhance);
  }

  // 全局: 外部点击、页面滚动与缩放关闭。列表自身滚动保留浮层。
  document.addEventListener('mousedown', (e) => {
    const t = e.target;
    if (openOne && t instanceof Element && !t.closest('.combobox-pop') && !t.closest('.combobox-trigger')) openOne();
  });
  window.addEventListener('scroll', (e) => {
    if (e.target instanceof Element && e.target.closest('.combobox-pop')) return;
    if (openOne) openOne();
  }, true);
  window.addEventListener('resize', () => { if (openOne) openOne(); });

  window.Combobox = { enhance, enhanceAll };

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', () => enhanceAll());
  else enhanceAll();
})();
