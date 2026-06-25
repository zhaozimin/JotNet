# renderer/
> L2 | 父级: ../../CLAUDE.md

## 成员清单
i18n.js: 渲染层多语言字典与引擎(window.I18N)，5 locale 全量 UI 字典 + t(key,params)/applyI18n(data-i18n/-ph/-html/-title)/init(经 getLocale 取生效 locale)/setLocale(即时切换)，三窗共用；占位 {key} 仅传 params 时替换, 不伤 {{token}}；含 cb.search/cb.empty(Combobox 搜索框/空态)五语全量
hotkey.js: 快捷键录制共享模块(window.HotkeyRecorder)，忠实捕获物理修饰键 + 冲突预警(经 I18N 取文案)，被 onboarding/settings 复用，单一真相源
combobox.js: 零依赖 Combobox 组件(window.Combobox)，shadcn 搜索下拉的 vanilla 移植(浮层搜索+打勾+空态+键盘导航)；渐进增强 <select>——原生选择器仍是 value/change 真相源，皮肤经三条同步线挂钩(派发真 change 事件 / 劫持实例 value setter / MutationObserver 观 childList+characterData)，故 settings/onboarding 业务零改；末尾 enhanceAll 自动接管全部 <select>
quick-input.html: 捕获弹窗结构(品牌记事本 logo + 多行输入 + 操作提示)，CSP 锁死仅允许 self，文案 data-i18n
quick-input.js: 捕获交互，先 I18N.init 注入文案再聚焦，键盘契约 Enter 保存/Shift+Enter 换行/Esc 取消，onProfile 刷新标题(缺省回落本地化默认名)，仅成功才清空
settings.html: 设置窗 · 多配置标签页(shadcn 视觉)，文案 data-i18n；顶部课程入口(广告位, 对所有人恒显, 跳公开课飞书 wiki) + 标签栏(常规 | 配置1 配置2 … + 动态渲染) + 配方栏(仅配置页) + 两面板；常规页=应用级(语言/开机自启/状态栏图标三态)；配置页=该 Profile 完整配方(绑定库/写到哪里/插到哪/内容模板/快捷键·名称·设为默认·删除)；内容字段尾带问号(点击弹 Help Tooltip 气泡)
settings.js: 设置逻辑，先 I18N.init；标签即 Profile 选择器(renderProfileTabs 动态渲染+「+」新建, 切 Tab 即切 Profile, showPanel 收敛面板/高亮/配方栏显隐) + 库下沉(vault 取自 profiles[i].vaultPath, 新建继承当前库作种子) + seg/switch 助手 + readForm/writeForm 双向同步 + updateRecipe + 实时预览(renderTokens 镜像 core/text) + 字段帮助气泡(help.* 驱动·单一浮层) + relocalize(语言即时切换重渲染)；initIconAndAd 状态栏图标三态(上传降采样 44², 对所有人开放) + 课程入口外链(adBanner→公开课飞书 wiki, 恒显恒可点)，复用 HotkeyRecorder
onboarding.html: 首次引导向导 · iOS 17，六步(欢迎/绑定库/快捷键/写入位置/记录样式/完成)，品牌记事本 SVG logo，文案 data-i18n(默认跟随系统)
onboarding.js: 引导逻辑，先 I18N.init；线性向导+即时回写，复用 HotkeyRecorder，时间戳位置(前/后)实时预览，摘要走 i18n 动态文案
combobox.js: 原生 <select> 渐进增强为 shadcn 搜索下拉(window.Combobox)，浮层搜索/打勾/空态/键盘导航，不夺 value/change 真相源(派发真 change + 劫持实例 setter + MutationObserver 三线同步)，业务零改; 文案 cb.*
style.css: 渲染层视觉系统 = shadcn 令牌命名(background/foreground/border/input/ring/radius 尺度) ⊕ Apple HIG 取值(系统色/SF 字体/深浅自适应)，三窗共用；招牌工艺: 全局 3px focus-visible 聚焦环、原生 select 带 chevron、字段气泡/吐司 backdrop-filter 材质模糊、阴影层级 sm/md/lg；旧词汇(--bg/--label/--accent...)降为指向新令牌的别名→内外引用零破坏；.quick-logo 捕获窗记事本 logo 尺寸；标签栏双组(tabs-app 常规 | tabs-profiles 配置组横向滚动, tab-add「+」, is-default accent 圆点)；body.settings 固定高 flex 列, .content 纵向滚动 + 上下遮罩渐隐(配置页较长, 窗宽锁 700·高可缩放); Combobox 皮肤(.combobox 触发器/材质模糊浮层/打勾列表/空态)亦在此文件; 托盘菜单(body.tm-body 透明 + .traymenu 玻璃面板 r-xl + .tm-brand/.tm-link/.tm-btn 复用令牌, 课程大卡复用 .ad-banner)
obsidian-logo.png: 官方 Obsidian 水晶 logo(512² 去背景位图, 透明 alpha, 源自 Eagle 素材库), 设置页课程入口广告位品牌图标; 经 <img> 托于白色圆角衬底(.ad-gem 白底圆角, 紫贴紫不糊), copy-renderer 自动入产物
tray-menu.html: 托盘点击弹出的品牌菜单(Quiet Dark 玻璃面板)结构, CSP 锁 self+img。三段式——Logo 区(兜网 brand-logo + app.name + 标语) / 广告区(课程大卡复用 .ad-banner 跳飞书 wiki + 主页·GitHub 双外链卡) / 操作(快速捕获·设置·退出, 竖排全宽); 文案 data-i18n + data-i18n-html(标语 tm.tagline / 课程标题 tm.adTitle 经 -html 注入 <br> 显式换行, 防中文断词)
tray-menu.js: 托盘菜单交互。先 I18N.init 注入文案 → 量出面板真实高度经 trayResize 回传主进程精确定高(杜绝跨语言裁切) → 绑定动作(openAd/openHomepage/openGithub/trayCapture/traySettings/trayQuit, Esc→trayClose); 全经 window.quickly 走主进程, 零导航
brand-logo.png: 「兜网捉星」品牌 logo(400² 圆角位图, 源自 assets/logo.png 即 app 图标降采样), 托盘菜单 Logo 区品牌标记; copy-renderer 自动入产物
## 角色
纯前端(不经 tsc，由 scripts/copy-renderer 拷贝至 dist/renderer)。仅通过 window.quickly 与主进程通信，零 node 访问。
文案真相: 静态 data-i18n 由 i18n.js 注入, 动态走 I18N.t; 生效 locale 由主进程裁决(getLocale)。结构性默认值(收集箱/路径/日期 token)保留字面量。

法则: 成员完整·一行一文件·父级链接·技术词前置

[PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
