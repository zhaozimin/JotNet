# src/
> L2 | 父级: ../CLAUDE.md

lib.rs: 声明纯逻辑 engine 与仅 Windows 编译的 win。
main.rs: Windows 二进制入口，只调用 win::run。
engine/: 全平台可测试的纯逻辑。
win/: Win32 外壳与 WebView2 宿主。
[PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
