# 发布安装包（两平台）

免费开源，单一版本：含顶部课程入口（指向作者公开课飞书 wiki），无登录 / 激活 / 会员。

## 双仓边界（铁律）

| 仓库 | 可见性 | 职责 |
|---|---|---|
| `zhaozimin/Quickly-for-Obsidian`（origin） | 🔒 私有 | 开发代码仓，`git push origin` 推代码 |
| `zhaozimin/JotNet`（公开仓，原 Quickly-Obsidian 改名） | 🌐 公开 | 对外发布/下载仓，建 Release 附安装包 |

> 红线：私有仓代码历史**不外泄**。公开仓只承载 Release + 二进制，**绝不**把私有提交历史推过去。

## 产物（固定名，不含版本号）

| 平台 | 产物 | 说明 |
|---|---|---|
| macOS | `JotNet-macOS.dmg` | Electron 版，Developer ID 签名 + Apple 公证 + 装订 (arm64) |
| Windows | `JotNet-Windows-Portable.zip` | Rust 原生免安装版（jotnet-win 工程，约 1MB，解压即用，暂未签名, x64） |

## 永久下载链接（官网下载页用）

产物名固定**不含版本号** → GitHub `latest` 永久跳最新 Release，官网链接一次写定、发版再不更新：

- macOS：`https://github.com/zhaozimin/JotNet/releases/latest/download/JotNet-macOS.dmg`
- Windows：`https://github.com/zhaozimin/JotNet/releases/latest/download/JotNet-Windows-Portable.zip`

> 前提：每次发版必须在**公开仓 zhaozimin/JotNet** 建**正式 Release**（非 draft/prerelease），并且**两个文件都要附上**——`latest` 只指向最新的那一个 Release，少附一个，那个平台的永久链就 404。只发一个平台时，另一个平台把上一版的文件原样再附一次。

## macOS（本机签名 + 公证，arm64）

```bash
npm run dist                                                                                  # → release/JotNet-macOS.dmg（Developer ID 签 .app）
codesign --force --sign "Developer ID Application: Zimin Zhao (NNB86K8P8S)" --timestamp release/JotNet-macOS.dmg   # 签 dmg 容器
xcrun notarytool submit release/JotNet-macOS.dmg --keychain-profile quickly-notary --wait     # 提交公证（Apple 服务器）
xcrun stapler staple release/JotNet-macOS.dmg                                                  # 装订（离线 Gatekeeper 亦通过）
```
- 签名身份在 `package.json > build.mac.identity`；公证凭据存于 keychain profile `quickly-notary`（一次 `notarytool store-credentials` 存好，后续直接用）。
- 公证返回 `403 A required agreement is missing or has expired`：到 developer.apple.com/account 接受最新的开发者协议后重试。
- 仅 arm64。需 Intel 兼容则加 `--x64`（下载 x64 electron）或 `--universal`。

## Windows（Rust 原生免安装版，本机交叉编译）

Windows 版不再从本仓的 Electron 代码打包，而是独立的 Rust 工程 jotnet-win：
- 在 jotnet-win 目录运行 `scripts/release.sh` → `dist/JotNet-v<版本>-Windows-Portable.zip`；上传前复制成固定名 `JotNet-Windows-Portable.zip`（资产名取自磁盘文件名）。
- 本仓 `.github/workflows/build-installers.yml` 只保留手动触发（Electron 安装包，仅供参考），打 tag 不再自动附加旧的 `JotNet-Windows.exe`。
- Windows 暂未签名（无证书）→ SmartScreen 提示，点「更多信息 → 仍要运行」。要消除需 Windows 代码签名证书。

## 一次发版

Mac 版本随 `package.json` 的 `version`；Windows 版本号见 jotnet-win 的 `Cargo.toml`，写进 Release 说明：

```bash
# ① 本机签名 + 公证打 dmg（见上四条）；在 jotnet-win 运行 scripts/release.sh 并复制出 JotNet-Windows-Portable.zip
# ② 代码推 origin
git push origin main
# ③ 在【公开仓】建正式 Release，两个固定名文件一起附上
gh release create vX.Y.Z --repo zhaozimin/JotNet --title "vX.Y.Z" --notes "…" \
  release/JotNet-macOS.dmg /path/to/JotNet-Windows-Portable.zip
```

> ⚠️ 必须是公开仓 `zhaozimin/JotNet` 的**正式 Release**（非 draft / 非 prerelease），`/latest` 永久链才认。
