# 汉化方法与验证说明

本仓库对 Negs Windows 版的汉化是**源码层原生汉化**，不依赖系统语言设置；以界面文本汉化为主，另合入上游已确认的 bug 修复（Issue #45 颗粒密度下限、#61 Windows 只读目录属性、#49 RAW 高光裁切与饱和蓝区黑斑、#51 内置 profile 密度曲线层轴顺序、#50 GFX100 RAW 回退、#20 轴对齐裁切区域高倍放大导出、预览颗粒缩放 `44d93f39`、#62 rawler 解码 panic 回退 LibRaw，以及富士 RAF APP1 方向与 Windows WIC EXIF 5/7 方向修正），不改变其它渲染与导出行为。2026-12-23 全盘审查另加固了 #20 区域导出的路径判定、f32 精确采样、边界 halo 上下文与整图测光。

## 对应上游

- 仓库：<https://github.com/noahhaasis/negs>
- 基线提交：`d3d6a6ea26696e30e3494fb491b8285bb7a37c5f`（2026-12-08，`main`）
- 上游最新 release：`v0.21.0`（2026-11-30，pre-release）；`main` 在其后领先 265 个提交。截至 2026-12-22 上游已发布 `v0.22.0` / `v0.22.1`（Windows 改用 GPUI 新前端，与 `d3d6a6e` 相差约 174 个提交）；本仓库仍锁定 `d3d6a6e` 的 0.21 经典 Win32 基线，未跨大版本升级。
- 许可：GPL-3.0-only。本仓库的修改同样以 GPL-3.0-only 发布。

## 汉化架构

1. **展示层词表** `windows/src/ui/zh.rs`
   - 由 `localization/tools/gen_zh.py` 从 `localization/dict/zh-map.json` 和 `zh-extra-*.json` 生成，共 1411 条精确映射 + 82 个命名模板。
   - 词表支持命名占位符 `{name}` 与位置占位符 `{}` 模板匹配（如 `撤销 {step}`、`{count} 张照片`），生成的 `zh.rs` 同时提供 `tf()` / `tfv()` 查表辅助函数；模板中占位符数量与顺序不匹配时不会被误用。
   - 绘制层在 `draw.rs`（`Painter::text` / `label`）、`d2d.rs`（文字布局）等入口调用 `zh::tr(text)` 查表；未命中的文本原样返回。
   - 内部标识符、路径、文件名不经过词表，避免误翻。
2. **菜单与动态文案**
   - `windows/src/ui/mod.rs` 的 `menu_text()` 负责带快捷键的菜单文本、`Undo `/`Redo ` 前缀拼接（如「撤销 更改调整\tCtrl+Z」）以及 `&` 助记符剥离。
   - 菜单构建处（`mod.rs`、`library.rs`、`presets.rs`）用 `menu_text()` / `wide()` 包裹。
3. **源码内嵌译文**
   - overlay 共 129 个文件：99 个 `.rs`、28 个 `data/profiles/*.json` 与 2 个 `tools/film_profiles/*.py`（相对基线全部 129 个均有差异）中的用户可见字符串（对话框、提示、状态、帮助、错误信息、共享 crate、helper 输出与测试断言等）直接译成中文；部分格式化文案（如 `裁剪 · {} · {} × {} px`、亮度匹配提示）在格式化后查表或对参数调用 `zh::tr`。新增的 RAW 回退、预览颗粒缩放与区域显影导出代码保持原有英文内部标识符，不新增界面文案。
4. **帮助文本**
   - 上游帮助条目以英文句子为键；新的帮助句子（如 Athanor 2026 的光谱上采样说明）加入词表后由 `zh::tr` 翻译显示。

## 词表文件

| 文件 | 说明 |
|---|---|
| `dict/zh-map.json` | 基础词表（界面标签、设置项、菜单等） |
| `dict/zh-extra-1.json` … `zh-extra-18.json` | 分批补充的词表（对话框、提示、帮助长文本、新版本新增句子等；`zh-extra-16.json` 为 0.20.3 逆向审计补全的 66 条，`zh-extra-17.json` 为 0.21.0 核对与模板机制补充的 12 条，`zh-extra-18.json` 为 0.21.0.3 审查修复补充的动态文案） |
| `tools/gen_zh.py` | 合并词表、补充大写标题形式、识别命名/位置占位符模板并生成 `zh.rs` |
| `overlay/windows/src/ui/zh.rs` | 生成结果（1411 条精确映射 + 82 个模板），构建时使用 |

重新生成词表：

```powershell
python localization\tools\gen_zh.py
# 输出 localization\overlay\windows\src\ui\zh.rs
```

## 迁移到上游新版本

