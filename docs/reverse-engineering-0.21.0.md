# 上游原版 Negs 0.21.0 逆向基线核对报告（REA）

日期：2026-12-22

目的：在 [0.20.3 逆向审计报告](reverse-engineering-0.20.3.md) 的基础上，把逆向基线推进到官方原版 **Negs 0.21.0**，核对 0.21.0 相对 0.20.3 的界面字符串变化，确认 `0.21.0.2` 的中文覆盖没有遗漏这一版本新增的可见文案。

> 分析对象严格限定为官方发布的原版程序：`Negs-0.21.0-windows-x64-portable.zip` 内的 `Negs.exe`，**不含**本仓库的旧汉化版、`0.21.0.2` 新构建或任何二次修改的二进制。

## 1. 被分析对象

| 项目 | 值 |
|---|---|
| 来源包 | 官方 `Negs-0.21.0-windows-x64-portable.zip` |
| 来源包 SHA-256 | `3C30E53A88BF247B5CBA9FAA39FCEAE7AE7941C608593455819D243FFFC9A164` |
| 可执行文件 | `Negs-0.21.0-upstream.exe`（官方包内 `Negs.exe` 的原样副本） |
| 版本 | 0.21.0（官方原版） |
| 大小 | 18,960,384 字节 |
| SHA-256 | `55b64fa841da5858ab211f3f0762fd84ec6a0b66d43bf3ccde1700e37bca84ee` |
| 格式 / 架构 | PE，x86_64 |

## 2. 工具链与证据

- 工具：**REA 7.1.0**（`rea-agents` CLI，Node 22.23.4-6 运行）。
- 静态制品检查：`inspect-artifact`（provider-neutral safe artifact graph，`rea-artifact-graph`）：
  - 顶层 `inspect_artifact` 证据：`ev_b217f22deae1deaf9d80220ae9396cdbb85e6ba56aafd36659338e08ff381488`
  - `inventory_artifact` 证据：`ev_54a476ea7f9384fef4ca0e4b3149ad9c736eeb8a8d88992559de8bb55fdc0233`
  - 父证据：`ev_69c9332876e0c38474c08e4a1f845bb69ea27e493b9fa2dc4c0d6fe462585658`
  - 制品图：`root_format=pe`、`root_sha256=55b64fa8…bca84ee`、`node_count=1`、`integrity_contradictions=0`
- 原始字节扫描（补充）：对 0.20.3 官方 exe、0.21.0 官方 exe、`0.21.0.2` 新构建三方做 ASCII / UTF-16 可打印字符串扫描与差集比对。
- 本报告对 0.21.0 采用的是 **REA 制品检查 + 原始字节差分**；0.20.3 的 Ghidra 12.2 深度函数分析见 [0.20.3 报告](reverse-engineering-0.20.3.md)，本轮未对 0.21.0 重跑一遍 `open_binary` 的 Ghidra deep。

## 3. 版本差与字符串扫描结果

| 指标 | 0.20.3 官方原版 | 0.21.0 官方原版 | `0.21.0.2` 新构建 |
|---|---:|---:|---:|
| 文件大小（字节） | 18,959,872 | 18,960,384 | 19,168,256 |
| ASCII 可打印串 | 37,561 | 37,581 | 38,348 |
| UTF-16 可打印串 | 177 | 179 | 179 |
| 相对 0.20.3 新增可打印串 | — | 945 | — |
| 其中 UI-like 候选 | — | 64 | — |

说明：

- 0.21.0 与 0.20.3 的大小只差 512 字节，界面文本总量接近；新增的 945 条可打印串里绝大多数是 Rust/wgpu/编译器/解码器噪声，真正需要人工核对的是 64 条 UI-like 候选。
- `0.21.0.2` 的 UTF-16 字符串数量与官方 0.21.0 相同（179），说明没有因汉化注入新的 UTF-16 界面常量表；ASCII 串增加主要来自中文源码新增的 UTF-8 字面量与词表数据。

## 4. 0.21.0 新增界面文案核对

0.21.0 相对 0.20.3 新增的 64 条 UI-like 候选中，实际用户可见、且已在 `0.21.0.2` 中核对覆盖的项目包括：

