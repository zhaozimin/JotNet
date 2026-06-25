# shared/
> L2 | 父级: ../../CLAUDE.md

## 成员清单
types.ts: 配置契约的单一真相源，定义 AppConfig(含 language; 不再含全局 vaultPath) / Profile(自带 vaultPath 绑定库——每配置可写不同库) / TargetSpec(fixed|daily|folder) / InsertionSpec(append|prepend|heading) / ContentSpec / TrayIconSpec(preset|glyph|image, 对所有人开放)
defaults.ts: 出厂默认 DEFAULT_CONFIG / DEFAULT_PROFILE(含 vaultPath:'') 与 newProfileId 工厂，首次启动与新建 profile 的初始形态(language 默认 'system' 跟随系统、trayIcon 默认实心金黄星呼应 logo)
i18n.ts: 语言真相源，Language('system'|5 locale) / Locale(zh-Hans|zh-Hant|en|ja|ko) / LOCALES / resolveLocale(把 'system' 与显式 locale 坍缩为同一出口) / normalizeLanguage / PRODUCT_NAME(中文兜网·英文 JotNet) / 主进程字典 M + tMain(占位替换)。渲染层字典另置 renderer/i18n.js

## 角色
被 core / main / preload / renderer 全员消费。类型在编译期擦除，无运行时依赖，故可安全跨进程引用。

法则: 成员完整·一行一文件·父级链接·技术词前置

[PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
