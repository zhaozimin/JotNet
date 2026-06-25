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
| macOS | `JotNet-macOS.dmg` | Developer ID 签名 + Apple 公证 + 装订 (arm64) |
| Windows | `JotNet-Windows.exe` | NSIS 安装包（暂未签名, x64） |

## 永久下载链接（官网下载页用）

产物名固定**不含版本号** → GitHub `latest` 永久跳最新 Release，官网链接一次写定、发版再不更新：

- macOS：`https://github.com/zhaozimin/JotNet/releases/latest/download/JotNet-macOS.dmg`
- Windows：`https://github.com/zhaozimin/JotNet/releases/latest/download/JotNet-Windows.exe`

> 前提：每次发版必须在**公开仓 zhaozimin/JotNet** 建**正式 Release**（非 draft/prerelease）并附上这两个**同名**文件；名字一变，永久链即断。

## macOS（本机签名 + 公证，arm64）

```bash
npm run dist                                                                                  # → release/JotNet-macOS.dmg（Developer ID 签 .app）
codesign --force --sign "Developer ID Application: Zimin Zhao (NNB86K8P8S)" --timestamp release/JotNet-macOS.dmg   # 签 dmg 容器
xcrun notarytool submit release/JotNet-macOS.dmg --keychain-profile quickly-notary --wait     # 提交公证（Apple 服务器）
xcrun stapler staple release/JotNet-macOS.dmg                                                  # 装订（离线 Gatekeeper 亦通过）
```
- 签名身份在 `package.json > build.mac.identity`；公证凭据存于 keychain profile `quickly-notary`（一次 `notarytool store-credentials` 存好，后续直接用）。
- 仅 arm64。需 Intel 兼容则加 `--x64`（下载 x64 electron）或 `--universal`。

## Windows（GitHub Actions，无需 Wine）

mac 上打 Windows 包需 Wine；改走原生 windows runner：
- 工作流 `.github/workflows/build-installers.yml`，**手动触发**或**打 tag `v*`** 时构建；产物名随 `package.json` = `JotNet-Windows.exe`。
- Windows 暂未签名（无证书）→ SmartScreen 提示，点「仍要运行」。要消除需 Windows 代码签名证书。

## 一次发版（三步）

版本随 `package.json` 的 `version`：

```bash
# ① 本机签名 + 公证打 dmg（见上四条）
# ② 代码推私有 origin
git push origin main
# ③ 在【公开仓】建正式 Release + 传 dmg
gh release create vX.Y.Z --repo zhaozimin/JotNet --title "vX.Y.Z" --notes "…" release/JotNet-macOS.dmg
# ④ CI 打 JotNet-Windows.exe 附到同一 Release（几分钟）
```

> ⚠️ 必须是公开仓 `zhaozimin/JotNet` 的**正式 Release**（非 draft / 非 prerelease），`/latest` 永久链才认。
