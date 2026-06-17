# main/
> L2 | 父级: ../../CLAUDE.md

## 成员清单
main.ts: 合成根(composition root)，装配托盘/快捷键/窗口/IPC，持有运行时 config，单实例锁 + 隐藏 dock + 关窗不退出；课程入口外链(openAd→公开课飞书 wiki, 经 shell.openExternal) + i18n 裁决(currentLocale=resolveLocale(config.language, app.getLocale())，托盘/通知/出厂 profile 名本地化，语言变更经 applyConfig 重建托盘菜单)
tray.ts: 系统托盘与右键菜单(快速捕获/设置/退出，随 locale 变)，纯菜单栏应用的唯一可见锚点；createTray + applyTrayVisual(图标热更新) + applyTrayMenu(语言切换时重建菜单/tooltip)
shortcuts.ts: 全局快捷键注册，每次重注册先全清，失败(被占用)收集成列表回传 UI
windows.ts: 窗口生命周期，捕获弹窗(无边框置顶失焦即隐)与设置窗(宽锁 700·高可缩放·默认 720, 配置页较长由 .content 纵向滚动)两个单例
ipc.ts: main↔renderer 唯一通信边界，IpcContext 注入，处理器只路由不持业务状态(配置/i18n locale 与解析/探测/profile/课程入口外链 app:openAd)
icon.ts: 程序化绘制托盘图标四预设(星/头像/宝石/记事本，默认星呼应 app logo，SDF 描边并集，模板图自适应)；trayVisual(spec) 另支持字符(setTitle)与自有图片(dataURL)，非法回落星(对所有人开放)

## 角色
Electron 主进程。唯一持有 electron API 与运行时状态的层；一切配置变更经 main.applyConfig 归一(保存 + 重注册快捷键 + 同步自启)。

法则: 成员完整·一行一文件·父级链接·技术词前置

[PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
