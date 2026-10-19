//! [INPUT]: 依赖 windows-sys 的 WindowsAndMessaging / Gdi / HiDpi
//! [OUTPUT]: 对外提供 wide / from_wide / from_wide_ptr / copy_into / window_text / set_text / send / dpi_of / scale / message_font / Font / loword / signed_xy / rgb
//! [POS]: win 层的公共基元。所有 UTF-16 转换、DPI 换算、字体创建都走这里, 其余文件不重复造轮子
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use std::ffi::c_void;

use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{CreateFontIndirectW, DeleteObject, FW_SEMIBOLD, HFONT, LOGFONTW};
use windows_sys::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow, SystemParametersInfoForDpi};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowTextLengthW, GetWindowTextW, NONCLIENTMETRICSW, SPI_GETNONCLIENTMETRICS, SendMessageW, SetWindowTextW,
};

// ============================================================================
//  util - UTF-16 / DPI / 字体
//
//  Win32 只认以 0 结尾的 UTF-16, Rust 只认 UTF-8: 两者在这里一次性转换。
//  布局一律以 96 DPI 的"逻辑像素"书写, 落到屏幕前经 scale 换算成物理像素。
// ============================================================================

/// &str → 以 0 结尾的 UTF-16
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// UTF-16 缓冲区(可含结尾 0) → String
pub fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// 把 &str 写进定长 UTF-16 数组(超长截断, 始终保留结尾 0)
pub fn copy_into(dst: &mut [u16], s: &str) {
    let cap = dst.len().saturating_sub(1);
    let mut n = 0;
    for (slot, c) in dst.iter_mut().zip(s.encode_utf16()).take(cap) {
        *slot = c;
        n += 1;
    }
    dst[n] = 0;
}

/// 以 0 结尾的 UTF-16 指针 → String, 最多读 max 个字符(不越过结尾 0)
///
/// # Safety
/// p 必须为空, 或指向一段以 0 结尾、或至少 max 个字符长的有效内存
pub unsafe fn from_wide_ptr(p: *const u16, max: usize) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut n = 0;
    while n < max && unsafe { *p.add(n) } != 0 {
        n += 1;
    }
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p, n) })
}

pub fn window_text(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; len as usize + 1];
        let got = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        String::from_utf16_lossy(&buf[..got.max(0) as usize])
    }
}

pub fn set_text(hwnd: HWND, s: &str) {
    let w = wide(s);
    unsafe { SetWindowTextW(hwnd, w.as_ptr()) };
}

pub fn send(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe { SendMessageW(hwnd, msg, wparam, lparam) }
}

pub fn loword(v: usize) -> u32 {
    (v & 0xFFFF) as u32
}

/// 从 WPARAM/LPARAM 低高字中取有符号坐标(多显示器下可能为负)
pub fn signed_xy(v: usize) -> (i32, i32) {
    ((v & 0xFFFF) as u16 as i16 as i32, ((v >> 16) & 0xFFFF) as u16 as i16 as i32)
}

pub const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

/// 窗口所在显示器的 DPI; 窗口尚未创建时取系统 DPI
pub fn dpi_of(hwnd: HWND) -> u32 {
    let d = if hwnd.is_null() { 0 } else { unsafe { GetDpiForWindow(hwnd) } };
    if d == 0 { unsafe { GetDpiForSystem() } } else { d }
}

/// 逻辑像素(96 DPI) → 物理像素
pub fn scale(px: i32, dpi: u32) -> i32 {
    (px * dpi as i32 + 48) / 96
}

/// 拥有所有权的 HFONT, 离开作用域即释放
pub struct Font(pub HFONT);

impl Drop for Font {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { DeleteObject(self.0) };
        }
    }
}

/// 系统消息字体(中文系统为微软雅黑 UI, 英文系统为 Segoe UI), 按逻辑字号与粗细重建
pub fn message_font(dpi: u32, px: i32, semibold: bool) -> Font {
    unsafe {
        let mut ncm: NONCLIENTMETRICSW = std::mem::zeroed();
        ncm.cbSize = size_of::<NONCLIENTMETRICSW>() as u32;
        SystemParametersInfoForDpi(SPI_GETNONCLIENTMETRICS, ncm.cbSize, &mut ncm as *mut _ as *mut c_void, 0, dpi);
        let mut lf: LOGFONTW = ncm.lfMessageFont;
        lf.lfHeight = -scale(px, dpi);
        if semibold {
            lf.lfWeight = FW_SEMIBOLD as i32;
        }
        Font(CreateFontIndirectW(&lf))
    }
}
