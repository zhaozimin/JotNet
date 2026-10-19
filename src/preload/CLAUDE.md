# preload/
> L2 | 父级: ../../CLAUDE.md

## 成员清单
preload.ts: contextBridge 安全桥，在 window.quickly 暴露白名单 API(getConfig/saveConfig/getLocale/resolveLocale/detectVaults/detectDaily/pickFolder/newProfile/previewLine 实时预览/submit/cancel/onProfile/finishOnboarding/openAd 课程入口外链 + 托盘菜单 openHomepage/openGithub/trayCapture/traySettings/trayQuit/trayClose/trayResize)

## 角色
contextIsolation 下渲染层访问主进程的唯一通道。渲染层永不直接拿到 ipcRenderer/node —— 最小暴露面 = 最小攻击面。

法则: 成员完整·一行一文件·父级链接·技术词前置

[PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
