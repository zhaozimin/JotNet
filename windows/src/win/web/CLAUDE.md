# web/ (src/win/web)

> L2 | 父级: ../CLAUDE.md

## 成员清单
mod.rs: 模块入口, Page(设置窗[可指定配置] / 引导) + open(host, page); 宿主只认 engine::bridge::UiHost(依赖倒置), 不认识 App
loader.rs: 微软官方 WebView2Loader.dll 编进 exe(res/), 首次打开时释放到 data\ 并 LoadLibrary, 只取 CreateCoreWebView2EnvironmentWithOptions 与 GetAvailableCoreWebView2BrowserVersionString; 导入表里因此没有它, 分发仍是单个 exe; 每次打开都重新检测运行时(可能是刚装上的)
host.rs: 网页窗口宿主: 原生标题栏(深色模式 DWM 深色标题栏) + 与页面同色的底色防白闪 + 鼠标所在屏居中; 设置窗宽锁 700、高可拉(≥460), 引导窗 620×680 固定; 异步链路 环境 → 控件 → 接线 → 注入桥 → 导航; 护栏: 只允许 jotnet.local 内导航(外链交系统浏览器)、禁新窗口/开发者工具/右键菜单/缩放/浏览器快捷键/自动填充; 关窗即 Close 控件并释放环境, 浏览器进程随之退出; 关窗时恢复全局快捷键
assets.rs: 资源服务器: web/ 下 10 个文件编译期内嵌, 挂在虚拟源 https://jotnet.local/, WebResourceRequested 按文件名从内存流应答, 查不到 404
bridge.rs: 消息收发层: SCRIPT 注入页面取代 v8 preload(window.quickly, 方法名与 v8 ipc.ts 一致 + suspendHotkeys) → on_message 解析后交 engine::bridge::dispatch 路由 → PostWebMessageAsJson 应答; 选文件夹(IFileOpenDialog)与引导完成后关窗都投递回窗口过程执行, 不在 WebView2 回调里跑模态循环

## 角色
冷路径界面。只在用户打开设置或首次引导时加载 WebView2; 热路径(快捷键 → 捕获窗)从不经过这里。
单线程: 状态在 thread_local RefCell 中, 一律 try_borrow; 调用 UiHost 或 WebView2 前先释放借用。

法则: 成员完整·一行一文件·父级链接·技术词前置

[PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
