//! [INPUT]: 依赖 windows-sys 的 Gdi / WindowsAndMessaging / HiDpi, ../engine/shapes 的 render_preset, ./sys 的 taskbar_dark
//! [OUTPUT]: 对外提供 Icon(拥有所有权的 HICON) / tray_icon(preset, dpi) / logo_icon(px) / app_icon(px)
//! [POS]: win 层的图标工厂: 托盘图标与捕获窗 logo 由 engine 光栅化后在此包成 HICON; 应用图标从 exe 资源加载
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use std::ffi::c_void;

use windows_sys::Win32::Graphics::Gdi::{BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS, DeleteObject};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetSystemMetricsForDpi;
use windows_sys::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, DestroyIcon, HICON, ICONINFO, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW, SM_CXSMICON};

use super::sys::taskbar_dark;
use crate::engine::config::TrayPreset;
use crate::engine::shapes::render_preset;

/// 拥有所有权的 HICON; 应用图标资源由系统管理, 不销毁
pub struct Icon {
    pub handle: HICON,
    owned: bool,
}

impl Drop for Icon {
    fn drop(&mut self) {
        if self.owned && !self.handle.is_null() {
            unsafe { DestroyIcon(self.handle) };
        }
    }
}

/// 托盘图标: 按 DPI 取小图标边长精确光栅化(16/20/24/32 px), 单色预设跟随任务栏深浅
pub fn tray_icon(preset: TrayPreset, dpi: u32) -> Icon {
    let size = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, dpi) }.max(16) as u32;
    let mono = if taskbar_dark() { [255, 255, 255] } else { [0, 0, 0] };
    from_bgra(&render_preset(preset, size, mono), size)
}

/// 捕获窗标题栏的金星 logo
pub fn logo_icon(px: u32) -> Icon {
    from_bgra(&render_preset(TrayPreset::Star, px, [0, 0, 0]), px)
}

/// exe 资源里的应用图标(ID 1), 系统按尺寸挑选最接近的一帧
pub fn app_icon(px: i32) -> Icon {
    let handle = unsafe { LoadImageW(GetModuleHandleW(std::ptr::null()), 1 as _, IMAGE_ICON, px, px, LR_DEFAULTCOLOR) };
    Icon { handle: handle as HICON, owned: true }
}

/// 32 位 BGRA(非预乘 alpha) → HICON。遮罩位图全 0, 透明度完全由 alpha 通道决定
fn from_bgra(bgra: &[u8], size: u32) -> Icon {
    unsafe {
        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size as i32,
            biHeight: -(size as i32), // 负高度 = 自上而下
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let color = CreateDIBSection(std::ptr::null_mut(), &bmi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if color.is_null() || bits.is_null() {
            return Icon { handle: std::ptr::null_mut(), owned: false };
        }
        std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, bgra.len());
        let mask_bits = vec![0u8; (size.div_ceil(16) * 2 * size) as usize];
        let mask = CreateBitmap(size as i32, size as i32, 1, 1, mask_bits.as_ptr() as *const c_void);
        let info = ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
        let handle = CreateIconIndirect(&info);
        DeleteObject(color);
        DeleteObject(mask);
        Icon { handle, owned: true }
    }
}
