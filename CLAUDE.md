# JotNet（兜网） - 全局快捷键快速捕获灵感到 Obsidian
免费开源(MIT) · Electron + TypeScript（macOS）+ Rust + Win32 + WebView2（Windows）+ 原子文件写入 + Obsidian 配置自动探测 + 多语言 i18n(简/繁/英/日/韩, 默认跟随系统) + 渲染层视觉系统(shadcn 令牌命名 ⊕ Apple HIG 工艺, 纯 CSS 零依赖)

> 产品名按语言切换: 中文版叫「兜网」(简) /「兜網」(繁), 英/日/韩用英文品牌 "JotNet"。

## 平台与仓库边界
- 唯一主仓: `zhaozimin/JotNet`。源码、测试与 Release 在此维护。
- 根目录是 macOS Electron 工程，版本来自 `package.json`。
- `windows/` 是独立 Rust 工程，版本来自 `windows/Cargo.toml`。
- 两平台各自持有界面资源、依赖锁文件和产物目录。
- 根目录 npm 命令不编译 Windows。Windows Cargo 命令不读取根目录源码。
- 两平台只约定配置格式，不在构建时复制或导入对方源码。
- 官网是同级独立仓库 `../jotnet.zhaozimin/`。

## 核心哲学
一次"捕获"由三个正交问题决定，外加内容加工：
- **WHERE-库**(写进哪个笔记库) — `Profile.vaultPath`：每个配置自带一个库, 互不干扰
- **WHERE-文件**(库内写进哪个文件) — `target-resolver`：固定文件 / 当天日记 / 文件夹新笔记
- **HOW**(插到文件哪个位置) — `insert`：文末追加 / 正文开头 / 标题段内
- **内容加工** — `content-processor`：前后缀 / 时间戳 / 行格式 / 标签

> 哲学层洞察：日记不过是"按天粒度命名的文件"，文件夹新笔记不过是"按秒粒度命名的文件"。
> 三种定位模式在解析器层坍缩为同一行代码 —— 特殊情况就此消失。
> 库从全局下沉进 Profile 后, "这个库归属哪个配置"不再是调用方的歧义 —— `capture(profile,…)` 自描述, 那个参数随之消失。

## 多配置 (v7)
一个 Profile = **绑定库 + WHERE-文件 + HOW + 内容模板 + 快捷键/名称**, 完全自描述; 多个 Profile 各自一个全局快捷键, 可写**不同笔记库的不同位置**。
- **设置页**: 标签栏 = `常规 | 配置1 配置2 … +`。「常规」承应用级(语言/开机自启/状态栏图标); 每个「配置N」承该 Profile 完整配方。**标签即 Profile 选择器** —— 切 Tab 即切 Profile, 「+」即新建, 一个心智模型一条代码路径。
- **迁移**: 旧版库挂顶层 `vaultPath`(全局单库), 新版下沉进每个 Profile; `normalizeConfig` 把旧顶层值作种子喂给无自带库的 Profile, 老配置无缝升级(已单元测试)。

## 免费开源 (v8)
一套代码、单一免费版本，MIT 开源。**无登录 / 无激活 / 无会员门禁** —— 自定义状态栏图标(预设/字符/图片)对所有人开放。
- **课程入口**: 设置页顶部一个固定外链(`AD_URL`), 跳向作者**公开课飞书 wiki**, 对所有人恒显; 经主进程 `shell.openExternal`, 渲染层永不直接导航。
- **初衷**: 让所有人免费用上工具, 顺便推广作者的免费课程 —— 传播即目的, 故宽松许可(MIT)最契合: 越开放越多人用, 影响力越大。
- **历史**: v4–v7 曾有 oss/pro 双版本 + 复用 obzzm 后台的登录激活/会员判定; v8 因"免费不收费"将整套机器件(account/membership/edition/Supabase 对接)悉数移除, 特殊分支就此消失。

