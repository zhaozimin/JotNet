<div align="center">

<img src="assets/logo.png" alt="JotNet · 兜网" width="168" height="168" />

<h1>JotNet · 兜网</h1>

<p><b>全局快捷键，一秒记下灵感，直达 Obsidian。</b></p>

<p>
  Global hotkey quick-capture, straight into Obsidian — 心流不断，灵感不丢。<br>
  macOS &amp; Windows · 菜单栏常驻 · 完全免费开源
</p>

<p>
  <a href="https://github.com/zhaozimin/JotNet/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/zhaozimin/JotNet?style=flat-square&label=release&color=f5b301"></a>
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/github/license/zhaozimin/JotNet?style=flat-square&color=4c7fff"></a>
  <img alt="Platform" src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows-555?style=flat-square">
  <a href="https://github.com/zhaozimin/JotNet/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/zhaozimin/JotNet/total?style=flat-square&label=downloads&color=4c7fff"></a>
</p>

<p>
  <a href="https://github.com/zhaozimin/JotNet/releases/latest/download/JotNet-macOS.dmg"><img alt="Download for macOS" src="https://img.shields.io/badge/%E4%B8%8B%E8%BD%BD-macOS-0b1020?style=for-the-badge&logo=apple&logoColor=white"></a>
  &nbsp;
  <a href="https://github.com/zhaozimin/JotNet/releases/latest/download/JotNet-Windows-Portable.zip"><img alt="Download for Windows" src="https://img.shields.io/badge/%E4%B8%8B%E8%BD%BD-Windows-0b1020?style=for-the-badge&logo=windows&logoColor=white"></a>
</p>

</div>

---

<p align="center">
无论你在写代码、读论文还是开会，按一下快捷键 → 弹出输入框 → 记下想法 → 回车，<br>
它已经躺在你 Obsidian 的指定位置里了。<b>无需切换应用，无需打断心流。</b>
</p>

> **完全免费 · 开源（MIT）。** 无登录、无激活、无会员——所有功能（含自定义状态栏图标）对所有人开放。
> 设置页顶部有一个指向作者 **免费公开课** 的入口（单一固定外链，不收集任何数据、不上传你的笔记）。做这个工具的初衷，就是让大家免费用上它，顺便认识一下作者的免费课。

---

## ✨ 特性

### 一次捕获 = 写到哪里 × 怎么插入 × 内容加工

工具的内核是一个洞察：**所有"记到 Obsidian"的需求，本质都是回答两个正交问题**——写进哪个文件、插到文件的哪个位置。于是三种看似不同的定位模式，在代码里坍缩成同一条路径。

#### ① 写到哪里 (WHERE)
- **当天日记** — 自动按日期定位，不存在则自动创建（含文件夹）
- **指定文件** — 写入笔记库中任意固定文件，如 `收集箱/灵感.md`
- **文件夹新笔记** — 每次捕获按命名模板新建一篇

#### ② 插到哪个位置 (HOW)
- **某标题下** — 精确插入到指定标题段落的段首或段末，标题不存在可自动创建
- **文末追加** — 追加到文件末尾
- **正文开头** — 插入到正文最前（自动避开 YAML frontmatter）

#### ③ 内容加工
- **时间戳** — 自定义格式（`HH:mm`、`YYYY-MM-DD HH:mm` …）
- **前缀 / 后缀** — 支持模板占位符
- **行格式** — 无序列表 `-` / 任务 `- [ ]` / 引用 `>` / 纯文本
- **标签** — 自动追加 `#标签`

#### 模板占位符
前后缀中可用：

| 占位符 | 含义 | 示例 |
|---|---|---|
| `{{date}}` | 日期 | 2026-06-15 |
| `{{time}}` | 时间 | 09:30 |
| `{{datetime}}` | 日期时间 | 2026-06-15 09:30 |
| `{{weekday}}` | 星期 | Monday |
| `{{clipboard}}` | 当前剪贴板内容 | … |
| `{{date:格式}}` | 自定义日期格式 | `{{date:YYYY年MM月DD日}}` |

### 顺应你已有的 Obsidian 设置
- **自动探测笔记库** — 读取 Obsidian 的 `obsidian.json`，下拉直接选，无需手填路径
- **自动探测日记设置** — 读取核心插件的日记文件夹与日期格式，一键同步

