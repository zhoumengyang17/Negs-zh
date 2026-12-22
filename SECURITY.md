# 安全策略

## 报告漏洞

Negs-zh 发布的是 Windows 桌面应用的非官方简体中文构建及源码汉化覆盖。若你发现可能影响用户设备、隐私或构建完整性的安全问题，请**不要**公开提交 Issue。

请通过 GitHub 的私密漏洞报告功能提交（仓库页 **Security → Report a vulnerability**），或通过 [GitHub 私信 @zhoumengyang17](https://github.com/zhoumengyang17) 联系维护者。请尽量包含：

- 受影响的版本（Release 标签或 commit）；
- Windows 版本与运行方式；
- 复现步骤与影响说明；
- 如涉及二进制，请附上文件 SHA-256，并避免附带个人照片或隐私素材。

## 支持范围

- 仅支持最新 Release 与 `main` 分支最新提交。
- 上游 Negs 程序本身的安全问题请同时报告给 [noahhaasis/negs](https://github.com/noahhaasis/negs)。
- 第三方胶片 / 相纸 / 光谱数据与大模型无关的许可问题，请参考 [LICENSE](LICENSE) 与上游项目说明。

## 下载与校验

- Windows 可执行文件**未做代码签名**。请只从本仓库的 [Releases](https://github.com/zhoumengyang17/Negs-zh/releases) 下载，并核对 README 中的 SHA-256。
- 请保持 `Negs.exe`、三个 `spektrafilm*.exe` 与 `data` 文件夹来自同一个便携包，不要混用不同版本。