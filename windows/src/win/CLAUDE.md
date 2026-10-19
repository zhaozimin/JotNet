# win/

> L2 | 父级: ../CLAUDE.md

## 成员清单
mod.rs: 模块根, 只在 Windows 目标上编译, 对外仅暴露 `run()`
app.rs: 合成根: 单实例互斥量 + 宿主窗(隐藏的顶层窗, 接收托盘回调/WM_HOTKEY/TaskbarCreated, 第二个进程靠类名找到它) + 托盘与热键登记 + 捕获流程 + 首次引导 + 气泡通知; 持有唯一一份运行时配置; 实现 engine::bridge::UiHost(`apply` 是唯一的配置应用路径, `suspend_hotkeys` 供录制快捷键时暂停, `finish_onboarding` 标记已引导并提示快捷键); 外链 AD_URL/HOMEPAGE_URL/GITHUB_URL 只在这里
quick.rs: 捕获窗(热路径终点): 启动时预建并隐藏, 呼出只是 ShowWindow; 置顶无标题、不进任务栏, Win11 圆角/Win10 投影, 跟随深浅色; 多行 EDIT 子类化实现 Enter 保存·Shift+Enter 换行·Esc 清空·Ctrl+A·Ctrl+Backspace 与占位文字(输入法组字时隐藏); 呼出后 500ms 内的失焦视为焦点交接抖动, 到点复查并夺回焦点, 夺不回才收起; 失焦收起保留草稿
tray.rs: Shell_NotifyIconW 薄封装, NOTIFYICON_VERSION_4 事件语义(NIN_SELECT 单击 / WM_CONTEXTMENU 右键 / NIN_BALLOONUSERCLICK 点气泡); 气泡静音
menu.rs: 托盘右键原生菜单(快速捕获 / 设置 / 公开课 / 主页 / GitHub / 退出), TPM_RETURNCMD 同步返回所选命令; 弹出前把宿主窗设为前台(文档要求)
icon.rs: 图标工厂: engine/shapes 的 BGRA → HICON(按 DPI 取小图标边长精确光栅化); 应用图标从 exe 资源 ID 1 加载
autostart.rs: HKCU Run 项 = "<当前 exe 路径>" --hidden, 每次启动校准(绿色版挪位置后自动跟随), 值不变不写注册表
paths.rs: 便携数据目录裁决: exe 旁 data\(与 v8 同位置, 沿用旧配置), 不可写时回落 %APPDATA%\JotNet
sys.rs: 系统只读查询与外部动作: 本地时刻 / 界面语言 / 剪贴板文本 / 应用与任务栏深浅色 / 打开网址 / 在资源管理器中定位文件
trace.rs: `--trace` 性能探针, 以进程创建时刻为零点(含 exe 加载耗时)记录启动各阶段与每次呼出的前台结果到 data\trace.log
util.rs: 公共基元: UTF-8 ↔ UTF-16、窗口文字读写、逻辑像素 ↔ 物理像素、按 DPI 重建系统消息字体(Font 离开作用域即释放)
web/: 设置窗与引导的 WebView2 宿主子模块(冷路径), 见 web/CLAUDE.md

## 角色
Win32 外壳。热路径(托盘/热键/捕获窗)全部原生; 设置窗与引导经 web/ 用 WebView2 加载 windows/web/ 的页面。单线程 UI: 所有窗口与状态都在主线程; 状态放在 thread_local 的 Cell/RefCell 中, 窗口过程一律 try_borrow,
任何可能同步回调窗口过程的 Win32 调用都在释放借用之后进行(release 配置 panic=abort, 双重借用即崩溃)。

法则: 成员完整·一行一文件·父级链接·技术词前置

[PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