## 多语言 i18n (v6)
五语言全量: 简体中文 / 繁體中文 / English / 日本語 / 한국어, 外加**跟随系统**(默认), 设置页可手动改且即时切换。
- **哲学**: "跟随系统"不是一种特殊语言, 而是"延迟到运行时再解析的语言"。`shared/i18n.ts` 的 `resolveLocale(language, systemLocale)` 把 `'system'` 与显式 locale **坍缩为同一出口** —— 调用方永远只拿到具体 `Locale`, 不再有 `if(system)` 分支。已单元测试。
- **真相分布**: locale 的唯一裁决者是主进程(`app.getLocale()` + `config.language` → `resolveLocale`)。主进程文案(托盘/通知/对话框)随 `shared/i18n.ts` 的字典 `M` 编译; 渲染层文案量大且不经 tsc, 独立置于 `renderer/i18n.js`(同名 locale 体系, 经 `window.quickly.getLocale()` 取生效 locale)。
- **渲染机制**: 静态文案打 `data-i18n`/`data-i18n-ph`/`data-i18n-html` 由 `applyI18n` 刷 DOM; 动态文案各页 JS 调 `I18N.t(key, params)`。设置页改语言走 `i18n:resolve` 让主进程落地 `'system'` 后 `setLocale` 即时重渲染。
- **不本地化的红线**: 结构性默认值(`收集箱`/`收集箱/灵感.md`/日期 token)映射真实文件名, 跨语言必须稳定, 故保留字面量; profile 名是用户数据, 仅首启出厂名跟随系统、之后不被覆盖。

<directory>
src/ - macOS 源码 (5 子模块: shared / core / main / preload / renderer)
  shared/   - 配置契约与默认值 + i18n 语言真相(locale 解析/主进程字典), 全员消费的单一真相源
  core/     - 纯业务逻辑, 不依赖 electron, 可独立测试 (含 text/ 子模块)
  main/     - Electron 主进程: 托盘 / 全局快捷键 / 窗口 / IPC / 生命周期 / i18n 裁决
  preload/  - contextBridge 安全桥, 渲染层访问主进程的唯一通道
  renderer/ - 捕获弹窗与设置窗的 HTML/CSS/JS + i18n.js 字典引擎 (纯前端, 不经 tsc)
test/   - core 纯逻辑单元测试 (node --test, 含配置归一 + i18n locale 解析)
scripts/- 构建辅助脚本 (copy-renderer / clean / gen-icon 应用图标)
windows/ - Windows 原生工程，Rust + Win32 + WebView2；独立测试、构建与版本
.github/ - 按平台路径分别触发的检查工作流
docs/   - RELEASE.md: 两平台安装包发布说明(macOS 本机签名公证 / Windows 由 windows/ 出免安装 zip; 每个 Release 须同时附两个固定名文件)
assets/ - 对外门面视觉资产: logo.png(README 头部品牌标记, 由 build/icon.png 降采样而来), 仅 README 引用, 不入构建
</directory>

<config>
package.json  - 依赖与脚本, 版本号是变更的刻度
tsconfig.json - TS 编译: rootDir=src outDir=dist, 排除 renderer(纯 JS)
</config>

## 数据流
启动 → 主进程 `resolveLocale` 定生效语言 → 渲染层 `getLocale` 取之刷 UI
首次启动 → 引导向导(绑定库/快捷键/写入位置/样式, 跟随系统语言) → 落配置(onboarded=true)
日常: 全局快捷键(每 Profile 一个) → 命中对应 Profile → 捕获弹窗输入 → `capture(profile)` 管线 → 内容加工 → 解析目标文件 → 原子写入该 Profile 自带的 vault
左键托盘图标 → 直接呼出快速捕获输入框(走与全局快捷键同一条干净路径, 无菜单介入故无焦点竞态, 稳)
右键托盘图标 → 弹自绘品牌广告菜单(Logo 区兜网 + 广告区课程/主页/GitHub + 快速捕获·设置·退出, 竖排) → 动作经 window.quickly 走主进程, 失焦即隐

## 构建与运行
- `npm run build` — tsc 编译 + 拷贝渲染资源到 dist/
- `npm start`     — 构建并启动 Electron 应用
- `npm test`      — 构建并跑 core 单元测试
- `npm run dist`  — 生成应用图标 + 只打包 macOS dmg

