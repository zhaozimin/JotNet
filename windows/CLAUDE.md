# windows/ - JotNet Windows 原生工程
> L2 | 父级: ../CLAUDE.md

Rust 2024 (1.96) + windows-sys 0.61.2 (原生 Win32 热路径) + windows 0.62.2 / webview2-com 0.39.1 (设置窗与引导) + serde 1.0.229 / serde_json 1.0.154 + embed-resource 3.0.12 + mingw-w64 14 交叉编译

> 产品名按语言切换: 简体「兜网」/ 繁体「兜網」, 英日韩用英文品牌 "JotNet"。
> 本工程是 v8.6.0 Electron 版的 Windows 原生重写。Mac 版仍是 Electron, 两者共用同一份 config.json 格式。

## 工程隔离
本目录是 Windows 唯一源码入口，独立使用 Cargo.lock、web/ 和 dist/。
构建不读取根目录的 src/、package.json 或 node_modules/。
macOS Electron 工程在父目录，二者只约定兼容的配置格式。

## 为何重写
v8 Windows 版是 electron-builder `portable` 自解压包: 每次启动把约 250MB 运行时解压到 %TEMP% 再被杀毒扫描, 冷启动 5–20 秒; 托盘单击与双击都绑成"开/关切换", 双击一闪即收; 开机自启写入的是临时解压路径。
目标是 voidtools Everything 式小工具: 单个 exe(约 950KB), 解压即用, 热路径(快捷键 → 打字 → 回车)上没有任何运行时。

## 核心哲学
一次"捕获"由三个正交问题决定, 外加内容加工(与 v8 相同, 逐行移植):
- **WHERE-库** `Profile.vault_path`: 每个配置自带一个库
- **WHERE-文件** `engine/target`: 固定文件 / 当天日记 / 文件夹新笔记 —— 日记是按天命名的文件, 新笔记是按秒命名的文件, 三种模式收敛为一条路径计算
- **HOW** `engine/insert`: 文末 / 正文开头 / 标题段内
- **内容加工** `engine/content`: 前后缀 / 时间戳 / 行格式 / 标签

分层: `engine` 是纯逻辑(不依赖 Windows API, 在 Mac 上 cargo test); `win` 是 Win32 外壳, 只调用 engine。依赖方向单一, engine 从不知道 win 存在。
界面两分(v9.1): **热路径原生, 冷路径网页**。托盘、热键、捕获窗是原生 Win32, 瞬间响应; 设置窗与引导偶尔才打开, 用系统自带的 WebView2 加载复用自 v8 的网页界面, 关窗即释放。

<directory>
src/engine/ - 纯逻辑层: 捕获管线 + 配置契约 + 多语言 + 库探测 + 快捷键翻译 + 托盘图标光栅化 + 网页桥路由 (14 个子模块)
src/win/ - Win32 外壳: 合成根、托盘、热键、捕获窗、右键菜单、开机自启、便携数据目录 (1 子目录: web/ 设置窗与引导的 WebView2 宿主)
web/ - 设置窗与引导的网页资源(由 v8 src/renderer 改造), 编译期整体编进 exe, 运行时从内存提供
tests/ - engine 测试: engine.rs(移植 v8 core.test.js) / capture.rs(移植 integration.test.js + 库探测) / i18n_hotkey.rs(移植 i18n.test.js + 快捷键) / bridge.rs(网页桥路由)
res/ - 编进 exe 的资源: app.rc(图标/清单/版本信息) + app.manifest(Common Controls v6, PerMonitorV2 DPI) + icon.ico(v8 build/icon.ico 去掉 128px 帧) + WebView2Loader.dll(微软官方加载器, 来自 webview2-com-sys 0.39.1, 运行时释放到 data\)
scripts/ - release.sh: 测试 → clippy → 交叉编译 → 打包绿色版 zip 到 dist/
docs/ - ACCEPTANCE.md(Windows 真机验收清单) + 使用说明.txt(随 zip 分发)
</directory>