1. 取上游目标提交的源码树。
2. 覆盖汉化文件：`localization\apply.ps1 -NegsDir <上游检出目录>`（等价于把 `localization/overlay/` 下的 129 个文件按路径覆盖过去）。
   - 也可以使用 `git apply localization/negs-zh-d3d6a6e.patch`（仅适用于 `d3d6a6e` 基线）。
3. 编译并检查是否出现新的未汉化英文：
   - 运行程序逐页检查（主界面、五个菜单、裁剪、设置各页）；
   - 检查源码中新增的英文界面字面量，按需加入 `dict/zh-extra-*.json` 或源文件。

## 0.21.0.3 更新记录（2026-12-23）

### 代码审查与区域导出修复

- **#20 区域导出路径判定**：`export_tiled_to_file` 新增 `regional_crop_for(source, working, crop)`，仅当 working 超过 128 MP、`working != source`、crop 角为 0 且 crop 输出 ≤128 MP 时走 `ScaledRegion`，修正 >128 MP 源图无裁切时的 panic 风险与带角度 straightened crop 误入轴对齐路径的问题。
- **区域采样逐位一致**：`ScaledRegion::extract_rect` 改为先纵向再横向的 f32 可分离 Catmull–Rom，共用 `resize.rs` 公共 tap 计算；新增 `scaled_region_matches_whole_frame_catmull_rom_bit_for_bit` 逐位一致测试。
- **边界空间滤波上下文与测光**：区域渲染按 `required_halo` 扩展并 clamp 到虚拟帧，`TiledPrep` 在扩展区域构建，输出只拷贝 crop 区域；自动曝光测光改用替换源前整图 `metering_preview()`。
- **超大尺寸地址校验**：`image_size::resolve` 提前校验 `addressable`，仅在 addressable 时计算 `region_crop`，并新增非放大 straightened crop 的 >128 MP 源图接受测试；区域测试合计新增 3 项。

### 上游核查与修复

- 通过 `gh api` 复核 `noahhaasis/negs` 全部 Issues（#50、#20、#62 等）与提交；下载上游 v0.22.1 全量源码包到本地对照，并在 `round2`/`round3` 保存补丁与 issue JSON。截至核对时上游仍无 #62 的新修复；小米 DNG 的 Dropbox 样本因 DNS/TLS 网络限制未能下载，无样本可复现，只能对 rawler decode panic 做回退防护。
- **官方中文词表与术语统一**：对照上游 v0.22.1 官方中文词表（600 条）修订「匹配原图亮度」、曝光起始提示与 Fotufilm 说明；统一「预处理」「放印平衡」「纯色」「拍摄时设置」等内嵌旧译，清除「预调」「实色」「平衡放印」「来自数据表」「内置胶片」等残留。
- **上游 Issue #49**：`crates/spektrafilm-io/src/highlights.rs` 与 `highlights/tests.rs` 新增传感器域高光重建（inpaint opposed，demosaic 前执行），更新 `bounded.rs`、`lib.rs`、`white_balance.rs`，测试 `reconstructed_highlights_match_across_full_banded_and_tiled_paths`。
- **上游 Issue #51**：`profile.rs` 防回归测试 + 28 个 `data/profiles/*.json` 轴顺序修改 + `tools/film_profiles/{neutralise_positive.py,pipeline.py}` 修正。
- **Windows WIC EXIF 5/7**：`thumbnail.rs::transform` 按 WIC 先 flip 后 rotate 的顺序把 5 改为 Rotate270+FlipH、7 改为 Rotate90+FlipH，新增方向映射单测。
- **RAF APP1 方向**：`embedded_preview.rs` 解析 RAF 内嵌 JPEG APP1 `Exif\0\0` 方向（1–8），修复竖拍 RAF 预览/缩略图方向，新增 `finds_raf_preview_and_app1_orientation`。
- **上游 Issue #50**：rawler 上游 `0cbf7ae3`（RAF metadata crop 越界检查）、`dcc8b300`（`Rect::try_adapt`/default crop 越界报错而非 panic）应用到 `vendor/rawler`；`spektrafilm-io` 按 `833b374c`/`7074d475` 手工适配：新增 `LibRawUnpack`、`unpack_raw`、`develop_or_retry_with_libraw`、`catch_panic`，rawler metadata 显影失败/panic 时 reopen 并以 `libraw::Metadata::LibRaw` 重试；`bounded.rs` 加载器、紧凑帧、方向提取捕获 panic 回退；新增 Bayer DNG 夹具与三项测试。
- **预览颗粒缩放 `44d93f39`**：新增 `spektrafilm-model/src/preview_scale.rs`；`grain.rs` 增加 `scan_usm`/`scan_blur`/`pixel_scale`/`preview_particles` 与 `noise_gain^-2` 粒子数补偿；`spektrafilm-core` 在颗粒模糊/USM sigma、眩光粗糙度/模糊、镜头模糊、USM 半径与分块 halo 按 `pixel_scale` 缩放，GPU/CPU/导出贯通；新增 `tests/preview_scale.rs` 3 项测试。
- **上游 Issue #20（裁切后大倍率放大）**：`image_size.rs::resolve` 允许轴对齐 crop 且裁切输出 ≤128 MP 的虚拟帧超过 128 MP（straightened crop 仍 `TooLarge`）；`tiled_export.rs` 新增 `ExportSource::ScaledRegion` + Catmull-Rom 直接采样虚拟工作帧、虚拟坐标 tile 规划与 crop 本地 f32 累加器；预览端超大虚拟帧按 12 MP 上限；新增 `crop_enlarged_past_the_whole_frame_limit_develops_only_the_crop_region` 测试并更新 `model.rs` 尺寸回退测试断言。
- **#62 防护与 `94e9d025`**：`unpack_raw` 对 `rawler::decode` 捕获 panic 并回退 LibRaw，新增 `RAWLER_DECODE_HOOK` 与解码 panic 测试；仅移植 `embedded_preview.rs::jpeg_at` 的 `len < 2` 与 `checked_add` 加固；CR3 THMB/PRVW 与 macOS ImageIO/cloud-placeholder 未移植。真正挂起类问题因缺样本未验证。
- **明确不适用**：lab scanner `3708ae7f`/`6ac57bfb` 依赖 0.22 新增 `lab_scan` 模块（0.21 基线没有对应模块、字段、UI 参数或 shader），如实不纳入。

