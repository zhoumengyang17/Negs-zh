# 上游原版 Negs 0.20.3 逆向审计报告（REA × Ghidra）

日期：2026-12-22

目的：用 **REA（Reverse Engineer Anything）** 对**官方原版** Negs 0.20.3 的 `Negs.exe` 做逆向分析，建立完整的上游界面字符串清单，再与 Negs-zh 的源码字面量、展示层词表做三方对账，找出此前「硬汉化」遗漏的英文界面文本并补齐。

> 分析对象严格限定为官方安装目录里的原版 `Negs.exe`（v0.20.3），**不含**本仓库改版/汉化后的任何二进制。

## 1. 被分析对象

| 项目 | 值 |
|---|---|
| 文件名 | `Negs.exe` |
| 版本 | 0.20.3（官方原版） |
| 大小 | 18,959,872 字节 |
| SHA-256 | `932beda83eb1b561481b8277e7ef684176f96e8cda421f9ed96353d82f5dd51d` |
| 格式 / 架构 | PE，x86_64 |
| Image base | `0x140000000` |

主要节区：`.text` 13,991,936 B、`.rdata` 4,435,968 B、`.data` 12,288 B、`.pdata` 413,696 B、`.rsrc` 81,920 B、`.reloc` 36,864 B。应用字符串集中在 `.rdata`（约 `0x140dd0000`–`0x140ff0000`）。

## 2. 工具链与证据

- REA 7.1.0 的 composed investigation workflow（`rea-workflow`），后端 **Ghidra 12.2** headless（`ghidra-default` 分析器预设，`ephemeral-source-immutable` 导入模式）。
- `binary_overview`：**35,112** 个过程（procedure），**10,269** 条 Ghidra defined strings。
- `list_strings` 全量导出 10,269 条（视图覆盖 10269/10269）。
- **原始字节扫描（补充）**：Ghidra defined strings 有漏检——例如 `Waveform`、`or drop a RAW…` 等用户可见字面量不在其中。对 exe 的 `.rdata`/`.data` 原始字节做可打印序列扫描，得到约 **26,855** 条 ASCII/UTF-8 字符串，另有约 **82** 条 UTF-16 字符串。两份清单合并后作为「上游 0.20.3 字符串全集」。
- 证据：`binary_overview` 证据 `ev_8602b5c1cadb2f215338c3811379c73d4fc1ca765339d4b30b9c4eb47f218ab5`；全量字符串视图证据 `ev_fbac950f…`（coverage: complete-within-view）。

## 3. 逆向发现（对汉化有直接指导意义）

1. **上游没有运行时翻译层。** 界面文字全部是 Rust 编译期字面量（集中在 `.rdata`）；Win32 菜单（`AppendMenuW` / `InsertMenuW`）、窗口标题与控件文本（`CreateWindowExW` / `SetWindowTextW`）直接接收 UTF-16 文本。没有可以切换语言的开关或词表文件，汉化只能走源码层。
2. **大量文本在运行时拼接**（`format!`、单复数处理、动态称谓等），精确匹配的展示层词表命不中。这类文案必须在源码里改写：删除确认、错误信息、撤销步骤名、状态栏、比较帮助句等。
3. **原生控件文本绕过绘制层**：Win32 菜单、对话框、`STATIC`/`BUTTON`、窗口标题直接 `wide(...)` 传入；展示层 `zh::tr` 只在自绘与文字布局里生效。这会造成「词表里有译文，界面仍显示英文」的假覆盖。
4. **共享 crate 同样含界面文案**：`crates/negs-library`（删除确认、sidecar 问题说明、库操作提示、筛选句子等）几乎未纳入词表/覆盖；其中 `filter.rs` 在构建树里已汉化，却未归档进 overlay。
5. **Ghidra defined strings 不完整**（见 §2）：只依赖 `list_strings` 会漏掉真实界面文本，必须配合原始字节扫描。

## 4. 三方对账与缺口定位

对账口径：**上游二进制字符串清单** × **Negs-zh 源码字面量**（解析 Rust 字符串/原始字符串，跳过注释与 `#[cfg(test)]` 测试模块）× **展示层词表**。

