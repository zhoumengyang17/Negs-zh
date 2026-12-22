# 更新日志 / Changelog

## 0.21.0.2 — 2026-12-22

逆向初始版：使用 REA 对上游官方原版 Negs 完成逆向核对，并在 `d3d6a6e` 基线上完成源码层全面简体中文汉化与审查修复。

### REA 逆向基线与全面汉化

- 使用 REA（Ghidra 12.2）逆向官方原版 `Negs.exe` 0.20.3（SHA-256 `932beda83eb1b561481b8277e7ef684176f96e8cda421f9ed96353d82f5dd51d`）：35,112 个过程、10,269 条 defined strings，并对 `.rdata`/`.data` 原始字节补扫约 26,855 条字符串；用 REA 7.1.0 `inspect-artifact` 检查官方原版 0.21.0（SHA-256 `55b64fa841da5858ab211f3f0762fd84ec6a0b66d43bf3ccde1700e37bca84ee`），核对新增 945 条可打印串、64 条 UI-like 候选并全部中文化。逆向对象严格限定为官方原版，不含任何本地修改版二进制。
- 新增 [`docs/reverse-engineering-0.21.0.md`](docs/reverse-engineering-0.21.0.md)，保留 [`docs/reverse-engineering-0.20.3.md`](docs/reverse-engineering-0.20.3.md) 历史报告不覆盖。
- 新增 `localization/dict/zh-extra-17.json`（12 条）；`gen_zh.py` 新增命名/位置占位符 `{name}` / `{}` 模板匹配与 `tf()` / `tfv()` 校验、3 个单测；补齐 `negs-library`、`negs-app`、Windows 无障碍名与「重置 + 英文」菜单等残留英文；汉化 `spektrafilm-cli` / `spektrafilm-native` 用户可见输出与错误，并重新编译三个 helper。
- 首次用 REA 0.21.0 基线完成源码层原生汉化构建与实机逐屏验收，更新 `docs/assets` 5 张截图。

### 全面审查与复查修复

- 修完全面审查的 14 项 P1/P2/P3 问题：Choice 下拉读取 ComboBox 项后经 `zh::tr` 翻译并转义 `&`；重写 `menu_text()` 保留 `&X` 助记键并支持 `Alt+F` 等；状态栏右键、胶片菜单分组/标题中文化；`d2d` 新增中文度量接口（页签、按钮、预设空态、设置标题、批量导出、打印面板按中文宽度布局）；占位符模板接入删除预设、预设名校验/读屏、文件夹失败提示、批量命名与 Windows 保留名；新增 `zh-extra-18.json` 补齐动态英文；无障碍/窗口文本/读屏/托盘动作全部中文化；状态栏复制逐 Span 与窗口文本一致；用户数据（预设/胶片/相纸/文件名/标题栏）保持原文；导出摘要改为自然中文语序；统一中文标点、空格与折行规则，补齐滤镜菜单「RAW 照片」等。
- 复查收尾 3 项：照片菜单旗标 `Pick` 由「选取」统一为「精选」；折叠提示「隐藏 镜头模糊」→「隐藏镜头模糊」；页签单项重置「重置 边框」→「重置边框」。

### 术语统一与上游修复

- 按上游官方 `web/locales/zh-CN.js`（578 条）、`README.zh-CN.md`、Android 中文词表与官网统一 40 余处术语（预处理、放印平衡、相纸显影/相纸曲线/纸基、滤色镜、DIR 成色剂、镜头柔光、电影印片纸、高/低感光层伽马、Negs 自制胶片、纯色、拍摄时设置等）；修复 `Paper`（相纸/纸白）与 `Original`（原始比例/原始尺寸/原图）上下文冲突；裁剪方向改为「横向 / 纵向」。
- **Issue #45（颗粒下限）**：新增 overlay `crates/spektrafilm-core/src/grain.rs`，`grain_curves()` 按每个子层×通道减去跨曝光网格密度下限，修复 Fujifilm Superia 200 中间调偏绿偏黄与 LomoChrome 等亮度偏移，新增 `grain_layers_subtract_their_own_density_floor` 测试。
- **Issue #61（Windows 只读目录属性）**：`negs-library/library.rs::can_write` 在 Windows 上允许带 `ReadOnly` 外壳属性的目录写入，新增 `read_only_folder_attribute_does_not_block_ratings` 集成测试并实机评分验证生成 `.negs` 侧车。
- 上游 v0.22.0/v0.22.1 已改用 GPUI 新前端；本仓库继续维护 0.21 经典 Win32 基线，不跨大版本升级。

### 测试、构建与发布

- 自动化测试：`cargo test --locked --workspace` **558 passed / 0 failed / 6 ignored**；`cargo test --locked --manifest-path windows/Cargo.toml` **40 passed / 0 failed**；`gen_zh.py --check` 与仓库自检 6 项通过。
- overlay **74 个 `.rs` 文件**（相对 `d3d6a6e` 全部 74 个有差异）；补丁 **586,604 字节**，SHA-256 `cca2299306dd9424ac7df4feff408ba0d7471cff21012d8ac8aded8c431f3134`，在纯净上游 `d3d6a6e` 上通过 `git apply --check`。
- 构建：`Negs.exe` 19,164,672 字节 / SHA-256 `8fda33fcd4b4bea9f4f34cba1b01e4fe38310a1f2e77f3d051a1ccd4cf6ebbe4`；`spektrafilm.exe` 19,421,184 / `93c72ff65ba224389273efd9ab913af7432d1c51c377db6fcaffb428b22f4bbf`；`spektrafilm-f64.exe` 19,435,008 / `c08cd399a5a212bd6db41d775f618ab53aabe31cab65dc921fada144637a5e5e`；`spektrafilm-native.exe` 20,678,144 / `61298babd75385158316b178595c2e092f84d3619213e66104b0afbb27bb197c`。
- 便携包 `Negs-zh-0.21.0-windows-x64-portable.zip`：114,173,802 字节，SHA-256 `f8c4d960989285a524e8259e5bcdc3e610ea567111feca263616d0dc6fed1322`。
- 源码包 `Negs-zh-0.21.0-source.zip`：128,308,829 字节，SHA-256 `9f9d59919e7e426b9fe7d65cabc25227614b0ed151daf4cd528eb8c5da815f78`。
- GitHub Release：`v0.21.0.2`。

## 0.21.0.1 — 2026-12-19

直接源码级汉化初版（REA 完整逆向核对之前）：

- 词表 1308 条，46 个源文件源码级汉化；补译 13 处遗漏字符串，修复裁剪状态栏 `Original`。
- 同步上游 `d3d6a6e` 的 v0.21.0 之后改动并重新编译四个可执行文件。
- 随后补齐仓库发布标准化：GitHub Actions CI、`tests/test_repo.py`、`gen_zh.py --check`、GitHub Pages 项目主页与 Issue/PR 模板。

## 上游版本

- `v0.21.0`（2026-11-30，pre-release）：Athanor 2026（Beta 2）光谱上采样、Agfa Print CP30、Android 平板横屏 inspector、macOS 亮度匹配缩略图修复、滑块重置位置修复（#33）等。
- `main` @ `d3d6a6e`（2026-12-08）：Fix solid border deserialization for Android export (#47)；期间含设置「维护」页、Film Borders、大文件夹性能等改动。