<config>
Cargo.toml - 依赖与 release 体积配置(opt-level=z, lto, panic=abort, strip); 版本号是变更的刻度
.cargo/config.toml - x86_64-pc-windows-gnu 用 x86_64-w64-mingw32-gcc 链接, crt-static 静态链 C 运行时
build.rs - 目标为 Windows 时用 embed-resource 编译 res/app.rc
</config>

## 数据流
启动: 单实例互斥量 → `paths::data_dir`(exe 旁 data\, 不可写回落 %APPDATA%\JotNet) → `load_config` → 宿主窗 → 托盘 → RegisterHotKey → 预建隐藏的捕获窗 → 消息循环
首次运行(未引导): 自动预选 Obsidian 库 → `web::open(Onboarding)` → 六步引导 → `onboarding:finish` → `UiHost::finish_onboarding`(apply + 标记已引导 + 气泡提示快捷键)
捕获: 快捷键 / 托盘单击 → `trigger_capture`(无库则自动探测, 仍无则打开设置并定位到该配置) → `quick::show` → Enter → `engine::capture`(内容加工 → 定位 → 插入 → 原子写) → 托盘气泡
再次双击 exe: 新进程 AllowSetForegroundWindow + PostMessage 唤醒老进程呼出捕获窗, 自己立即退出
设置: 右键菜单 → `web::open(Settings)` → WebView2 加载 web/settings.html → 页面的 `window.quickly.*` 经 postMessage → `engine::bridge::dispatch` → `UiHost::apply`(归一 → 原子写 → 开机自启 → 快捷键 → 托盘), 这是唯一的配置入口

## 与 v8 的行为差异(有意为之)
- 捕获窗因失焦收起时保留草稿; Esc 或保存成功才清空(v8 每次呼出都清空)
- CRLF 文件里的标题能被识别(v8 会重复创建标题)
- 已有文件不是 UTF-8 时拒绝写入(v8 有损转换后覆盖)
- 日记插件 format 为空串时按 YYYY-MM-DD(v8 会生成名为 ".md" 的文件)
- 单色托盘预设按任务栏深浅画白或画黑(v8 在 Windows 上恒为黑色)
- 首次运行一律弹引导(库已自动预选); v8 只在找不到库时才弹
- 录制快捷键期间暂停全局快捷键, Esc 或切走窗口即取消录制(v8 录不进本程序已占用的组合)
- 托盘右键菜单是系统原生菜单, 课程/主页/GitHub 外链保留(v8 是网页玻璃菜单)
- 状态栏图标只渲染 4 个预设; Mac 版写入的字符/图片设置原样保存, 用户没改预设就不覆盖, Windows 上显示为星

## 构建与运行
- `cargo test` — 在 Mac 上测试 engine(61 项)
- `cargo clippy --release --target x86_64-pc-windows-gnu --all-targets -- -D warnings` — Windows 目标零告警
- `cargo build --release --target x86_64-pc-windows-gnu` — 产物 target/x86_64-pc-windows-gnu/release/JotNet.exe
- `scripts/release.sh` — 全部检查 + 打包 dist/JotNet-v{版本}-Windows-Portable.zip
- 首次准备: `rustup target add x86_64-pc-windows-gnu` + `brew install mingw-w64`
- 真机诊断: `JotNet.exe --trace` 把启动、每次呼出、网页窗口各阶段的耗时写到 data\trace.log
- 改网页界面: 只改 web/ 下的文件, 重新编译即生效(资源编译期内嵌)

## 版本规则
小改动 +0.1, 大改动 +1.0。当前 v9.1.0(设置窗与引导改用 WebView2 复用 v8 界面, 恢复引导; 热路径不变)。
承接 v9.0.0(Windows 原生重写: Electron 31 portable 80MB → Rust 原生 Win32 单文件约 570KB)。

法则: 极简·稳定·导航·版本精确

[PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