## 版本规则
小改动 +0.1，大改动 +1.0。每次代码修改后推送至 GitHub。当前 v8.9.0（修复笔记库下拉列表滚动时被全局监听关闭。列表内滚动保持展开，边界不向页面传递滚动。引导页与设置页统一显示名称（路径），手动选择支持 macOS 与 Windows 路径。长文本可悬停查看，选中与保存仍使用原始路径）。承接 v8.8.0（修复首次引导顶部重叠。引导页复用设置页的 46px 标题栏，删除独立的 30px 顶部样式。两窗红绿灯统一位于 (16, 16)，进度条排在标题栏下方）。承接 v8.7.0(修复「预览对而落盘错」: 用户在时间格式写 `[[YYYY-MM-DD]] HH:mm` 想链到当天日记, 设置页预览显示 `[[2026-06-15]] 09:30` 但真写进 Obsidian 是 `[YYYY-MM-DD] 00:27`。**两刀**: ①`date-format.ts` 让 `[[..]]` 破 moment 转义规则 —— 原本 `[` 开转义块、内部整段跳过 token 解析且吞掉一层括号; 现遇 `[[` 原样吐出并继续解析内部, 在 Obsidian 专用工具里双方括号意味"链接"而非"转义", 单 `[文字]` 转义语义不变(两种语义共存, 已单测)。②**根治真相源**: 预览曾在 settings.js/onboarding.js 各有一份链式 regex 山寨引擎 + i18n.js 五语帮助里第三份手写示例, 四处声明只有 core 是真的 —— 新增 IPC `preview:line` 把编辑中的 ContentSpec 经 normalizeContent 净化后交给 core 真正的 `processContent`(固定样例时刻 PREVIEW_NOW), 预览与落盘从此是同一行代码; 两份 sampleTime/renderTokens/PREVIEW_TOKENS 删除, settings.js 新增 readContentSpec 作保存与预览的唯一读取口(序号守卫防异步乱序), 五语帮助文案补 `[[..]]`=链接/`[..]`=原样。"预览会说谎"这个特殊情况就此消失, 测试 38 绿)。承接 v8.6.0(菜单栏图标改实心金黄星: 据用户要求把状态栏默认预设由网兜改为**实心五角星并上金黄色 #FFC000**(非 emoji, 是 SDF 程序绘制)。关键: 预设渲染从「纯单色模板」泛化为「可选上色」—— Preset 增 color 字段、renderMono→renderShape 写**预乘 BGRA**、有 color 则**不** setTemplateImage 故菜单栏恒亮该色(余三预设仍单色模板自适应深浅); 预设键 net→star 一条契约链回迁(types/defaults/config-store(旧 net 配置归一回落 star)/icon.ts(删 inNet·inPolyline·NET_*, 重引 sdStar5+inStar)/settings·i18n 五语标签 网兜→星/单元测试), 测试绿)。承接 v8.5.1(菜单栏网兜字形改版: 据用户参考图改为经典「抄网/捕蝶网」剪影 — 倾斜网圈(内 ±45° 菱形网纹) ⊕ 左下握柄 ⊕ 右下垂袋, 取代上版「开口圆兜」形(那版在 22px 下偏像碗); 仅 icon.ts inNet 重绘 + 新增 inPolyline 折线基元, 预设键 net·标签「网兜」·迁移皆不变)。承接 v8.5.0(品牌图标换装「兜网捉星」3D 写实风 — **三处 logo 全换**: app 图标(build/icon.png)·README 头(assets/logo.png 400²)·托盘菜单品牌区(renderer/brand-logo.png) 皆改为 Gemini 生成的 3D「网兜捉金星」渲染(去 Gemini 右下水印 + 网兜居中放大); build/logo-master.png 换母版, gen-icon.js 配方 RECIPE 重取景(side=1700·cx=1049·cy=789, 网兜+金星 hero 居中放大、网囊手柄自然出血), 三尺寸经同一管线重生成。**菜单栏图标**: 品牌默认预设由「星」改为「网兜」(开口网沿 ⊕ 深圆兜袋 ⊕ 短柄, SDF 单色模板图、22px 仍清晰) — TrayPreset `'star'→'net'` 一处契约贯穿 types/defaults/config-store(旧 'star' 配置归一回落 'net')/icon.ts(inStar→inNet·删死码 sdStar5)/settings.html·settings.js/i18n.js 五语标签(星→网兜·網兜·Net·ネット·네트)/单元测试断言, 单一真相源一致变更, 测试 37 绿。「编织网星」旧母题就此退场)。承接 v8.4.0(托盘菜单改头换面 + 左键直呼捕获: **左键托盘→直接弹快速捕获输入框**(走与全局快捷键同一条干净路径, 无菜单介入故无"藏菜单抢焦点"竞态, 稳); **右键托盘→弹自绘 Quiet Dark 玻璃品牌菜单** — 三段式 Logo 区(兜网「编织网星」brand-logo + 名称 + 标语二行) / 广告区(课程大卡复用 .ad-banner 跳飞书 wiki, 标题二行防断词 + 个人主页·GitHub 双外链卡) / 操作(快速捕获·设置·退出, 竖排全宽)。新增 renderer tray-menu.html·tray-menu.js·brand-logo.png + style.css `.traymenu` 块(复用既有 shadcn 令牌; 标语/课程标题经 data-i18n-html 注入 <br> 显式换行); main: tray.ts 弃原生 Menu, createTray 绑 click→capture(同快捷键 triggerCapture) / right-click→menu(图标矩形定位); windows 新增 toggleTrayMenu/hideTrayMenu/resizeTrayMenu 托盘菜单窗(无边框透明·alwaysOnTop·失焦即隐·再点即收 isVisible 兜底·渲染层回传真高精确定高) + 输入窗呼出 450ms 内失焦不收窗(护栏); preload/ipc 增 openHomepage·openGithub·traymenu:* 桥与处理器。原生 Menu 无法上玻璃/广告 → 改无边框窗承载, 这条特殊情况就此消失)。承接 v8.3.0(品牌改名: 英文名 Quickly for Obsidian → JotNet, 中文名维持「兜网」(简)/「兜網」(繁) — 真相源 PRODUCT_NAME(en/ja/ko=JotNet)·渲染层 app.name·onboarding 标题·package.json productName·README 头部全改; appId(com.zhaozimin.quicklyforobsidian) 与 dmg/exe 固定名作稳定标识符不动, 测试断言同步。"Quickly" 仅作仓库名/产物名残留, 非显示名)。承接 v8.2.0(安装包产物名去版本号 — artifactName 由 `Quickly-for-Obsidian-${version}-${arch}` 改为每平台固定名 `Quickly-macOS.${ext}` / `Quickly-Windows.${ext}`; 官网下载页改用 GitHub `/releases/latest/download/<固定名>` 永久链, 发版再不必手改官网 — 版本号(可变状态)不再泄漏进下载 URL 这个稳定标识符, 「每发版手改链接」这条特殊分支就此消失。CI 打 tag 时自动建/补 Release 并附 Windows exe(softprops/action-gh-release), mac dmg 本机签名后补传 — 发版流程见 docs/RELEASE.md)。承接 v8.1.0(设置页课程入口广告位图标 ◆ 换为官方 Obsidian 水晶 logo — 白色圆角衬底托去背景 PNG(.ad-gem 白底圆角), 紫贴紫不糊, 源自 Eagle 素材库; obsidian-logo.png 入 renderer, copy-renderer 自动随产物)。承接 v8.0.0(回归免费开源: 删除整套登录/激活/会员/Supabase/双版本机器件 — account.ts·membership.ts·edition.ts·set-edition.js·SUPABASE 文档悉数移除, AppConfig 去 account/region, 自定义状态栏图标对所有人开放, 课程入口外链恒显; 代码坍缩为单一免费版本一条路径, MIT)。承接 v7.4.0(托盘图标换装: 状态栏新增「星」预设并设为默认 — 大星镂空描边 ⊕ 小星实心、皆圆角, 与 app logo 同构) / v7.3.0(应用图标改为官网「编织网星」母版加工) / v7.2.0(多配置架构: 库下沉进 Profile·每配置可写不同库 + 设置页「常规 + N 配置 Tab」标签即 Profile 选择器)。

## 签名与打包 (macOS)
- `build/logo-master.png` — 品牌母版: 「兜网捉星」3D 写实渲染原画(2048², Gemini 生成、已去右下水印), 位图艺术无法程序化复刻故破例提交(另一入库位图是 assets/logo.png, README 用)
- `build/icon.png` — 由 `scripts/gen-icon.js` 据母版加工(网兜+金星 hero 居中放大→n=5 超椭圆全出血蒙版→2x SSAA), 非提交 blob; electron-builder 自动派生 icns/ico
- `build/entitlements.mac.plist` — Hardened Runtime 授权(V8 JIT)
- electron-builder 用 Developer ID Application 证书签名, 产物在 release/
- 本机安装无需公证; 对外分发零警告才需 notarization

法则: 极简·稳定·导航·版本精确

[PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
