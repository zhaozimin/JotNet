# JotNet 两平台发布

## 唯一主仓

源码、测试和 Release 均在 `zhaozimin/JotNet`。
旧仓 `zhaozimin/Quickly-for-Obsidian` 归档，只保留迁移前历史。
合并采用源码快照。旧私有历史不进入公开主仓。

## 平台边界

| 平台 | 工程根目录 | 版本文件 | 正式产物 |
|---|---|---|---|
| macOS | 仓库根目录 | package.json | release/JotNet-macOS.dmg |
| Windows | windows/ | windows/Cargo.toml | windows/dist/JotNet-v<版本>-Windows-Portable.zip |

npm 只构建 macOS。Cargo 只构建 Windows。
两平台独立持有依赖、界面资源和版本号。
发布说明分别列出两平台版本，不能用单个平台版本代表全部产物。

## 固定下载名

- macOS: `JotNet-macOS.dmg`
- Windows: `JotNet-Windows-Portable.zip`

官网下载链接：

- https://github.com/zhaozimin/JotNet/releases/latest/download/JotNet-macOS.dmg
- https://github.com/zhaozimin/JotNet/releases/latest/download/JotNet-Windows-Portable.zip

每个正式 Release 必须同时附两个文件。
只更新一个平台时，另一个平台沿用上次发布文件。
GitHub latest 只引用最新正式 Release，缺失文件会使对应下载失败。

## macOS 构建与签名

```bash
npm ci
npm test
npm run dist
codesign --force --sign "Developer ID Application: Zimin Zhao (NNB86K8P8S)" --timestamp release/JotNet-macOS.dmg
codesign --verify --deep --strict release/mac-arm64/JotNet.app
codesign --verify release/JotNet-macOS.dmg
```

当前正式目标为 Apple Silicon arm64。
签名配置位于 package.json 的 build.mac；凭据不入仓。

公证可用时执行：

```bash
xcrun notarytool submit release/JotNet-macOS.dmg --keychain-profile quickly-notary --wait
xcrun stapler staple release/JotNet-macOS.dmg
xcrun stapler validate release/JotNet-macOS.dmg
```

Apple 团队协议审核期间，公证接口会拒绝请求。
账号持有人允许跳过公证时，Release 必须注明已签名、尚未公证。

## Windows 构建

```bash
cd windows
scripts/release.sh
```

脚本独立执行 Rust 测试、clippy、GNU 交叉编译和 ZIP 打包。
前置工具见 windows/README.md。Windows 暂无代码签名。
用户指定现成 ZIP 为发布依据时，原样上传，不用重新构建文件替换。

## 创建 Release

1. 核对两平台测试、版本和安装包哈希。
2. 把源码提交推送至 JotNet 的 main。
3. Windows ZIP 复制为固定名；源文件保持原样。
4. 创建草稿 Release，同时上传两平台安装包与 SHA256SUMS.txt。
5. 发布正式 Release，并设置为 latest。
6. 验证永久下载链接、资产哈希和官网两个按钮。

仓库 tag 使用 `mac-v<版本>-win-v<版本>` 标识这一组产物。
原有 Release 与 tag 保留，不覆盖历史资产。

[PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
