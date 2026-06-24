# 发布安装包（两平台）

免费开源，单一版本：含顶部课程入口（指向作者公开课飞书 wiki），无登录 / 激活 / 会员。

| 平台 | 产物 | 说明 |
|---|---|---|
| macOS | `Quickly-macOS.dmg` | 本机 Developer ID 签名 (arm64) |
| Windows | `Quickly-Windows.exe` | NSIS 安装包（暂未签名, x64） |

## 永久下载链接（官网下载页用）

产物名固定**不含版本号** → GitHub `latest` 永久跳最新 Release，官网链接一次写定、发版再不更新：

- macOS：`https://github.com/zhaozimin/Quickly-for-Obsidian/releases/latest/download/Quickly-macOS.dmg`
- Windows：`https://github.com/zhaozimin/Quickly-for-Obsidian/releases/latest/download/Quickly-Windows.exe`

> 前提：每次发版必须建**正式 Release**（非 draft/prerelease）并附上这两个**同名**文件；名字一变，永久链即断。

## macOS（本机签名，arm64）

```bash
npm run dist   # → release/Quickly-macOS.dmg
```
- 用 Developer ID Application 证书签名，`notarize:false`（本机/熟人安装免公证；对外零警告分发再开公证）。
- 仅 arm64。需 Intel 兼容则加 `--x64`（下载 x64 electron）或 `--universal`。
- 签名身份在 `package.json > build.mac.identity`；fork 者若无该证书，可改为自己的身份或移除该字段走 ad-hoc 签名。

## Windows（GitHub Actions，无需 Wine）

mac 上打 Windows 包需 Wine；改走原生 windows runner：
- 工作流 `.github/workflows/build-installers.yml`，**手动触发**(Actions → build-installers → Run) 或 **打 tag `v*`** 时构建。
- **打 tag 时**：自动把 `Quickly-Windows.exe` 附到该 tag 对应的 Release(softprops/action-gh-release，已存在则追加)；**手动触发时**：仅作 Artifact 上传(Actions 运行页下载)。
- Windows 暂未签名（无证书）→ SmartScreen 提示，点「仍要运行」。要消除需 Windows 代码签名证书。

## 版本号 & 发版流程
版本随 `package.json` 的 `version`。一次发版三步，做完两条 `/releases/latest/download/` 永久链即生效：

```bash
# ① 本机签名打 dmg
npm run dist                                              # → release/Quickly-macOS.dmg
# ② 建正式 Release + 传 dmg(此 push tag 同时触发 CI)
gh release create vX.Y.Z --target main --title "vX.Y.Z" --notes "…" release/Quickly-macOS.dmg
# ③ CI 自动打 Quickly-Windows.exe 并附到同一 Release(几分钟)
```

> ⚠️ 必须是**正式 Release**(非 draft / 非 prerelease)，`/latest` 才认。
