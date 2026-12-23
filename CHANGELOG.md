# 更新日志 / Changelog

## 0.21.0.3 — 2026-12-23

在 0.21.0.2 基础上更新：完成全盘审查与 #20 区域导出加固，并更新官方中文术语、上游问题修复与预览颗粒缩放。

### 全盘审查与 #20 区域导出加固

- **#20 区域导出路径判定修正**：`export_tiled_to_file` 新增 `regional_crop_for(source, working, crop)`，仅当 working 超过 128 MP、`working != source`（确需重采样）、裁切角度为 0、裁切输出面积 ≤128 MP 时才走 `ScaledRegion`；修正源图本身 >128 MP 且无裁切时的 `expect` panic 风险，以及带角度 straightened crop 误入轴对齐路径的问题。
- **区域采样与整帧逐位一致**：`ExportSource::ScaledRegion::extract_rect` 由固定 4 tap 的 f64 `cubic_weight` 重写为先纵向、再横向的 f32 可分离 Catmull–Rom，使用与整帧 `resize::catmull_rom` 相同的支持范围、缩小低通、边缘归一化与分步舍入。`resize.rs` 新增公共 `catmull_rom_tap`、`catmull_rom_taps_in_range`、`catmull_rom_source_range` 供两条路径共用；新增 `scaled_region_matches_whole_frame_catmull_rom_bit_for_bit` 逐位比对测试。
- **裁切边界空间滤波上下文**：区域 grid 不再只覆盖 crop 本身，而用 `required_halo(&pipeline, work_w, work_h, max_halo)` 把渲染区域向四周扩展并 clamp 到虚拟帧，输出累加只复制原 crop 区域；`TiledPrep` 在扩展区域上构建，避免 crop 边界缺失 grain/halation/blur 邻域。自动曝光测光改为在替换源前使用原始整图 `metering_preview()`，避免只测小 patch。
- **超大尺寸校验顺序与边界**：`image_size::resolve` 提前校验 `addressable`，仅在 addressable 时计算 `region_crop`，避免 f64 超大尺寸先转 `u32` 再验证；新增非放大 straightened crop 的 >128 MP 源图被正常接受的回归测试（如 `(16000, 9000)`、目标 15500、带角度裁切）。新增区域测试 2 项，合计本轮新增 3 项。
- **实机复核**：部署版 `Negs.exe` 正常启动并打开照片（窗口标题 `002_04.jpg - Negs`，响应正常）；部署版 `spektrafilm-native.exe` GPU 实测 #20：1600×1067 测试图、0.2% 裁切、目标 600 px → 输出 600×400、1 个 tile、约 165 ms；同一请求带 1° 角度时安全返回 128 MP 上限错误而不 panic。

### 上游修复与本地化更新

