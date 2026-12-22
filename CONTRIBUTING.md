# 贡献指南

感谢参与 Negs-zh 的汉化与维护！本仓库是非官方简体中文版，仅处理 **Windows 界面汉化** 与汉化工具链，不修改显影算法、渲染或导出行为。上游程序问题请提交到 [noahhaasis/negs](https://github.com/noahhaasis/negs)。

## 报告问题

- 翻译遗漏 / 翻译错误：请使用 Bug Report 模板，附上界面截图、出现位置（窗口 / 菜单 / 设置页）与期望译文。
- 汉化构建问题：请说明上游提交号、Rust / MSVC 版本与完整报错。
- 安全问题：不要公开提交 Issue，按 [SECURITY.md](SECURITY.md) 私下联系。

## 修改词表或汉化源码

1. 词典位于 `localization/dict/`：`zh-map.json` 为展示层词表，`zh-extra-*.json` 为补充词条。
2. 修改词表后必须重新生成 `zh.rs` 并提交生成结果：

   ```bash
   python localization/tools/gen_zh.py
   python localization/tools/gen_zh.py --check
   python -m unittest discover -s tests -v
   ```

3. 直接修改 `localization/overlay/` 中的 Rust 源文件时，请同步更新 `negs-zh-d3d6a6e.patch`（仅对应上游基线 `d3d6a6e`）并在说明中写清原因。
4. 不要在词表中翻译胶片 / 相纸 / 品牌 / 色彩空间等专有名词；不要修改内部标识符、路径或文件名。

## 提交 PR

- 保持改动聚焦，一次 PR 处理一个主题。
- 附上本地测试结果：`gen_zh.py --check`、`python -m unittest discover -s tests -v`。
- 界面文字改动请附修改前后截图（Windows 实机）。
- 更新 `CHANGELOG.md` 的对应版本段落。
- 不要在文档或脚本中写入个人机器上的绝对路径（如 `D:\...`、`C:\Users\...`）。

## 许可

提交贡献即表示同意按 [GPL-3.0-only](LICENSE) 授权你的贡献。上游 Negs 及其组件版权归原作者所有；本仓库与上游项目无隶属关系。