### 验证结果

| 项目 | 结果 |
|---|---|
| 词表/自检 | 1411 条精确映射 + 82 个命名模板；`gen_zh.py --check`、`tests/test_repo.py` 6 项通过 |
| overlay/补丁 | **129 个文件**（99 `.rs` + 28 profile JSON + 2 Python；相对 `d3d6a6e` 全部 129 个有差异）；补丁 4,607,594 字节，SHA-256 `c8c4f277d7098cdf6ea5beb96ce2dc0606cb53473511ac4efaf8c4f9705d99d0`，纯净基线 `git apply --check` 通过 |
| 自动化测试 | `cargo test --locked --workspace` 585 passed / 0 failed / 6 ignored；`negs-app` 274 passed / 0 failed / 2 ignored；`windows` 40 passed / 0 failed |
| 实机验收 | 部署版 `Negs.exe` 启动加载 `002_04.jpg` 正常退出；部署版 `spektrafilm-native.exe` GPU 实测 1600×1067 + 0.2% 裁切 + 600 px：导出 600×400、1 tile、约 165 ms；带 1° 角度时返回 128 MP 上限错误而不 panic |
| 构建产物 | `Negs.exe` 19,197,952 字节；`spektrafilm-native.exe` 20,906,496；`spektrafilm.exe` 19,607,552；`spektrafilm-f64.exe` 19,620,864（完整哈希见 CHANGELOG） |
| 截图 | 界面文案无改动，`docs/assets` 5 张 PNG 沿用现有实机截图 |

## 0.21.0.2 逆向初始版记录（2026-12-22）

使用 REA 对上游官方原版 `Negs.exe` 完成逆向基线核对，并完成源码层全面简体中文汉化与审查修复。

### REA 逆向审计

- 使用 REA（Ghidra 12.2）逆向**官方原版** `Negs.exe` 0.20.3（SHA-256 `932beda83eb1b561481b8277e7ef684176f96e8cda421f9ed96353d82f5dd51d`）：35,112 个过程、10,269 条 Ghidra defined strings，另对 `.rdata`/`.data` 原始字节扫描补出约 26,855 条字符串。与源码字面量、词表三方对账后新增 `dict/zh-extra-16.json`（66 条），补齐绕过绘制层的原生菜单/控件/窗口标题文案与硬编码动态文案，并把 `negs-library` 的删除确认、侧车说明、筛选句子及此前漏归档的 `filter.rs` 纳入 overlay。
- 用 REA 7.1.0 `inspect-artifact` 检查官方原版 0.21.0（SHA-256 `55b64fa841da5858ab211f3f0762fd84ec6a0b66d43bf3ccde1700e37bca84ee`），核对新增 945 条可打印串、64 条 UI-like 候选并全部中文化。逆向对象严格限定为官方原版、不含任何本地修改版二进制；报告见 [`reverse-engineering-0.20.3.md`](reverse-engineering-0.20.3.md) 与 [`reverse-engineering-0.21.0.md`](reverse-engineering-0.21.0.md)。