### 多配置 (Profile)
- 每个 Profile 拥有**独立快捷键**——一个键记任务、一个键记灵感、一个键写日记
- 托盘菜单一键捕获，单击图标快速记录

### 多语言
- 简体中文 / 繁體中文 / English / 日本語 / 한국어，外加**跟随系统**（默认），设置页可即时切换

### 安心细节
- **原子写入** — 临时文件 + rename，绝不让 Obsidian 读到半截内容
- **纯菜单栏常驻** — 不占 Dock，安静待命
- **开机自启** — 后台隐藏启动
- **写入通知** — 点击通知直达目标文件

---

## 🚀 首次使用引导

首次启动会自动弹出**引导向导**，4 步约 1 分钟完成：

1. **绑定笔记库** — 从自动探测的 Obsidian 库中选择，或浏览指定文件夹
2. **设置快捷键** — 点击「录制」，按下你想要的组合键（建议含 ⌘/⌥，避免与打字冲突）
3. **设置写入位置** — 选择写入当天日记 / 固定文件，再决定插到「某个标题下」段首/段末、文末或正文开头
4. **记录样式** — 行格式（列表/任务/引用）、时间戳，带实时预览

完成后，在任何应用里按下你设置的快捷键 → 弹出输入框 → 输入想法 → **Enter** 保存。就这么简单。

> 想重新调整？点菜单栏的网兜图标 → 设置。

## ⌨️ 捕获弹窗操作

| 按键 | 作用 |
|---|---|
| **Enter** | 保存并关闭 |
| **Shift + Enter** | 换行（多行记录） |
| **Esc** | 取消 |

## 平台独立

本仓同时维护两平台源码，构建链相互独立。

| 平台 | 源码位置 | 版本真相源 | 产物目录 |
|---|---|---|---|
| macOS · Electron | 根目录 `src/` | `package.json`，当前 8.9.0 | `release/` |
| Windows · Rust + Win32 | `windows/` | `windows/Cargo.toml`，当前 9.1.0 | `windows/dist/` |

两平台不共享构建依赖，不互相导入源码。Windows 界面资源由 `windows/web/` 独立维护。
配置文件格式兼容，不代表两平台版本号同步。

## 🛠 开发与构建

```bash
npm install      # 安装依赖
npm start        # 构建并启动
npm test         # 运行 macOS 核心逻辑测试
npm run dist     # 只打包签名 macOS dmg，产物在 release/
```

Windows 独立构建：

```bash
cd windows
cargo test --locked
scripts/release.sh  # macOS 上交叉编译绿色免安装 ZIP
```

Windows 工程、依赖与验收步骤见 [windows/README.md](windows/README.md)。
两平台统一发布流程见 [docs/RELEASE.md](docs/RELEASE.md)。

macOS 打包使用 Developer ID 证书签名 + Hardened Runtime（见 `build/entitlements.mac.plist`）。本机安装无需公证；对外分发零警告才需 notarization。

---

## 🏗 架构

```
src/                         # macOS Electron 工程
├── shared/     配置契约 (单一真相源, 全员消费)
├── core/       纯业务逻辑 (不依赖 electron, 可独立测试)
│   └── text/   文本基元 (日期格式化 / 模板渲染)
├── main/       Electron 主进程 (托盘 / 快捷键 / 窗口 / IPC)
├── preload/    contextBridge 安全桥
└── renderer/   捕获弹窗 + 设置窗 (纯前端)
windows/                     # Windows 独立 Rust 工程
├── src/engine/  纯逻辑
├── src/win/     Win32 外壳与 WebView2 宿主
└── web/         Windows 专用界面资源
```

设计遵循 GEB 分形文档协议：每个目录有 `CLAUDE.md` 描述其职责，每个源文件头部有 `INPUT/OUTPUT/POS` 契约。代码即文档，文档即代码。

技术栈：**Electron + TypeScript**，零运行时第三方依赖（日期格式化等基元自造）。

---

## 📦 版本

遵循 `小改动 +0.1 / 大改动 +1.0`。macOS 当前：**v8.9.0**（修复笔记库下拉列表滚动时关闭的问题；引导页与设置页统一显示「名称（路径）」，手动选择同样适用）。

Windows 当前：**v9.1.0**，原生绿色免安装版。

## License

[MIT](LICENSE) © zhaozimin
