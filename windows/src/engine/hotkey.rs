//! [INPUT]: 无外部依赖(修饰键与虚拟键码按 Win32 取值自持, 故能在 Mac 上测试)
//! [OUTPUT]: 对外提供 Hotkey { mods, vk } / parse_accelerator / to_accelerator / display / display_accelerator, 及 MOD_* 常量
//! [POS]: engine 的快捷键翻译层: 配置里存 Electron accelerator 字符串(与 Mac 版通用), win 层用 RegisterHotKey 需要的 (修饰键, 虚拟键码)
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

// ============================================================================
//  hotkey - accelerator 字符串 ↔ Win32 热键
//
//  配置格式沿用 v8: "CommandOrControl+Shift+I"。在 Windows 上 CommandOrControl = Ctrl,
//  Super/Meta/Command = Win 键。写回时 Ctrl 统一写成 CommandOrControl, Mac 版读到同一份配置
//  会映射为 ⌘, 语义一致。键名表只维护一份, 解析与输出共用。
// ============================================================================

pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_WIN: u32 = 0x0008;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hotkey {
    /// MOD_* 位组合
    pub mods: u32,
    /// Win32 虚拟键码
    pub vk: u16,
}

/// (accelerator 键名, 虚拟键码); 第一个名字是输出时采用的规范名
const NAMED_KEYS: &[(&str, u16)] = &[
    ("Space", 0x20),
    ("Tab", 0x09),
    ("Backspace", 0x08),
    ("Delete", 0x2E),
    ("Insert", 0x2D),
    ("Enter", 0x0D),
    ("Return", 0x0D),
    ("Escape", 0x1B),
    ("Esc", 0x1B),
    ("Up", 0x26),
    ("Down", 0x28),
    ("Left", 0x25),
    ("Right", 0x27),
    ("Home", 0x24),
    ("End", 0x23),
    ("PageUp", 0x21),
    ("PageDown", 0x22),
    ("PrintScreen", 0x2C),
    ("numdec", 0x6E),
    ("numadd", 0x6B),
    ("numsub", 0x6D),
    ("nummult", 0x6A),
    ("numdiv", 0x6F),
    (";", 0xBA),
    ("=", 0xBB),
    ("Plus", 0xBB),
    (",", 0xBC),
    ("-", 0xBD),
    (".", 0xBE),
    ("/", 0xBF),
    ("`", 0xC0),
    ("[", 0xDB),
    ("\\", 0xDC),
    ("]", 0xDD),
    ("'", 0xDE),
];

/// "CommandOrControl+Shift+I" → Hotkey; 无主键、未知键名或缺修饰键时返回 None
pub fn parse_accelerator(accel: &str) -> Option<Hotkey> {
    let parts: Vec<&str> = accel.split('+').map(str::trim).collect();
    // "Ctrl++" 这种以 + 为主键的写法: split 后末尾是两个空串
    let (mod_parts, key) = if accel.trim_end().ends_with("++") {
        (&parts[..parts.len() - 2], "Plus")
    } else {
        let (key, mods) = parts.split_last()?;
        (mods, *key)
    };
    let mut mods = 0;
    for m in mod_parts {
        mods |= match m.to_ascii_lowercase().as_str() {
            "commandorcontrol" | "cmdorctrl" | "control" | "ctrl" => MOD_CONTROL,
            "alt" | "option" | "altgr" => MOD_ALT,
            "shift" => MOD_SHIFT,
            "super" | "meta" | "command" | "cmd" => MOD_WIN,
            _ => return None,
        };
    }
    let vk = key_to_vk(key)?;
    (mods != 0).then_some(Hotkey { mods, vk })
}

/// Hotkey → accelerator 字符串(写入配置用)
pub fn to_accelerator(hk: Hotkey) -> String {
    join_parts(hk, ["CommandOrControl", "Alt", "Shift", "Super"])
}

/// Hotkey → 给人看的文字, 如 "Ctrl+Shift+I"
pub fn display(hk: Hotkey) -> String {
    join_parts(hk, ["Ctrl", "Alt", "Shift", "Win"])
}

/// accelerator 字符串 → 给人看的文字; 解析失败原样返回
pub fn display_accelerator(accel: &str) -> String {
    parse_accelerator(accel).map(display).unwrap_or_else(|| accel.to_string())
}

fn join_parts(hk: Hotkey, names: [&str; 4]) -> String {
    let flags = [MOD_CONTROL, MOD_ALT, MOD_SHIFT, MOD_WIN];
    let mut out: Vec<String> = flags.iter().zip(names).filter(|(f, _)| hk.mods & **f != 0).map(|(_, n)| n.to_string()).collect();
    out.push(vk_to_key(hk.vk));
    out.join("+")
}

fn key_to_vk(key: &str) -> Option<u16> {
    let upper = key.to_ascii_uppercase();
    let b = upper.as_bytes();
    if b.len() == 1 && (b[0].is_ascii_uppercase() || b[0].is_ascii_digit()) {
        return Some(u16::from(b[0]));
    }
    if let Some(n) = upper.strip_prefix('F').and_then(|n| n.parse::<u16>().ok()).filter(|n| (1..=24).contains(n)) {
        return Some(0x70 + n - 1);
    }
    if let Some(n) = key.strip_prefix("num").and_then(|n| n.parse::<u16>().ok()).filter(|n| *n <= 9) {
        return Some(0x60 + n);
    }
    NAMED_KEYS.iter().find(|(name, _)| name.eq_ignore_ascii_case(key)).map(|(_, vk)| *vk)
}

fn vk_to_key(vk: u16) -> String {
    match vk {
        0x30..=0x39 | 0x41..=0x5A => char::from(vk as u8).to_string(),
        0x70..=0x87 => format!("F{}", vk - 0x70 + 1),
        0x60..=0x69 => format!("num{}", vk - 0x60),
        _ => NAMED_KEYS.iter().find(|(_, v)| *v == vk).map(|(n, _)| n.to_string()).unwrap_or_else(|| format!("0x{vk:02X}")),
    }
}
