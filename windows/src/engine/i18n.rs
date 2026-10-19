//! [INPUT]: 依赖 serde 的 Serialize, serde_json 的 Value
//! [OUTPUT]: 对外提供 Locale / Language / resolve_locale / Strings / strings(locale) / fill(template, params)
//! [POS]: engine 的多语言真相源 = v8 shared/i18n.ts 的移植: locale 解析 + 原生界面(托盘菜单/气泡/捕获窗)文案;
//!        网页界面(设置窗/引导)的文案在 web/i18n.js, 两本字典共用同一套 locale 代码, 沿用 v8 的双字典结构
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use serde::{Serialize, Serializer};
use serde_json::Value;

// ============================================================================
//  i18n - 语言契约与解析
//
//  "跟随系统"不是一种特殊语言, 而是"延迟到运行时再解析的语言"。resolve_locale
//  把 System 与显式 locale 收敛为同一出口, 调用方永远只拿到一个具体 Locale。
//  字典: 每种语言一个 Strings 常量, 缺一个字段即编译失败, 杜绝漏译。
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    ZhHans,
    ZhHant,
    En,
    Ja,
    Ko,
}

impl Locale {
    pub const ALL: [Locale; 5] = [Locale::ZhHans, Locale::ZhHant, Locale::En, Locale::Ja, Locale::Ko];

    pub fn code(self) -> &'static str {
        match self {
            Locale::ZhHans => "zh-Hans",
            Locale::ZhHant => "zh-Hant",
            Locale::En => "en",
            Locale::Ja => "ja",
            Locale::Ko => "ko",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.code() == s)
    }
}

/// 用户可选语言: 跟随系统(默认) 或某个具体 locale
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    System,
    Fixed(Locale),
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Language::System => "system",
            Language::Fixed(l) => l.code(),
        }
    }

    /// 任意 JSON 值收敛为合法 Language, 非法一律回落 System
    pub fn normalize(v: Option<&Value>) -> Language {
        v.and_then(Value::as_str).and_then(Locale::parse).map(Language::Fixed).unwrap_or(Language::System)
    }
}

impl Serialize for Language {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.code())
    }
}

/// (用户选择, 系统 BCP-47 语言) → 具体 Locale。中文再按简繁分流, 无匹配回落英文
pub fn resolve_locale(language: Language, system: &str) -> Locale {
    if let Language::Fixed(l) = language {
        return l;
    }
    let s = system.to_ascii_lowercase();
    if s.starts_with("zh") {
        let hant = ["hant", "tw", "hk", "mo"].iter().any(|k| s.contains(k));
        return if hant { Locale::ZhHant } else { Locale::ZhHans };
    }
    if s.starts_with("ja") {
        return Locale::Ja;
    }
    if s.starts_with("ko") {
        return Locale::Ko;
    }
    Locale::En
}

/// 替换模板中的 {key} 占位符; 不认识的占位符原样保留
pub fn fill(template: &str, params: &[(&str, &str)]) -> String {
    params.iter().fold(template.to_string(), |acc, (k, v)| acc.replace(&format!("{{{k}}}"), v))
}

pub fn strings(locale: Locale) -> &'static Strings {
    match locale {
        Locale::ZhHans => &ZH_HANS,
        Locale::ZhHant => &ZH_HANT,
        Locale::En => &EN,
        Locale::Ja => &JA,
        Locale::Ko => &KO,
    }
}

// ============================================================================
//  字典 - 文案沿用 v8 shared/i18n.ts 的主进程字典; 原生外壳新增的条目在此补齐五语
// ============================================================================

pub struct Strings {
    /// 产品名: 中文版「兜网/兜網」, 其余用英文品牌 JotNet
    pub product: &'static str,

    // ---- 托盘右键菜单 ----
    pub menu_capture: &'static str,
    pub menu_settings: &'static str,
    pub menu_course: &'static str,
    pub menu_homepage: &'static str,
    pub menu_github: &'static str,
    pub menu_quit: &'static str,

    // ---- 托盘气泡 ----
    pub notify_saved: &'static str,
    pub notify_write_fail: &'static str,
    pub notify_hotkey_fail: &'static str,
    /// 含 {keys}
    pub notify_hotkey_fail_body: &'static str,
    pub notify_need_vault: &'static str,
    pub notify_need_vault_body: &'static str,
    pub notify_done: &'static str,
    /// 含 {key}
    pub notify_done_body: &'static str,
    pub notify_done_body_no_key: &'static str,
    /// 缺少 WebView2 运行时(设置窗与引导需要它, 捕获不受影响)
    pub webview_missing: &'static str,

    // ---- 捕获窗 ----
    pub quick_hint: &'static str,
    pub quick_placeholder: &'static str,

    // ---- profile 出厂名 ----
    pub profile_default: &'static str,
    /// 含 {n}
    pub profile_new: &'static str,
}

pub static ZH_HANS: Strings = Strings {
    product: "兜网",
    menu_capture: "快速捕获",
    menu_settings: "设置…",
    menu_course: "Obsidian 基础学习公开课",
    menu_homepage: "个人主页",
    menu_github: "GitHub",
    menu_quit: "退出",
    notify_saved: "已记录",
    notify_write_fail: "写入失败",
    notify_hotkey_fail: "部分快捷键未生效",
    notify_hotkey_fail_body: "可能被占用：{keys}",
    notify_need_vault: "还没有绑定笔记库",
    notify_need_vault_body: "请在设置中选择要写入的 Obsidian 笔记库",
    notify_done: "设置完成 🎉",
    notify_done_body: "按下 {key} 随时记录灵感",
    notify_done_body_no_key: "可在托盘菜单中开始捕获",
    webview_missing: "设置界面需要微软 WebView2 运行时，已为你打开下载页。安装后再打开设置即可；快捷键记录不受影响。",
    quick_hint: "Enter 保存 · Shift+Enter 换行 · Esc 取消",
    quick_placeholder: "记下此刻的想法…",
    profile_default: "快速捕获",
    profile_new: "新捕获 {n}",
};

