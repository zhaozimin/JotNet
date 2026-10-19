/*
 * [INPUT]: res/app.rc、清单与图标资源
 * [OUTPUT]: 仅 Windows 目标的 exe 资源编译
 * [POS]: Cargo 构建入口，不依赖 macOS 工程
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */
// ============================================================================
//  build.rs - 把图标 / 清单 / 版本信息编进 exe
//
//  只在目标平台是 Windows 时编译 res/app.rc; Mac 上跑 cargo test 不受影响。
//  清单(app.manifest)启用 Common Controls v6 与 PerMonitorV2 DPI, 缺了它
//  界面会退回 Win95 外观并在高 DPI 下发虚, 故声明为必需。
//  [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
// ============================================================================

fn main() {
    println!("cargo:rerun-if-changed=res/app.rc");
    println!("cargo:rerun-if-changed=res/app.manifest");
    println!("cargo:rerun-if-changed=res/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("res/app.rc", embed_resource::NONE)
            .manifest_required()
            .expect("编译 res/app.rc 失败");
    }
}
