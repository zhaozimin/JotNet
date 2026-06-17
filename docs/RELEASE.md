# 发布安装包（两平台）

免费开源，单一版本：含顶部课程入口（指向作者公开课飞书 wiki），无登录 / 激活 / 会员。

| 平台 | 产物 | 说明 |
|---|---|---|
| macOS | `Quickly-for-Obsidian-<ver>-arm64.dmg` | 本机 Developer ID 签名 |
| Windows | `Quickly-for-Obsidian-<ver>-x64.exe` | NSIS 安装包（暂未签名） |

## macOS（本机签名，arm64）

```bash
npm run dist   # → release/Quickly-for-Obsidian-<ver>-arm64.dmg
```
- 用 Developer ID Application 证书签名，`notarize:false`（本机/熟人安装免公证；对外零警告分发再开公证）。
- 仅 arm64。需 Intel 兼容则加 `--x64`（下载 x64 electron）或 `--universal`。
- electron-builder 自动从钥匙串发现可用的 Developer ID 证书签名（或设环境变量 `CSC_NAME` 指定）；无证书则跳过签名，本机体验可对 `.app` 手动 ad-hoc 深签。

## Windows（GitHub Actions，无需 Wine）

mac 上打 Windows 包需 Wine；改走原生 windows runner：
- 工作流 `.github/workflows/build-installers.yml`，**手动触发**(Actions → build-installers → Run) 或 **打 tag `v*`** 时构建。
- 出一个 `.exe`，作为 Artifact 上传（在该次 Actions 运行页下载）。
- Windows 暂未签名（无证书）→ SmartScreen 提示，点「仍要运行」。要消除需 Windows 代码签名证书。

## 版本号
随 `package.json` 的 `version`。发版打 tag：`git tag v7.5.0 && git push --tags` 即触发 Windows 构建。
