# core/
> L2 | 父级: ../../CLAUDE.md

## 成员清单
capture.ts: 编排者(composition root of core)，三步串起 内容加工 → 解析目标 → 落盘，导出 capture(profile,text,ctx) / CaptureResult；库由 profile.vaultPath 自带，调用方不再单独传库
content-processor.ts: 内容相，拼装 时间戳/前后缀/行格式/标签，行首标记用 marker+line 统一(plain 即空标记，无分支)
target-resolver.ts: WHERE 维度，把 fixed/daily/folder 三模式收敛为单一路径计算(daily 与 folder 同构坍缩)
insert.ts: HOW 维度纯逻辑，append/prepend(避开 frontmatter)/heading(定位段落边界，缺失自动建标题)
writer.ts: 唯一触碰文件系统处，容器守门(拒绝越出 vault 的 ../ 穿越) + 建目录 + 读旧文 + 插入 + 原子写(临时文件 rename，失败清理残留)
config-store.ts: 配置读写 + normalizeConfig 归一(读写两端净化不信任输入，坏 profile 剔除、孤立 activeProfileId 自愈、language 经 shared/i18n.normalizeLanguage 收敛、旧版顶层 vaultPath 作种子迁移进每个无自带库的 profile)，dir 由 main 注入保持与 electron 解耦；另导出 normalizeContent 供 ipc 的实时预览复用同一道净化关口
vault.ts: 桥接 Obsidian 既有配置，detectVaults(obsidian.json) / detectDailyNoteSettings(daily-notes.json)

## 子模块
text/ - 可复用文本基元: date-format(moment 子集) / template({{token}} 渲染)

## 角色
纯业务逻辑层，**不依赖 electron**，仅用 node 内置 fs/path/os。故 core 可在纯 node 下被 test/ 单元测试自证。

法则: 成员完整·一行一文件·父级链接·技术词前置

[PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
