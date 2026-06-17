// ============================================================================
//  quick-input.js - 捕获弹窗交互
//
//  键盘契约: Enter 保存 / Shift+Enter 换行 / Esc 取消。
//  保存成功后清空输入(主进程负责隐藏窗口)。每次呼出由 onProfile 刷新标题与清空。
//  文案先经 I18N.init 按 locale 注入, 再绑定交互(profile 名缺省回落本地化默认名)。
//  POS: renderer 捕获界面逻辑, 经 window.quickly 与主进程通信。
//  [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
// ============================================================================
'use strict';

const input = document.getElementById('input');
const profileEl = document.getElementById('profile');

// 主进程每次呼出推送当前 profile: 刷新标题 + 清空 + 聚焦
window.quickly.onProfile((info) => {
  profileEl.textContent = (info && info.name) || window.I18N.t('quick.defaultName');
  input.value = '';
  input.focus();
});

input.addEventListener('keydown', (e) => {
  if (e.key === 'Escape') {
    e.preventDefault();
    window.quickly.cancel();
    return;
  }
  if (e.key === 'Enter' && !e.shiftKey) {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) {
      window.quickly.cancel();
      return;
    }
    // 仅写入成功才清空; 失败时保留文字, 避免用户灵感丢失
    window.quickly.submit(text).then((r) => { if (r && r.ok) input.value = ''; });
  }
});

// 窗口获得焦点时确保光标落在输入框
window.addEventListener('focus', () => input.focus());

// 先按 locale 注入静态文案, 再聚焦; profile 名由主进程推送时回落本地化默认名
window.I18N.init().then(() => {
  if (!profileEl.textContent.trim()) profileEl.textContent = window.I18N.t('quick.defaultName');
  input.focus();
});
