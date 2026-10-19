# 兜网 JotNet · Windows 原生版

在任何程序里按下快捷键，一秒记下灵感，直接写进 Obsidian。

- **单个 exe，约 950 KB**，解压即用，不装运行库，不写系统盘
- **按下即出**：输入窗是原生窗口，启动时就建好并隐藏，呼出时只需把它显示出来
- **好看的设置与引导**：设置窗和首次引导用系统自带的 WebView2 加载 v8 的界面（深浅色、帮助气泡、带搜索的下拉框），关窗即释放内存
- 写到当天日记、固定文件或文件夹新笔记；插在文末、开头或某个标题下
- 时间戳、列表/任务/引用格式、前后缀模板、标签
- 多个配置，每个配置有自己的快捷键和笔记库
- 简体中文 / 繁體中文 / English / 日本語 / 한국어，默认跟随系统
- 免费开源（MIT）

## 使用

见 [docs/使用说明.txt](docs/使用说明.txt)。

## 构建（在 macOS 上交叉编译）

```bash
rustup target add x86_64-pc-windows-gnu
brew install mingw-w64
cargo test
scripts/release.sh
```

产物：`dist/JotNet-v9.1.0-Windows-Portable.zip`。

## 结构

- `src/engine/`：纯逻辑（捕获管线、配置、多语言、库探测、网页桥路由），任何平台都能 `cargo test`
- `src/win/`：Win32 外壳（托盘、全局快捷键、捕获窗、开机自启）；`src/win/web/` 用 WebView2 承载设置窗与引导
- `web/`：设置窗与引导的网页（由 v8 界面改造），编译时编进 exe

详见 [CLAUDE.md](CLAUDE.md)。真机验收见 [docs/ACCEPTANCE.md](docs/ACCEPTANCE.md)。

## 与 v8（Electron 版）的关系

v9 是 v8.6.0 Windows 版的原生重写，读写同一份 `data\config.json`；v9.1 起设置窗与引导复用 v8 的网页界面。Mac 版仍是 Electron，源码位于仓库根目录。两平台独立构建，Windows 不依赖 Node，也不从根目录复制界面资源。
