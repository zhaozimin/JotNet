# engine/

> L2 | 父级: ../CLAUDE.md

## 成员清单
mod.rs: 模块根, 声明全部子模块; 本层不依赖任何 Windows API, 在任何平台都能 cargo test
bridge.rs: 网页桥路由: 把 v8 ipc.ts 的 10 个处理器 + hotkeys:suspend 翻译为对 UiHost 的调用, 纯函数(JSON 进 JSON 出); UiHost 是网页界面对应用的全部诉求(App 实现, 测试用假宿主); 选文件夹返回 Outcome::PickFolder 交外壳延后应答, 引导完成返回 ReplyThenClose
capture.rs: 捕获管线编排者, `capture(profile, text, ctx)` 串起 内容相 → 位置相 → 落盘; win 层提交捕获只调这一个函数
config.rs: 配置单一真相源, 合并 v8 types + defaults + config-store; serde 输出 v8 的 camelCase 字段, 与 Mac 版共用 config.json; `normalize_config` 吃任意 JSON 吐合法配置(补默认/剔坏值/修孤立 activeProfileId/迁移顶层 vaultPath 与旧 timestamp 布尔); `renormalize` 让设置页提交走同一套规则
content.rs: 内容相, [时间戳] 前缀 正文 后缀 [时间戳] 标签以空格相连, 再给每行加行首标记; 设置页预览也调用它, 预览与落盘同源
target.rs: WHERE-文件, 三种模式收敛为一条路径计算, 输出以 / 分隔的库内相对路径, 逐段替换 Windows 非法字符, '..' 留给 writer 拦截
insert.rs: HOW, 纯字符串运算: 文末 / 跳过 frontmatter 的正文开头 / 标题段首或段末(代码围栏感知, 标题缺失按配置创建); 修正了 v8 认不出 CRLF 标题的缺陷
writer.rs: 唯一触碰文件系统的环节: 逐段解析拦截越出库根的路径 → 建目录 → 读旧文(非 UTF-8 拒写) → insert → 临时文件 + rename 原子写
template.rs: {{token}} 渲染, 支持 date/time/datetime/weekday/clipboard/date:FMT, 未知 token 输出空串, 匹配规则同 v8 正则
date_format.rs: moment 子集格式化, token 表按长度降序贪婪匹配, [文字] 字面量原样输出
time.rs: LocalTime 时刻值, 由 win 层 GetLocalTime 注入、测试直接构造, 引擎因此是纯函数; 星期由日期算出(Sakamoto)
vault.rs: 读取 Obsidian 的 obsidian.json(库列表) 与 .obsidian/daily-notes.json(日记设置); `seed_profile_vault` 为无库的配置自动绑定库(优先正打开的库)
hotkey.rs: Electron accelerator 字符串 ↔ Win32 (MOD_*, VK) 双向翻译(网页录制器输出的 Control/Command/Alt/Shift 写法同样认得); 键名表一份, 解析与输出共用; Ctrl 写回为 CommandOrControl 以兼容 Mac 版
i18n.rs: 语言真相源, `resolve_locale` 把"跟随系统"与显式 locale 收敛为同一出口; Strings 只含原生界面文案(托盘菜单/气泡/捕获窗/缺 WebView2 提示), 五语言各一个常量, 缺字段即编译失败; 网页界面文案在 web/i18n.js; `fill` 替换 {key} 占位符
shapes.rs: 托盘四预设(星/头像/宝石/记事本)的 SDF 光栅化, 输出非预乘 BGRA; 星恒为金黄 #FFC000, 单色预设颜色由调用方按任务栏深浅给出

## 角色
纯逻辑层。win 层与 tests/ 是它仅有的两个调用方; 它不读系统时钟、不读剪贴板、不弹对话框, 这些都由调用方注入或经 UiHost 委托。

法则: 成员完整·一行一文件·父级链接·技术词前置

[PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