pub static ZH_HANT: Strings = Strings {
    product: "兜網",
    menu_capture: "快速捕獲",
    menu_settings: "設定…",
    menu_course: "Obsidian 基礎學習公開課",
    menu_homepage: "個人首頁",
    menu_github: "GitHub",
    menu_quit: "結束",
    notify_saved: "已記錄",
    notify_write_fail: "寫入失敗",
    notify_hotkey_fail: "部分快捷鍵未生效",
    notify_hotkey_fail_body: "可能被佔用：{keys}",
    notify_need_vault: "尚未綁定筆記庫",
    notify_need_vault_body: "請在設定中選擇要寫入的 Obsidian 筆記庫",
    notify_done: "設定完成 🎉",
    notify_done_body: "按下 {key} 隨時記錄靈感",
    notify_done_body_no_key: "可在選單列選單中開始捕獲",
    webview_missing: "設定介面需要微軟 WebView2 執行階段，已為你開啟下載頁。安裝後再開啟設定即可；快捷鍵記錄不受影響。",
    quick_hint: "Enter 儲存 · Shift+Enter 換行 · Esc 取消",
    quick_placeholder: "記下此刻的想法…",
    profile_default: "快速捕獲",
    profile_new: "新捕獲 {n}",
};

pub static EN: Strings = Strings {
    product: "JotNet",
    menu_capture: "Quick Capture",
    menu_settings: "Settings…",
    menu_course: "Obsidian Basics: Free Public Course",
    menu_homepage: "Homepage",
    menu_github: "GitHub",
    menu_quit: "Quit",
    notify_saved: "Saved",
    notify_write_fail: "Write failed",
    notify_hotkey_fail: "Some hotkeys inactive",
    notify_hotkey_fail_body: "Possibly in use: {keys}",
    notify_need_vault: "No vault selected yet",
    notify_need_vault_body: "Choose the Obsidian vault to write into in Settings",
    notify_done: "All set 🎉",
    notify_done_body: "Press {key} anytime to capture an idea",
    notify_done_body_no_key: "Start capturing from the tray menu",
    webview_missing: "Settings need the Microsoft WebView2 Runtime. The download page is now open; install it and open Settings again. Hotkey capture keeps working.",
    quick_hint: "Enter to save · Shift+Enter newline · Esc cancel",
    quick_placeholder: "Capture what’s on your mind…",
    profile_default: "Quick Capture",
    profile_new: "New Capture {n}",
};

pub static JA: Strings = Strings {
    product: "JotNet",
    menu_capture: "クイックキャプチャ",
    menu_settings: "設定…",
    menu_course: "Obsidian 基礎学習 公開講座",
    menu_homepage: "ホームページ",
    menu_github: "GitHub",
    menu_quit: "終了",
    notify_saved: "記録しました",
    notify_write_fail: "書き込み失敗",
    notify_hotkey_fail: "一部のホットキーが無効",
    notify_hotkey_fail_body: "使用中の可能性：{keys}",
    notify_need_vault: "保管庫がまだ選択されていません",
    notify_need_vault_body: "設定で書き込み先の Obsidian 保管庫を選択してください",
    notify_done: "設定完了 🎉",
    notify_done_body: "{key} でいつでもアイデアを記録",
    notify_done_body_no_key: "トレイメニューからキャプチャを開始",
    webview_missing: "設定画面には Microsoft WebView2 ランタイムが必要です。ダウンロードページを開きました。インストール後にもう一度設定を開いてください。ホットキーでの記録はそのまま使えます。",
    quick_hint: "Enter で保存 · Shift+Enter で改行 · Esc でキャンセル",
    quick_placeholder: "今の思いつきを書き留める…",
    profile_default: "クイックキャプチャ",
    profile_new: "新規キャプチャ {n}",
};

pub static KO: Strings = Strings {
    product: "JotNet",
    menu_capture: "빠른 캡처",
    menu_settings: "설정…",
    menu_course: "Obsidian 기초 학습 공개 강좌",
    menu_homepage: "홈페이지",
    menu_github: "GitHub",
    menu_quit: "종료",
    notify_saved: "기록됨",
    notify_write_fail: "쓰기 실패",
    notify_hotkey_fail: "일부 단축키 미작동",
    notify_hotkey_fail_body: "사용 중일 수 있음: {keys}",
    notify_need_vault: "아직 보관소를 선택하지 않았습니다",
    notify_need_vault_body: "설정에서 기록할 Obsidian 보관소를 선택하세요",
    notify_done: "설정 완료 🎉",
    notify_done_body: "{key} 를 눌러 언제든 아이디어 기록",
    notify_done_body_no_key: "트레이 메뉴에서 캡처 시작",
    webview_missing: "설정 화면에는 Microsoft WebView2 런타임이 필요합니다. 다운로드 페이지를 열었습니다. 설치한 뒤 설정을 다시 여세요. 단축키 기록은 그대로 사용할 수 있습니다.",
    quick_hint: "Enter 저장 · Shift+Enter 줄바꿈 · Esc 취소",
    quick_placeholder: "지금 떠오른 생각을 적어보세요…",
    profile_default: "빠른 캡처",
    profile_new: "새 캡처 {n}",
};
