//! [INPUT]: 依赖 windows 的 LoadLibraryW/GetProcAddress, webview2-com 的环境回调类型, res/WebView2Loader.dll(编译期内嵌)
//! [OUTPUT]: 对外提供 ensure(data_dir) / create_environment(user_data, handler) / LoadError / RUNTIME_DOWNLOAD_URL
//! [POS]: web 模块的地基: 把微软官方 WebView2 加载器从 exe 释放到数据目录并动态加载, 检测系统是否装有运行时
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use std::cell::Cell;
use std::ffi::c_void;
use std::path::Path;

use webview2_com::CoTaskMemPWSTR;
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::{HRESULT, HSTRING, Interface, PCWSTR, PWSTR, s};

// ============================================================================
//  loader - WebView2 加载器
//
//  GNU 工具链下 webview2-com 只能动态链接 WebView2Loader.dll; 若按常规静态导入,
//  exe 旁必须多放一个 DLL。这里改为: 160KB 的官方 DLL 编进 exe, 第一次打开设置时
//  释放到 data\ 并 LoadLibrary, 只取两个导出函数。导入表里因此没有它, 分发仍是单个 exe,
//  热路径(快捷键 → 捕获窗)也永远不会触发加载。
// ============================================================================

const LOADER_DLL: &[u8] = include_bytes!("../../../res/WebView2Loader.dll");

/// 微软 Evergreen 运行时下载页(缺运行时时打开)
pub const RUNTIME_DOWNLOAD_URL: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";

type CreateEnvFn = unsafe extern "system" fn(PCWSTR, PCWSTR, *mut c_void, *mut c_void) -> HRESULT;
type VersionFn = unsafe extern "system" fn(PCWSTR, *mut PWSTR) -> HRESULT;

#[derive(Debug)]
pub enum LoadError {
    /// 加载器 DLL 无法释放或加载
    Loader,
    /// 系统没有 WebView2 运行时
    NoRuntime,
}

thread_local! {
    static FNS: Cell<Option<(CreateEnvFn, VersionFn)>> = const { Cell::new(None) };
}

/// 确保加载器就绪且系统装有运行时; 每次打开网页窗口前调用(运行时可能是刚装上的)
pub fn ensure(data_dir: &Path) -> Result<(), LoadError> {
    let (_, version) = match FNS.with(Cell::get) {
        Some(f) => f,
        None => {
            let f = load(data_dir).ok_or(LoadError::Loader)?;
            FNS.with(|c| c.set(Some(f)));
            f
        }
    };
    let mut v = PWSTR::null();
    let hr = unsafe { version(PCWSTR::null(), &mut v) };
    let installed = hr.is_ok() && !v.is_null();
    if !v.is_null() {
        drop(CoTaskMemPWSTR::from(v)); // 版本字符串由加载器分配, 用 CoTaskMemFree 释放
    }
    if installed { Ok(()) } else { Err(LoadError::NoRuntime) }
}

/// 释放(大小不符才重写)并加载 DLL, 取出两个导出函数
fn load(data_dir: &Path) -> Option<(CreateEnvFn, VersionFn)> {
    let dll = data_dir.join("WebView2Loader.dll");
    if std::fs::metadata(&dll).ok().map(|m| m.len() as usize) != Some(LOADER_DLL.len()) {
        std::fs::create_dir_all(data_dir).ok()?;
        std::fs::write(&dll, LOADER_DLL).ok()?;
    }
    unsafe {
        let module = LoadLibraryW(&HSTRING::from(dll.as_os_str())).ok()?;
        let create = GetProcAddress(module, s!("CreateCoreWebView2EnvironmentWithOptions"))?;
        let version = GetProcAddress(module, s!("GetAvailableCoreWebView2BrowserVersionString"))?;
        // GetProcAddress 返回无参函数指针, 按导出函数的真实签名转换
        type Proc = unsafe extern "system" fn() -> isize;
        Some((std::mem::transmute::<Proc, CreateEnvFn>(create), std::mem::transmute::<Proc, VersionFn>(version)))
    }
}

/// 异步创建浏览器环境(启动 msedgewebview2 进程), 完成后回调 handler。须先 ensure 成功
pub fn create_environment(user_data: &Path, handler: &ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler) -> windows::core::Result<()> {
    let Some((create, _)) = FNS.with(Cell::get) else {
        return Err(windows::core::Error::from(windows::Win32::Foundation::E_FAIL));
    };
    let folder = HSTRING::from(user_data.as_os_str());
    unsafe { create(PCWSTR::null(), PCWSTR(folder.as_ptr()), std::ptr::null_mut(), handler.as_raw()).ok() }
}
