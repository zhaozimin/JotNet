/*
 * [INPUT]: 键盘事件与 window.quickly.suspendHotkeys
 * [OUTPUT]: window.HotkeyRecorder 快捷键录制器
 * [POS]: Windows 设置和引导共用的录制器
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */
// ============================================================================
//  hotkey.js - 快捷键录制共享模块 (window.HotkeyRecorder)
//
//  被 onboarding 与 settings 复用, 单一真相源, 消除重复。忠实捕获物理修饰键
//  (⌘→Command / ⌃→Control, 不折叠), 并对保留键(撤销/复制等)给出冲突预警。
//  录制期间经 quickly.suspendHotkeys 暂停本程序的全局快捷键; Esc 或切走窗口即取消。
//  POS: 设置窗与引导共享基元, 经 keydown 事件转 Electron accelerator(engine/hotkey.rs 负责解析)。
//  [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
// ============================================================================
'use strict';
(function () {
  const IS_MAC = navigator.userAgent.includes('Mac');
  const RESERVED = ['Z', 'X', 'C', 'V', 'A', 'S', 'F', 'N', 'O', 'P', 'W', 'Q', 'T', 'R', 'H', 'M', 'G'];

  function mainKey(e) {
    const k = e.key;
    if (k === ' ') return 'Space';
    if (/^[a-z]$/i.test(k)) return k.toUpperCase();
    if (/^[0-9]$/.test(k)) return k;
    if (/^F([1-9]|1[0-9]|2[0-4])$/.test(k)) return k;
    const map = {
      ArrowUp: 'Up', ArrowDown: 'Down', ArrowLeft: 'Left', ArrowRight: 'Right',
      Enter: 'Return', Escape: 'Esc', Tab: 'Tab', Backspace: 'Backspace', Delete: 'Delete',
    };
    if (map[k]) return map[k];
    return k.length === 1 ? k.toUpperCase() : null;
  }

  // 键盘事件 -> Electron accelerator (忠实物理修饰键, 需至少一个)
  function toAccelerator(e) {
    const mods = [];
    if (e.metaKey) mods.push('Command');
    if (e.ctrlKey) mods.push('Control');
    if (e.altKey) mods.push('Alt');
    if (e.shiftKey) mods.push('Shift');
    const key = mainKey(e);
    if (!key || mods.length === 0) return null;
    return [...mods, key].join('+');
  }

  // accelerator -> 友好符号展示
  function prettyKeys(accel) {
    const sym = {
      Command: IS_MAC ? '⌘' : 'Win', CommandOrControl: IS_MAC ? '⌘' : 'Ctrl',
      Cmd: '⌘', Meta: '⌘', Control: IS_MAC ? '⌃' : 'Ctrl', Ctrl: IS_MAC ? '⌃' : 'Ctrl',
      Alt: IS_MAC ? '⌥' : 'Alt', Option: '⌥', Shift: '⇧',
    };
    return (accel || '').split('+').map((p) => sym[p] || p).join(' ');
  }

  // 保留键冲突预警
  function conflictHint(accel) {
    const parts = (accel || '').split('+');
    const key = parts[parts.length - 1];
    const mods = parts.slice(0, -1);
    const single = mods.length === 1 && ['Command', 'Control', 'CommandOrControl'].includes(mods[0]);
    if (single && RESERVED.includes(key)) {
      return tr('hk.conflict', { keys: prettyKeys(accel) });
    }
    return '';
  }

  // i18n 取串助手: I18N 已先于本模块加载, 缺失时回落 key(防御性)
  function tr(key, params) {
    return window.I18N ? window.I18N.t(key, params) : key;
  }

  // 录制期间暂停本程序的全局快捷键: 否则按下已被占用的组合会直接呼出捕获窗, 录不进来
  function suspendGlobal(on) {
    const q = window.quickly;
    if (q && q.suspendHotkeys) q.suspendHotkeys(on);
  }

  // 把一个"录制"按钮接到显示/提示元素; 录到有效组合即回调 onSet(accel)
  // Esc 或切走窗口 = 取消录制, 原快捷键不变, 全局快捷键立即恢复
  function attach({ btn, display, hint, onSet }) {
    let recording = false;
    const stop = () => {
      recording = false;
      display.classList.remove('recording');
      btn.textContent = tr('hk.reRecord');
      suspendGlobal(false);
    };
    btn.addEventListener('click', () => {
      recording = true;
      btn.textContent = tr('hk.recording');
      display.classList.add('recording');
      if (hint) hint.textContent = tr('hk.recordingHint');
      suspendGlobal(true);
    });
    window.addEventListener('keydown', (e) => {
      if (!recording) return;
      e.preventDefault();
      if (e.key === 'Escape' && !e.ctrlKey && !e.altKey && !e.shiftKey && !e.metaKey) {
        stop();
        if (hint) hint.textContent = '';
        return;
      }
      if (['Meta', 'Control', 'Shift', 'Alt', 'CapsLock'].includes(e.key)) return;
      const accel = toAccelerator(e);
      if (!accel) {
        if (hint) hint.textContent = tr('hk.needMod');
        return;
      }
      display.textContent = prettyKeys(accel);
      if (hint) hint.textContent = conflictHint(accel) || tr('hk.set');
      stop();
      onSet(accel);
    });
    window.addEventListener('blur', () => { if (recording) stop(); });
  }

  window.HotkeyRecorder = { toAccelerator, prettyKeys, conflictHint, attach, IS_MAC };
})();