| 官方 0.21.0 英文原文 | 中文覆盖 |
|---|---|
| `Change Border Color` | 更改边框颜色 |
| `Remove Color Filter` / `Change Color Filter` | 移除色彩滤镜 / 更换色彩滤镜 |
| `Pick Film Base` / `Detect Film Base` | 选取片基 / 检测片基 |
| `Balancing on the grey…` | 平衡灰…（亮度/片基说明） |
| `Reference (CPU, 64-bit)` / `Fast (GPU)` | 参考（CPU，64 位）/ 快速（GPU） |
| `Full Size` / `Long Edge` / `Short Edge` | 完整尺寸 / 长边 / 短边 |
| `PNG (lossless)` / `JPEG (smaller)` / `TIFF (lossless)` | PNG（无损）/ JPEG（更小）/ TIFF（无损） |
| `Version 0.21.0` | 关于窗口版本号格式保留版本数值，前置文案走中文 |
| `Could not complete the operation` | 无法完成操作 |
| `Change Film` / `Negative Film` / `Paper` / `a shown tray` / `and more` | 更换胶片 / 负片 / 相纸 / 已显示的纸盘 / 更多 |
| `Camera JPEG` | 相机 JPEG |
| `Kodak Portra 400` 等胶片/相纸名 | 品牌与型号专名按惯例保留原文 |

其余候选为解码器错误、颜色配置解析、Rust 断言、wgpu/WGSL 编译信息等非用户界面文本，不作为汉化对象。

## 5. 对汉化工程的结论与变更

1. **源码基线说明**：汉化工程基于上游 `main` @ `d3d6a6e`（2026-12-08，在 v0.21.0 之后 265 个提交），比官方 0.21.0 二进制更新。因此本报告用「0.21.0 官方二进制新增文案」核对是否漏译，同时以 `d3d6a6e` 源码字面量作为最终构建依据；两边存在差异的句子（例如旧 Windows 实现里的部分措辞）在源码中已直接中文化或以中文形覆盖。
2. **0.21.0 新的可见项全部有中文落点**：边框颜色、色彩滤镜、片基检测、输出尺寸/格式、CPU/GPU 参考、操作失败提示等均在源码或 `zh.rs` 词表中核对到中文。
3. **0.21.0 无运行时翻译层**：与 0.20.3 的结论一致，界面文案仍为 Rust 编译期字面量；没有可切换语言的资源文件，因此只能源码级汉化。
4. **共享 crate 与 helper**：继续沿用 0.20.3 报告的做法，对 `negs-library`、`spektrafilm-io`、`spektrafilm-cli`（`spektrafilm` / `spektrafilm-f64`）、`spektrafilm-native` 中用户可见的文案做源码级中文化，并同步更新测试断言。
5. **词表机制升级**：`localization/tools/gen_zh.py` 新增命名占位符与位置占位符模板匹配（`{name}` / `{}` 形式）以及 `placeholders()/tf()/tfv()` 校验与 3 个单元测试；`zh.rs` 由 1393 条扩至 **1399 条精确映射 + 82 个命名模板**。

## 6. 验证

- `python localization/tools/gen_zh.py --check`：`zh.rs up to date: 1399 entries, 82 named templates`。
- `python -m unittest discover -s tests -v`：6/6 通过（生成器占位符模板与词表校验）。
- Rust 测试回归：
  - `negs-library`：全部通过。
  - `spektrafilm-io brightness::`：13/13 通过。
  - `windows` crate：40/40 通过（含 `zh.rs` 模板、无障碍名称、撤销标题）。
  - `negs-app`：272 passed、0 failed、2 ignored。
- 新构建 `Negs.exe` 已在 Windows 实机启动逐屏验收，截图见 `docs/assets/negs-zh-*.png`；主界面、裁剪、暗房、输出、五个菜单、设置窗口均为中文，新本地化提示「透明图像无法匹配。」正常显示。

## 7. 局限

- 0.21.0 官方二进制只做了 REA 安全制品检查与原始字节差分，没有再次执行 Ghidra 12.2 的全量函数级深度分析；函数级语义结论沿用 0.20.3 的 Ghidra 报告，并由源码字面量三方核对兜底。
- 官方 0.21.0 二进制早于源码基线 `d3d6a6e`，因此 0.21.0 新增串核对不能替代 `d3d6a6e` 源码的新增文案审计；后者已通过字面量扫描与实机逐屏验收覆盖。
- 本项目的简体中文支持范围为 **Windows x64 桌面版及上述共享 crate / helper**；Web 版原生支持简体中文，macOS、Linux、Android 与 GPUI 分支未包含在本轮汉化范围内，详见 [本地化说明](localization.md)。

## 8. 复现

```powershell
# 词表与模板校验
python localization\tools\gen_zh.py --check
# 仓库自检
python -m unittest discover -s tests -v
# REA 静态制品检查（产物为 JSON 证据包，不执行二进制）
rea inspect-artifact <官方原版 Negs.exe 路径>
```