- 源码字面量审计：8,092 条；修改前含中文 402 条、命中词表 1,111 条，其余候选多为内部标识符与测试断言；按「含空格的英文句子、首字母大写词组」等特征筛出疑似 UI 文本，再与二进制字符串清单交叉核对。
- 缺口分类：
  1. **词表缺失**（新增 `zh-extra-16.json`，66 条）：Inspector 帮助句（schema）、FilterLink 帮助（state）、tone_graph 标签、compare 工具标签、negative 帮助、facts / view / settings 说明、edits 组标题、撤销步骤名、空状态文案等。
  2. **展示层未接入**（原生控件/菜单/窗口标题旁路）：`tone_graph.rs`、`status.rs`（原图菜单与 tooltip）、`inspector.rs`（重置按钮）、`library.rs`（Copy Edits 选择对话框）、`batch.rs`（Lightroom 菜单项）等。
  3. **动态文案硬编码英文**：`engine.rs`、`model.rs`、`presets.rs`、`negative.rs`、`model/{negative,compare,library,recycle_bin,lightroom}.rs`、`brightness.rs`、`border.rs`、`picture.rs`、`platform/*`、`windows/src/ui/mod.rs`、`compare.rs`（原图帮助句）等。
  4. **`negs-library` 整包未汉化**：`delete.rs`（删除确认文案与动作名整段重写为中文，处理单复数与回收站名称）、`sidecar.rs`（`Problem::message` 与 `Display`）、`library.rs`（多条库操作提示）、`filter.rs`（筛选句子 `words()` 的中文措辞，不含菜单项——菜单项走词表）、`edits.rs`（组标题进词表后由 UI 包 `zh::tr`）。
  5. **归档缺陷**：`filter.rs` 之前不在 overlay / patch 内，导致仓库发布包与覆盖脚本不一致；本次补齐并重新生成补丁。

## 5. 本次变更

- `localization/dict/zh-extra-16.json`：新增 66 条词条（合并原始条目 1039 → 1105）。重新生成 `zh.rs`：**1308 → 1393 条**（`gen_zh.py` 自动补齐大写标题形式）。
- 源码：55 个 `.rs` 文件。其中 9 个为本次新纳入 overlay 的改动文件：
  `crates/negs-app/src/border.rs`、`crates/negs-app/src/model/library.rs`、`crates/negs-app/src/platform/mod.rs`、`crates/negs-app/src/platform/windows.rs`、`crates/negs-library/src/delete.rs`、`crates/negs-library/src/filter.rs`、`crates/negs-library/src/library.rs`、`crates/negs-library/src/sidecar.rs`、`windows/src/ui/tone_graph.rs`。
- overlay / 补丁：47 → **56** 个文件（55 个源文件 + `windows/src/ui/zh.rs`）；`localization/negs-zh-d3d6a6e.patch` 重新生成。
- 重新构建 `Negs.exe`（Rust 1.100.1 / cargo 1.100.1，release，MSVC）：19,164,160 字节，SHA-256 `4764b0e2daa804355f1bef9570966281921a183c3ead5220a71094ea643c5993`。

## 6. 验证

- `cargo build --release`（`windows` workspace）通过，仅上游原有的 `dead_code` 警告。
- `python localization/tools/gen_zh.py --check` 通过（1393 条）。
- `localization/negs-zh-d3d6a6e.patch` 在干净的上游 `d3d6a6e` 源码上 `git apply --check` 通过；应用后与构建树内容一致（仅 CRLF/LF 差异）。
- 源码字面量复扫：8,092 条中 535 条含中文（修改前 402）。
- 残余英文候选约 176 条（过掉测试与夹具后逐条核查）：均为专有名词（胶片/相纸/品牌、Lightroom、色彩空间名）、Win32 类名/字体名/键名、内部标识与错误原因、测试夹具、仅 macOS/Linux 分支代码等，未发现新的用户可见英文界面句子。

## 7. 局限

- 逆向对象是官方 0.20.3 的 exe；汉化源码基线是上游 `main` @ `d3d6a6e`（v0.21.0 之后 265 个提交），期间新增/改动的文本靠源码字面量审计兜底。
- 本报告基于静态分析，未逐屏截图验证运行中的界面；编译通过与补丁可应用性已实测。

## 8. 复现

```powershell
# 词表与生成文件校验
python localization\tools\gen_zh.py --check
# 仓库自检
python -m unittest discover -s tests -v
# 应用汉化并构建（基线 d3d6a6e）
localization\apply.ps1 -NegsDir <上游检出目录>
cargo build --release --locked --manifest-path windows\Cargo.toml
```