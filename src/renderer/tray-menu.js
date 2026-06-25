// ============================================================================
//  tray-menu.js - 托盘菜单交互
//  先 I18N.init 注入文案 → 量出面板真实高度回传主进程精确定高 → 绑定动作。
//  一切动作经 window.quickly 走主进程: 课程/主页/GitHub 外链、快速捕获、设置、退出。
//  Esc 关闭(经主进程 hideTrayMenu); 失焦自动隐由主进程 blur 处理。
//  POS: renderer 的托盘菜单逻辑, 仅通过 window.quickly 与主进程通信, 零 node。
//  [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
// ============================================================================
(function () {
  const Q = window.quickly || {};

  function bind(id, fn) {
    const el = document.getElementById(id);
    if (el) el.addEventListener('click', fn);
  }

  // 面板内容高度回传 → 主进程 setContentSize, 杜绝跨语言文案撑高后被裁切
  function reportHeight() {
    const panel = document.querySelector('.traymenu');
    if (panel && Q.trayResize) Q.trayResize(Math.ceil(panel.getBoundingClientRect().height));
  }

  function wire() {
    bind('adCourse', () => Q.openAd && Q.openAd());
    bind('linkHome', () => Q.openHomepage && Q.openHomepage());
    bind('linkGithub', () => Q.openGithub && Q.openGithub());
    bind('btnCapture', () => Q.trayCapture && Q.trayCapture());
    bind('btnSettings', () => Q.traySettings && Q.traySettings());
    bind('btnQuit', () => Q.trayQuit && Q.trayQuit());
    window.addEventListener('keydown', (e) => { if (e.key === 'Escape') Q.trayClose && Q.trayClose(); });
  }

  function start() {
    wire();
    const ready = window.I18N ? window.I18N.init() : Promise.resolve();
    ready.then(reportHeight).catch(reportHeight);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', start);
  } else {
    start();
  }
})();
