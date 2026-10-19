#!/usr/bin/env bash
# [INPUT]: 本工程 Cargo 配置、MinGW 与打包说明
# [OUTPUT]: 通过测试的 Windows 绿色免安装 ZIP
# [POS]: Windows 独立发布入口
# [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
# ============================================================================
#  release.sh - 测试 → clippy → 交叉编译 → 打包 Windows 绿色版 zip
#
#  产物: dist/JotNet-v<版本>-Windows-Portable.zip (根目录: JotNet.exe / 使用说明.txt / LICENSE.txt)
#  zip 用 Python 生成: 它给非 ASCII 文件名打 UTF-8 标记, Windows 资源管理器解压不乱码;
#  文本文件转为 UTF-8 BOM + CRLF。
#  前置: rustup target add x86_64-pc-windows-gnu; brew install mingw-w64
#  [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
# ============================================================================
set -euo pipefail
cd "$(dirname "$0")/.."

TARGET=x86_64-pc-windows-gnu
VERSION=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
EXE=target/$TARGET/release/JotNet.exe
ZIP=dist/JotNet-v$VERSION-Windows-Portable.zip

cargo test --quiet
cargo clippy --release --target "$TARGET" --all-targets --quiet -- -D warnings
cargo build --release --target "$TARGET" --quiet

# 只允许依赖系统自带 DLL
x86_64-w64-mingw32-objdump -p "$EXE" | grep "DLL Name" | sort -u

mkdir -p dist
rm -f "$ZIP"
python3 -I - "$ZIP" "$EXE" docs/使用说明.txt LICENSE <<'PY'
import sys, zipfile
zip_path, exe, readme, license_file = sys.argv[1:]
with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
    z.write(exe, "JotNet.exe")
    # 文本文件转为 UTF-8 BOM + CRLF, 旧版记事本也能正确显示
    for src, name in ((readme, "使用说明.txt"), (license_file, "LICENSE.txt")):
        text = open(src, encoding="utf-8").read().replace("\r\n", "\n").replace("\n", "\r\n")
        z.writestr(name, "\ufeff" + text)
PY

ls -l "$EXE" "$ZIP"
