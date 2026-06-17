/**
 * [INPUT]: 无外部依赖, 纯类型 + 常量 + 纯函数
 * [OUTPUT]: 对外提供 Language / Locale 类型, LOCALES, resolveLocale(), PRODUCT_NAME, 主进程字典 M 与 tMain()
 * [POS]: shared 的语言真相源, 被 main(托盘/通知/对话框) / core(config-store 归一) / test 消费; 渲染层字典另置 renderer/i18n.js
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

// ============================================================================
//  i18n - 语言契约与解析
//
//  设计哲学: "跟随系统"不是一种特殊语言, 而是"延迟到运行时再解析的语言"。
//  resolveLocale 把 'system' 与显式 locale 坍缩为同一出口 —— 调用方永远只
//  拿到一个具体 Locale, 不再有 if(system) 分支。特殊情况就此消失。
//
//  主进程只需极少文案(托盘/通知/对话框), 故字典 M 留在此处随 TS 编译;
//  渲染层文案量大且不经 tsc, 独立置于 renderer/i18n.js(自带同名 locale 体系)。
// ============================================================================

/** 实际渲染用的具体语言 (5 种): 简中 / 繁中 / 英 / 日 / 韩 */
export type Locale = 'zh-Hans' | 'zh-Hant' | 'en' | 'ja' | 'ko';

/** 用户可选语言: 具体 locale 或"跟随系统"(运行时再解析) */
export type Language = 'system' | Locale;

/** 全部具体 locale, 顺序即设置页下拉展示顺序 */
export const LOCALES: readonly Locale[] = ['zh-Hans', 'zh-Hant', 'en', 'ja', 'ko'];

/** 未知系统语言时的兜底: 英文是最安全的国际默认 */
const FALLBACK: Locale = 'en';

/**
 * 把 (用户选择, 系统语言) 解析为一个具体 Locale —— 单一出口, 无特殊分支。
 *  - 显式选择: 合法则用, 非法回落英文
 *  - 跟随系统: 按系统 BCP-47 前缀归类(zh 再分简繁), 无匹配回落英文
 */
export function resolveLocale(language: Language, systemLocale: string): Locale {
  if (language !== 'system') {
    return (LOCALES as readonly string[]).includes(language) ? language : FALLBACK;
  }
  const s = (systemLocale || '').toLowerCase();
  if (s.startsWith('zh')) return /hant|tw|hk|mo/.test(s) ? 'zh-Hant' : 'zh-Hans';
  if (s.startsWith('ja')) return 'ja';
  if (s.startsWith('ko')) return 'ko';
  if (s.startsWith('en')) return 'en';
  return FALLBACK;
}

/** 把任意输入收敛为合法 Language(供 config-store 归一) */
export function normalizeLanguage(v: unknown): Language {
  if (v === 'system') return 'system';
  return (LOCALES as readonly string[]).includes(v as string) ? (v as Locale) : 'system';
}

// ----------------------------------------------------------------------------
//  产品名: 仅中文改名"兜网"(简/繁), 其余维持英文品牌 "Quickly for Obsidian"
// ----------------------------------------------------------------------------
export const PRODUCT_NAME: Record<Locale, string> = {
  'zh-Hans': '兜网',
  'zh-Hant': '兜網',
  en: 'Quickly for Obsidian',
  ja: 'Quickly for Obsidian',
  ko: 'Quickly for Obsidian',
};

// ----------------------------------------------------------------------------
//  主进程字典: 托盘菜单 / 系统通知 / 出厂 profile 名
//  占位符 {key} 由 tMain 的 params 替换。
// ----------------------------------------------------------------------------
type MainStrings = {
  'tray.capture': string; 'tray.settings': string; 'tray.quit': string;
  'profile.default': string; 'profile.new': string;
  'notify.saved.title': string; 'notify.writeFail.title': string;
  'notify.shortcutFail.title': string; 'notify.shortcutFail.body': string;
  'notify.done.title': string; 'notify.done.body': string; 'notify.done.bodyNoKey': string;
};

export const M: Record<Locale, MainStrings> = {
  'zh-Hans': {
    'tray.capture': '快速捕获', 'tray.settings': '设置…', 'tray.quit': '退出',
    'profile.default': '快速捕获', 'profile.new': '新捕获',
    'notify.saved.title': '已记录', 'notify.writeFail.title': '写入失败',
    'notify.shortcutFail.title': '部分快捷键未生效', 'notify.shortcutFail.body': '可能被占用：{keys}',
    'notify.done.title': '设置完成 🎉', 'notify.done.body': '按下 {key} 随时记录灵感', 'notify.done.bodyNoKey': '可在托盘菜单中开始捕获',
  },
  'zh-Hant': {
    'tray.capture': '快速捕獲', 'tray.settings': '設定…', 'tray.quit': '結束',
    'profile.default': '快速捕獲', 'profile.new': '新捕獲',
    'notify.saved.title': '已記錄', 'notify.writeFail.title': '寫入失敗',
    'notify.shortcutFail.title': '部分快捷鍵未生效', 'notify.shortcutFail.body': '可能被佔用：{keys}',
    'notify.done.title': '設定完成 🎉', 'notify.done.body': '按下 {key} 隨時記錄靈感', 'notify.done.bodyNoKey': '可在選單列選單中開始捕獲',
  },
  en: {
    'tray.capture': 'Quick Capture', 'tray.settings': 'Settings…', 'tray.quit': 'Quit',
    'profile.default': 'Quick Capture', 'profile.new': 'New Capture',
    'notify.saved.title': 'Saved', 'notify.writeFail.title': 'Write failed',
    'notify.shortcutFail.title': 'Some hotkeys inactive', 'notify.shortcutFail.body': 'Possibly in use: {keys}',
    'notify.done.title': 'All set 🎉', 'notify.done.body': 'Press {key} anytime to capture an idea', 'notify.done.bodyNoKey': 'Start capturing from the tray menu',
  },
  ja: {
    'tray.capture': 'クイックキャプチャ', 'tray.settings': '設定…', 'tray.quit': '終了',
    'profile.default': 'クイックキャプチャ', 'profile.new': '新規キャプチャ',
    'notify.saved.title': '記録しました', 'notify.writeFail.title': '書き込み失敗',
    'notify.shortcutFail.title': '一部のホットキーが無効', 'notify.shortcutFail.body': '使用中の可能性：{keys}',
    'notify.done.title': '設定完了 🎉', 'notify.done.body': '{key} でいつでもアイデアを記録', 'notify.done.bodyNoKey': 'トレイメニューからキャプチャを開始',
  },
  ko: {
    'tray.capture': '빠른 캡처', 'tray.settings': '설정…', 'tray.quit': '종료',
    'profile.default': '빠른 캡처', 'profile.new': '새 캡처',
    'notify.saved.title': '기록됨', 'notify.writeFail.title': '쓰기 실패',
    'notify.shortcutFail.title': '일부 단축키 미작동', 'notify.shortcutFail.body': '사용 중일 수 있음: {keys}',
    'notify.done.title': '설정 완료 🎉', 'notify.done.body': '{key} 를 눌러 언제든 아이디어 기록', 'notify.done.bodyNoKey': '트레이 메뉴에서 캡처 시작',
  },
};

/** 取主进程文案并替换 {key} 占位符; 缺键回落英文, 再回落 key 本身 */
export function tMain(locale: Locale, key: keyof MainStrings, params?: Record<string, string>): string {
  const s = (M[locale] && M[locale][key]) ?? M.en[key] ?? String(key);
  return params ? s.replace(/\{(\w+)\}/g, (_, k) => params[k] ?? '') : s;
}