### 汉化补全与审查修复

- 新增 `dict/zh-extra-17.json`（12 条），`gen_zh.py` 支持命名/位置占位符模板；`zh.rs` 生成至 **1399 条精确映射 + 82 个命名模板**。补齐 `negs-library`、`negs-app`、Windows 无障碍名与「重置 + 英文」菜单等残留英文，汉化并重编 `spektrafilm.exe`、`spektrafilm-f64.exe`、`spektrafilm-native.exe` 用户可见输出与错误。
- 修复全面审查 14 项 P1/P2/P3 问题：Choice 下拉读取 ComboBox 项后经 `zh::tr` 翻译并转义 `&`；重写 `menu_text()` 保留 `&X` 助记键；状态栏右键、胶片菜单分组/标题中文化；`d2d` 新增中文度量接口适配中文宽度布局；占位符模板覆盖删除预设、预设名校验/读屏、文件夹失败提示、批量命名与 Windows 保留名；新增 `zh-extra-18.json` 补齐动态英文；无障碍/窗口文本/读屏/托盘动作全部中文化；状态栏复制逐 Span 与窗口文本一致；用户数据保持原文；导出摘要改为自然中文语序；统一标点、空格与折行规则。复查收尾「精选」「隐藏镜头模糊」「重置边框」3 项。
- 按上游官方 `web/locales/zh-CN.js`（578 条）、`README.zh-CN.md`、Android 中文词表与官网统一 40 余处术语，并解决 `Paper`（相纸/纸白）与 `Original`（原始比例/原始尺寸/原图）上下文冲突。
- **Issue #45（颗粒下限）**：`crates/spektrafilm-core/src/grain.rs` 中 `grain_curves()` 按子层×通道减去跨曝光网格最小密度下限，新增 `grain_layers_subtract_their_own_density_floor` 测试。
- **Issue #61（Windows 只读目录属性）**：`crates/negs-library/src/library.rs::can_write` 在 Windows 允许带 `ReadOnly` 外壳属性的目录写入，新增 `read_only_folder_attribute_does_not_block_ratings` 测试并实机评分验证生成 `.negs` 侧车。

### 验证结果

| 项目 | 结果 |
|---|---|
| 词表/自检 | 1411 条精确映射 + 82 个命名模板；`gen_zh.py --check`、`tests/test_repo.py` 6 项通过 |
| overlay/补丁 | **74 个文件**（73 个修改 + `windows/src/ui/zh.rs`，含新增 `grain.rs`）；补丁 586,604 字节，SHA-256 `cca2299306dd9424ac7df4feff408ba0d7471cff21012d8ac8aded8c431f3134`，纯净基线 `git apply --check` 通过 |
| 自动化测试 | `cargo test --locked --workspace` 558 passed / 0 failed / 6 ignored；`windows` 40 passed / 0 failed |
| 实机界面 | 主界面、五个菜单、裁剪面板、设置各页、状态栏、预设/导出对话框与读屏文本均为中文；只读目录属性下评分成功生成 `readonly-test.png.negs` |
| 构建产物 | `Negs.exe` 19,164,672 字节；`spektrafilm-native.exe` 20,678,144；`spektrafilm.exe` 19,421,184；`spektrafilm-f64.exe` 19,435,008（完整哈希见 CHANGELOG） |
| 截图 | `docs/assets` 5 张 PNG 为初始版实机截图 |

## 0.21.0.1 直接汉化初版记录（2026-12-19）

REA 逆向核对之前的首个公开简体中文版，采用直接源码内嵌汉化：词表 1308 条 + 46 个源文件源码级汉化，补译 13 处遗漏字符串并修复裁剪状态栏 `Original`；同步上游 `d3d6a6e` 之后的 v0.21.0 改动并重新编译四个可执行文件。随后补齐 GitHub Actions CI、`tests/test_repo.py`、`gen_zh.py --check`、GitHub Pages 项目主页与 Issue/PR 模板。

## 审计方法（可复现）

1. **中文字面量覆盖对比**：逐文件统计新旧源码中含中文的字符串数量，定位迁移时被静默跳过的翻译；本次找出 `model.rs`、`facts.rs`、`engine.rs`、`session.rs` 共 12 处缺失，以及 `mod.rs` 1 处 `zh::tr` 包装缺失。
2. **未映射英文候选审计**：扫描 `windows/src` 与 `crates/negs-app/src` 中未出现在词表的英文字符串，与旧版审计结果对比，仅新增 11 条（其中 5 条为真实用户可见文本，其余为测试断言/测试名）。
3. **`zh::tr` / `menu_text` 调用计数对比**：确认新树中展示层接入点与旧版一致（56 个文件）。