- **官方中文词表与术语统一**：对照上游 v0.22.1 官方中文词表（600 条）修订「匹配原图亮度」、曝光起始提示与 Fotufilm 说明；统一「预处理」「放印平衡」「纯色」「拍摄时设置」等内嵌旧译，并清除「预调」「实色」「平衡放印」「来自数据表」「内置胶片」等残留。
- **上游 Issue #49（RAW 高光裁切与饱和蓝区黑斑）**：合入 `36631dce`，新增传感器域高光重建（inpaint opposed，demosaic 前执行），新增 `highlights.rs` / `highlights/tests.rs` 与跨全幅/分带/分块路径一致性测试。
- **上游 Issue #51（内置 profile 密度曲线层轴顺序）**：合入 `61d68ec5`，修正 28 个内置 profile 的 `density_curves_layers` 轴顺序，补 `profile.rs` 防回归测试并同步两个生成脚本。
- **方向修正**：Windows WIC 缩略图 EXIF 5/7 改为先翻转后旋转（新增单测）；富士 RAF 内嵌预览解析 APP1 `Exif\0\0` 方向标签（新增 `finds_raf_preview_and_app1_orientation`）。
- **上游 Issue #50（GFX100 RAW 回退）**：合入 rawler `0cbf7ae3`、`dcc8b300`，手工适配 `833b374c`/`7074d475`；`develop_rawler_with` 先 unpack 再 develop，metadata 显影失败或 panic 时 reopen 并以 `LibRaw` 重试，`bounded.rs` 与紧凑/方向提取路径捕获 panic 后回退；新增 Bayer DNG 夹具与三项回退测试。
- **预览颗粒缩放 `44d93f39`**：新增 `spektrafilm-model/src/preview_scale.rs`，颗粒噪声增益、扫描 USM/模糊、颗粒模糊/USM、眩光粗糙度/模糊、扫描仪镜头模糊/USM 半径统一按预览/整帧比例缩放，并贯穿 GPU/CPU/分块导出；新增 `preview_scale` 集成测试 3 项。
- **上游 Issue #20（裁切区域高倍放大导出）**：`image_size::resolve` 允许轴对齐裁切且裁切输出 ≤128 MP 时虚拟工作帧超过 128 MP；`tiled_export.rs` 新增 `ScaledRegion`、虚拟全局坐标 `TileGrid::plan_region` 与 12 MP 预览上限，只按裁切输出尺寸分配累加器；新增 `crop_enlarged_past_the_whole_frame_limit_develops_only_the_crop_region`。
- **#62 防护与 `94e9d025` 适用部分**：`unpack_raw` 对 `rawler::decode` 捕获 panic 后回退 LibRaw，新增解码 panic 测试；`embedded_preview.rs::jpeg_at` 增加长度边界与 `checked_add` 加固。未下载到小米 DNG 样本，若根因是挂起而非 panic 则此防护不覆盖。
- **明确不适用**：lab scanner `3708ae7f` / `6ac57bfb` 依赖 0.22 新增 `lab_scan` 模块（0.21 基线无对应功能/UI/shader/参数），如实不纳入。

### 测试、构建与发布

- 自动化测试：`cargo test --locked --workspace` **585 passed / 0 failed / 6 ignored**；`cargo test --locked --manifest-path crates/negs-app/Cargo.toml` **274 passed / 0 failed / 2 ignored**；`cargo test --locked --manifest-path windows/Cargo.toml` **40 passed / 0 failed**；`gen_zh.py --check`（1411 条精确映射 + 82 个命名模板）与 `python -m unittest discover -s tests -v` 6 项通过。
- 词表与补丁：词表保持 **1411 条精确映射 + 82 个命名模板**；overlay **129 个文件**（99 个 `.rs`、28 个 `data/profiles/*.json`、2 个 `tools/film_profiles/*.py`；相对 `d3d6a6e` 实际差异 129 个）；补丁 **4,607,594 字节**，SHA-256 `c8c4f277d7098cdf6ea5beb96ce2dc0606cb53473511ac4efaf8c4f9705d99d0`，在纯净上游 `d3d6a6e` 上通过 `git apply --check`。
- 构建：`Negs.exe` 19,197,952 字节 / SHA-256 `2925638da7689869b7eb4e07c141db2feda3ab79a3a0169f5c3e2e3a7f127bc6`；`spektrafilm.exe` 19,607,552 / `897d0cdfa4007723b541c0e26b486116b6a888b80c63b15912eb1dfda69a3369`；`spektrafilm-f64.exe` 19,620,864 / `80d95752cf23698c0615240d4095e5f41884ba97aba36ed2c7869bda55090f79`；`spektrafilm-native.exe` 20,906,496 / `5e4448dfe1ec80a4cab4d8d6ee89dfed46e1e872b34fa03d7968394a1b0a32ef`。
- 便携包 `Negs-zh-0.21.0-windows-x64-portable.zip`：114,394,814 字节，SHA-256 `c153210361f3c8ea33eabb5253eb1e94ade0e89a769de49974038465a05bce0a`。
- 源码包 `Negs-zh-0.21.0-source.zip`：128,352,924 字节，SHA-256 `dac0026ed6cc2f48a3b66452ac4093a3c0da4ecaea7471aaa1b1b08436c0f39e`。
- 实机验证：启动部署版 `Negs.exe` 加载现有照片，中文主窗口正常显示并正常退出；部署版 `spektrafilm-native.exe` 完成上述 #20 区域导出与角度拒绝实测；界面文案较上一版无改动，`docs/assets` 5 张截图沿用现有实机截图。
- GitHub Release：`v0.21.0.3`。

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