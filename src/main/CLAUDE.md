# main/
> L2 | 父级: ../../CLAUDE.md

## 成员清单
main.ts: 合成根(composition root)，装配托盘/快捷键/窗口/IPC，持有运行时 config，单实例锁 + 隐藏 dock + 关窗不退出；外链落点全在主进程(AD_URL 课程飞书 wiki / HOMEPAGE_URL / GITHUB_URL, 经 shell.openExternal) + 托盘菜单动作收口(trayCapture/traySettings/trayQuit/resizeTrayMenu/closeTrayMenu) + i18n 裁决(currentLocale=resolveLocale(config.language, app.getLocale())，托盘 tooltip/通知/出厂 profile 名本地化，语言变更经 applyConfig 刷新 tooltip)
tray.ts: 系统托盘，纯菜单栏应用的唯一可见锚点；**左键图标→直呼快速捕获输入框**(走与全局快捷键同一条干净路径, 无菜单介入故无焦点竞态)、**右键图标→携屏幕矩形弹自绘 Quiet Dark 品牌菜单**(非原生 Menu, 故无法上玻璃/广告者改窗承载)；createTray(click→capture / right-click→menu) + applyTrayVisual(图标热更新) + applyTrayTooltip(语言切换刷 tooltip, 菜单文字下沉渲染层)
shortcuts.ts: 全局快捷键注册，每次重注册先全清，失败(被占用)收集成列表回传 UI
windows.ts: 窗口生命周期，捕获弹窗(无边框置顶失焦即隐) + 设置窗(宽锁 700·高可缩放·默认 720) + 引导窗 + 托盘菜单窗(无边框透明玻璃, alwaysOnTop·skipTaskbar, toggleTrayMenu 携图标矩形定位于其正下方·夹紧工作区·再点即收, 渲染层回传真高经 resizeTrayMenu 精确定高, 失焦即隐)四单例
ipc.ts: main↔renderer 唯一通信边界，IpcContext 注入，处理器只路由不持业务状态(配置/i18n locale 与解析/探测/profile/课程入口外链 app:openAd + 托盘菜单 app:openHomepage·app:openGithub·traymenu:capture/settings/quit/close/resize)；**preview:line** 是唯一带算法的处理器——把渲染层编辑中的 ContentSpec 经 normalizeContent 净化后交给 core 的 processContent，用固定样例时刻 PREVIEW_NOW(2026-06-15 09:30:05) 加工，使"预览"与"落盘"共用同一行代码，杜绝渲染层自造格式化而说谎
icon.ts: 程序化绘制托盘图标四预设(星/头像/宝石/记事本，默认实心金黄星呼应 app logo 捉到的金星，SDF 填充/描边并集；星带 color 作彩色非模板图(菜单栏恒亮金黄)、余三款单色模板自适应深浅)；trayVisual(spec) 另支持字符(setTitle)与自有图片(dataURL)，非法回落星(对所有人开放)

## 角色
设置窗与引导窗共享 46px 标题栏。红绿灯左上角固定为 (16, 16)。引导进度条位于标题栏下方。
Electron 主进程。唯一持有 electron API 与运行时状态的层；一切配置变更经 main.applyConfig 归一(保存 + 重注册快捷键 + 同步自启)。

法则: 成员完整·一行一文件·父级链接·技术词前置

[PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
