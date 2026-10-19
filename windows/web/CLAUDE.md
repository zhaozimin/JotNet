# web/ (网页资源)

> L2 | 父级: ../CLAUDE.md

## 成员清单
settings.html: 设置窗结构: 顶部课程入口 + 标题栏(保存) + 标签栏(常规 | 配置1 配置2 … +) + 配方栏 + 分组面板; 文案 data-i18n; CSP 仅 self
settings.js: 设置逻辑: 标签即 Profile 选择器、readForm/writeForm 双向同步、实时预览、问号帮助气泡; 支持 ?profile=<id> 直接落在指定配置; Windows 上状态栏图标只显示 4 个预设, Mac 版的字符/图片设置在用户没改预设时原样保留
onboarding.html: 首次引导六步结构(欢迎/绑定库/快捷键/写入位置/记录样式/完成), 品牌 logo 用 brand-logo.png
onboarding.js: 引导逻辑: 线性向导 + 即时回写, 完成时调 quickly.finishOnboarding(宿主随即关窗并提示快捷键); 进度条只动 transform 不触发重排
hotkey.js: 快捷键录制共享模块(window.HotkeyRecorder): keydown → Electron accelerator(engine/hotkey.rs 解析); 录制期间调 quickly.suspendHotkeys 暂停全局快捷键, Esc 或切走窗口即取消
combobox.js: 零依赖 Combobox, 原生 select 渐进增强为带搜索的下拉, 不夺 value/change 真相源
i18n.js: 网页界面五语字典与引擎(window.I18N), 生效 locale 经 quickly.getLocale 由宿主裁决; 与 engine/i18n.rs(原生界面文案)共用同一套 locale 代码
style.css: 视觉系统 = shadcn 令牌命名 ⊕ Apple HIG 取值, 深浅色自适应; Windows 原生标题栏下不再为 Electron 窗口按钮留白
obsidian-logo.png: 课程入口的 Obsidian 水晶 logo
brand-logo.png: 引导页品牌 logo(由 v8 的 400² 缩到 192², 56KB)

## 角色
Windows 版设置窗与引导的唯一真相源, 由 v8 src/renderer 复制后只做 Windows 必需的改动; 编译期由 src/win/web/assets.rs 整体编进 exe。
页面只经 window.quickly 与宿主通信(由 src/win/web/bridge.rs 注入), 零 node、零网络访问。

法则: 成员完整·一行一文件·父级链接·技术词前置

[PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
