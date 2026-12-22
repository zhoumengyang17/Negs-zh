# Negs 简体中文版（Negs-zh）

**简体中文** · [English](#english)

[![CI](https://github.com/zhoumengyang17/Negs-zh/actions/workflows/ci.yml/badge.svg)](https://github.com/zhoumengyang17/Negs-zh/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/zhoumengyang17/Negs-zh?display_name=tag)](https://github.com/zhoumengyang17/Negs-zh/releases) [![License](https://img.shields.io/github/license/zhoumengyang17/Negs-zh)](LICENSE) [![Platform](https://img.shields.io/badge/platform-Windows%20x64-blue)](#下载与安装)

**项目主页 / 在线展示**：<https://zhoumengyang17.github.io/Negs-zh/>

![Negs-简体中文版主界面](docs/assets/negs-zh-main.png)

<sub>Negs 简体中文版 · Windows 主界面 / Kodak Gold 200</sub>

> [!IMPORTANT]
> **Negs-zh 是社区维护的非官方简体中文版**，基于上游 [noahhaasis/negs](https://github.com/noahhaasis/negs) 的 `main` 分支（`d3d6a6e`，2026-12-08）重新编译并做源码层原生汉化，当前版本 `0.21.0.2`（2026-12-22）。Windows 便携包目前**未做代码签名**，请只从本仓库的 Releases 下载；正式处理整卷前，建议先拿一张照片试显影与导出。

## 下载与安装

从 GitHub Releases 下载 Windows x64 便携包（逆向初始版 **`v0.21.0.2`**）：

**[⬇ 下载 Negs-zh-0.21.0-windows-x64-portable.zip](https://github.com/zhoumengyang17/Negs-zh/releases/download/v0.21.0.2/Negs-zh-0.21.0-windows-x64-portable.zip)**（114,173,802 字节 / 约 108.9 MB，SHA-256 `f8c4d960989285a524e8259e5bcdc3e610ea567111feca263616d0dc6fed1322`） · [对应源码包](https://github.com/zhoumengyang17/Negs-zh/releases/download/v0.21.0.2/Negs-zh-0.21.0-source.zip)（128,308,829 字节 / 约 122.4 MB，SHA-256 `9f9d59919e7e426b9fe7d65cabc25227614b0ed151daf4cd528eb8c5da815f78`） · [全部发布](https://github.com/zhoumengyang17/Negs-zh/releases)

| 平台 | 下载文件 | 安装方式 |
|---|---|---|
| Windows 10/11 x64 | `Negs-zh-0.21.0-windows-x64-portable.zip` | 解压到任意文件夹（例如 `.\Negs-zh`），双击 `Negs.exe` |

- 请保持 `Negs.exe`、`spektrafilm-native.exe`、`spektrafilm.exe`、`spektrafilm-f64.exe` 与 `data` 文件夹在同一目录。
- 未签名版本首次运行可能触发 SmartScreen：点击 **更多信息 → 仍要运行**。
- 以界面显示汉化为主；另合入上游已确认的 bug 修复：Issue #45（颗粒密度下限）、#61（Windows 只读目录属性），其余显影算法、渲染效果与导出行为与上游一致。

## 最近更新（0.21.0.2 — 2026-12-22，逆向初始版）

本版是使用 REA 对**官方原版** Negs 0.20.3 / 0.21.0 完成逆向核对后的初始完整简体中文版：

- **REA 逆向基线**：逆向官方 `Negs.exe` 0.20.3（35,112 个过程、10,269 条 defined strings，原始字节扫描补约 26,855 条字符串）并用 `inspect-artifact` 检查官方 0.21.0（新增 945 条可打印串、64 条 UI-like 候选），新增 [`docs/reverse-engineering-0.21.0.md`](docs/reverse-engineering-0.21.0.md)，历史 0.20.3 报告保留不覆盖。
- **全面汉化**：词表扩至 1399 条 + 82 模板（新增 `zh-extra-17.json`），补 `negs-library` / `negs-app` / Windows 无障碍名等残留英文，汉化 `spektrafilm-cli` / `spektrafilm-native` 用户可见输出并重编三个 helper。
- **审查修复**：修完 14 项 P1/P2/P3（Choice 下拉、菜单助记键、状态栏/胶片菜单、中文度量与布局、占位符模板、动态英文 `zh-extra-18.json`、无障碍/窗口文本、用户数据保持原文、复制一致、导出摘要语序、标点与折行等）；复查收尾「精选」「隐藏镜头模糊」「重置边框」3 项。
- **联网术语与上游修复**：按上游官方中文词表统一 40 余处术语并解决 `Paper`/`Original` 上下文冲突；合入 Issue #45 颗粒密度下限与 Issue #61 Windows 只读目录属性修复。
- 全量测试：workspace **558 passed / 0 failed / 6 ignored**、windows **40 passed / 0 failed**、仓库自检 6 项通过；overlay 74 个文件。
- 本版资产：便携包 114,173,802 字节 / SHA-256 `f8c4d960989285a524e8259e5bcdc3e610ea567111feca263616d0dc6fed1322`；源码包 128,308,829 字节 / SHA-256 `9f9d59919e7e426b9fe7d65cabc25227614b0ed151daf4cd528eb8c5da815f78`。

- **构建与校验**：overlay **74 个文件**（均为 `.rs`；相对 `d3d6a6e` 全部 74 个有差异）；补丁 **586,604 字节**，SHA-256 `cca2299306dd9424ac7df4feff408ba0d7471cff21012d8ac8aded8c431f3134`，在纯净 `d3d6a6e` 上通过 `git apply --check`；重建 `Negs.exe`（19,164,672 字节 / SHA-256 `8fda33fcd4b4bea9f4f34cba1b01e4fe38310a1f2e77f3d051a1ccd4cf6ebbe4`）与三个 helper；部署版启动加载现有照片正常，中文界面完整。
- GitHub Release：`v0.21.0.2`。

## 更新历史

### 0.21.0.1 — 2026-12-19（直接汉化初版）

首个公开简体中文版，采用直接源码内嵌汉化（REA 完整逆向核对之前）：词表 1308 条 + 46 个源文件源码级汉化，补译 13 处遗漏字符串并修复裁剪状态栏 `Original`；同步上游 `d3d6a6e` 的 v0.21.0 之后改动并重新编译四个可执行文件；随后补齐 GitHub Actions CI、仓库自检、GitHub Pages 项目主页与 Issue/PR 模板。

## 汉化截图

| 裁剪面板（原始比例 / 中文提示） | 照片菜单 |
|---|---|
| ![裁剪面板](docs/assets/negs-zh-crop.png) | ![照片菜单](docs/assets/negs-zh-menu-photo.png) |

| 设置窗口（照片 / 速度 / 维护 / 外观） | 文件菜单 |
|---|---|
| ![设置窗口](docs/assets/negs-zh-settings.png) | ![文件菜单](docs/assets/negs-zh-menu-file.png) |

## Negs 是什么

Negs 是一款**免费**的照片应用，把照片放进**胶片物理模拟**里显影：染料、相纸、高光光晕与颗粒都按物理过程计算，看起来像真的用胶片拍的，而不是套一层滤镜。

Negs 建立在两个开源项目之上：Andrea Volpato 的 [spektrafilm](https://github.com/andreavolpato/spektrafilm)（每种胶片背后的光谱胶片模拟）与 turbasvin 的 [spektrafilm-rs](https://github.com/turbasvin/spektrafilm-rs)（让它在 GPU 上运行的 Rust 移植版）。上游原生支持 macOS、Windows、Linux 与浏览器，本仓库只发布 **Windows x64 简体中文版**。

### 主要功能（上游）

- **打开与整理**：读取大多数相机的 RAW（含尼康 HE/HE★ 与 6000 万像素中画幅）以及 JPEG、TIFF、PNG，并读取 JPEG/PNG/TIFF 色彩配置；网格与胶片条浏览、星级/旗标筛选；评分与编辑记录保存在照片旁的小文件中。
- **显影**：70+ 胶片与相纸；预处理（高光、阴影、对比度、提升与增益、色彩增强、饱和度、中间调细节、匹配相机亮度）；镜头校正；RAW 白平衡；事先放大图像尺寸再进入胶片；裁剪、校正、添加边框（含各胶片真实的 35mm 齿孔与边印）。
- **输出**：PNG / TIFF / JPEG（8 或 16 位），嵌入 sRGB / Display P3 / Adobe RGB / ProPhoto RGB ICC；GPU 快速导出或 64 位 CPU 参考导出；可导出 33³ sRGB `.cube` LUT；实时预览与导出保持一致。
- **物理模拟**：按光谱还原颜色、高光光晕、随曝光变化的颗粒、显影边缘效应、相纸差异等；可打印到相纸，也可跳过相纸直接扫描胶片。

## 汉化说明

本汉化是**源码层原生汉化**，不改上游的语言切换开关，直接让 Windows 版以简体中文显示：

- `windows/src/ui/zh.rs`：由 `localization/dict/zh-map.json` 与 `zh-extra-*.json` 经 `localization/tools/gen_zh.py` 生成的展示层词表，共 1411 条精确映射 + 82 个命名模板（支持 `{name}` / `{}` 占位符动态文本）。绘制层的文本会经过 `zh::tr(...)` 查表，内部标识符、路径和文件名保持英文原值。
- `localization/overlay/` 共 74 个文件（均为 `.rs`；相对 `d3d6a6e` 全部 74 个均有差异）：含共享 crate、图像引擎 helper、测试断言，以及 `grain.rs` 的 #45 颗粒密度下限、`library.rs` 的 #61 Windows 只读目录属性等已合入修复。菜单拼装、复数/动态文案（如「撤销 {步骤}」）、格式化的状态栏文本、「更改图像尺寸」等撤销步骤名、帮助文本与错误提示直接译为中文。
- 其余规则：胶片/相纸/品牌名、人名、颜色空间名等专有名词保留原文（例如 Kodak Gold 200、Display P3）。

复现方式、词表结构与完整改动见 [`docs/localization.md`](docs/localization.md) 与 [`localization/README.md`](localization/README.md)；官方原版二进制的 REA 逆向审计见 [`docs/reverse-engineering-0.20.3.md`](docs/reverse-engineering-0.20.3.md) 与 [`docs/reverse-engineering-0.21.0.md`](docs/reverse-engineering-0.21.0.md)；完整补丁见 [`localization/negs-zh-d3d6a6e.patch`](localization/negs-zh-d3d6a6e.patch)。

### 验证（2026-12-22，0.21.0.2，Windows 实机 + 全量测试）

- 部署版 `Negs.exe`（SHA-256 `8fda33fcd4b4bea9f4f34cba1b01e4fe38310a1f2e77f3d051a1ccd4cf6ebbe4`）启动并加载现有照片，主窗口标题 `002_04.jpg - Negs`、响应正常、中文界面完整并正常退出。
- 自动化测试：`cargo test --locked --workspace` **558 passed / 0 failed / 6 ignored**；`cargo test --locked --manifest-path windows/Cargo.toml` **40 passed / 0 failed**；`gen_zh.py --check`（1411 条 + 82 模板）与 `python -m unittest discover -s tests -v`（6 项）均通过；补丁在纯净上游 `d3d6a6e` 上通过 `git apply --check`。
- 本版覆盖 REA 逆向核对、全面汉化、14 项审查修复与 3 项复查、官方术语统一、Issue #45/#61 修复；`docs/assets` 5 张截图沿用实机验收截图。

## 从源码构建

前置条件（Windows 10/11 x64）：Rust stable（≥ 1.89）、Microsoft C++ Build Tools、Windows SDK。

```powershell
git clone https://github.com/noahhaasis/negs.git
cd negs
git checkout d3d6a6ea26696e30e3494fb491b8285bb7a37c5f

# 1. 应用简体中文汉化覆盖（或用 git apply 应用 localization/negs-zh-d3d6a6e.patch）
git clone https://github.com/zhoumengyang17/Negs-zh.git ..\Negs-zh
..\Negs-zh\localization\apply.ps1 -NegsDir .

# 2. 编译三个图像引擎与 Windows 客户端（必须分开调用，避免 f64 特性统一影响预览）
cargo build --release --locked -p spektrafilm-native
cargo build --release --locked -p spektrafilm-cli --bin spektrafilm
cargo build --release --locked -p spektrafilm-cli --features precision-f64 --bin spektrafilm-f64
cargo build --release --locked --manifest-path windows/Cargo.toml

# 3. 组装便携目录：Negs.exe、三个 spektrafilm*.exe、data\、LICENSE 及许可文本
```

- 构建时 Cargo 需要访问 crates.io；若网络不畅，可在每条 `cargo` 命令后追加 `--config source.crates-io.replace-with="rsproxy-sparse" --config source.rsproxy-sparse.registry="sparse+https://rsproxy.cn/index/"` 使用 rsproxy 镜像。
- `localization/overlay/` 已包含全部 74 个汉化/修复文件（均为 `.rs`；相对 `d3d6a6e` 全部有差异），可直接覆盖到上游同路径；`localization/dict/` 可独立再生成词表。

## 本地化仓库结构

```
Negs-zh/
├─ docs/
│  ├─ assets/                 截图
│  ├─ index.html              GitHub Pages 项目主页
│  ├─ localization.md         汉化方法与验证说明
│  ├─ reverse-engineering-0.20.3.md  上游 0.20.3 原版 exe 的 REA 逆向审计报告
│  └─ reverse-engineering-0.21.0.md  上游 0.21.0 原版 exe 的 REA 逆向基线核对报告
├─ localization/
│  ├─ README.md               如何在新上游版本上重新应用汉化
│  ├─ apply.ps1               一键覆盖脚本
│  ├─ negs-zh-d3d6a6e.patch   相对上游 d3d6a6e 的完整补丁
│  ├─ dict/                   词表 JSON（zh-map + zh-extra-*）
│  ├─ tools/gen_zh.py         由词表生成 windows/src/ui/zh.rs
│  └─ overlay/                74 个汉化/修复后的源文件（按上游路径）
├─ tests/test_repo.py         仓库自检（词表生成、链接、路径检查）
├─ .github/                   CI、Issue 模板与 PR 模板
├─ CONTRIBUTING.md / CODE_OF_CONDUCT.md / SECURITY.md
├─ CHANGELOG.md
├─ LICENSE                    GPL-3.0-only（与上游一致）
└─ README.md
```

## 已知限制

- 仅提供 **Windows x64 便携版**，未提供安装程序；未做代码签名，SmartScreen 可能提示。
- 这是**非官方汉化**，不是上游发行版；上游更新后需要重新核对新增/变更的界面文本。目前对应 `main` @ `d3d6a6e`（2026-12-08）。
- 胶片、相纸、品牌与颜色空间等专有名词保留英文原名；专有名词、内部标识及极少数仅调试/错误链路可见字符串保留英文。
- 本轮覆盖范围为 **Windows x64 客户端及随包分发的三个 spektrafilm helper**；Web 版原生支持简体中文，macOS、Linux、Android 与 GPUI 分支不在本仓库本轮汉化范围内。
- 本版为 REA 逆向完成的初始版；上游 #49/#50/#51/#20/#62 等后续修复尚未纳入。若发现翻译问题，请在本仓库提 Issue，不要提交给上游。

## 致谢与许可

- 上游项目：[noahhaasis/negs](https://github.com/noahhaasis/negs)（GPL-3.0-only）。感谢作者 Noah 及所有贡献者。
- 光谱胶片模拟：[andreavolpato/spektrafilm](https://github.com/andreavolpato/spektrafilm)、[turbasvin/spektrafilm-rs](https://github.com/turbasvin/spektrafilm-rs)。
- Athanor 2026 反射率表：Paulo Cunha Martins（Alchemy Color），CC BY-SA 4.0。
- 参与贡献：欢迎提交翻译修正与工具链改进，请先阅读 [`CONTRIBUTING.md`](CONTRIBUTING.md)、[`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) 与 [`SECURITY.md`](SECURITY.md)。
- 许可：本仓库及其汉化修改沿用上游 **GNU General Public License v3.0 only**，见 [`LICENSE`](LICENSE)。再分发二进制时请一并提供对应源码（本仓库 `localization/` + 上游对应提交）。

---

## English

**Negs-zh** is an unofficial **Simplified Chinese** build of [Negs](https://github.com/noahhaasis/negs), rebuilt from upstream `main` at commit `d3d6a6ea26696e30e3494fb491b8285bb7a37c5f` (2026-12-08).

- **Download**: `Negs-zh-0.21.0-windows-x64-portable.zip` from Release `v0.21.0.2` (the initial complete REA-reversed build, 2026-12-22). Unzip anywhere, keep the four executables and the `data` folder together, and run `Negs.exe`. The build is unsigned; on SmartScreen choose **More info → Run anyway**.
- **What is localized**: all UI text of the Windows app via a 1411-entry display-layer dictionary plus 82 named placeholder templates (`windows/src/ui/zh.rs`) and an overlay of 74 source files; the three bundled `spektrafilm*.exe` helpers are localized as well. Rendering and export behaviour match upstream, with upstream-reported fixes #45 (grain density floor) and #61 (Windows read-only folder attribute) merged in.
- **Build from source**: check out upstream at the commit above, apply `localization/apply.ps1` (or `localization/negs-zh-d3d6a6e.patch`), then build `spektrafilm-native`, `spektrafilm`, `spektrafilm-f64` and `windows/Cargo.toml` with `cargo build --release --locked` as described above.
- **License**: GNU GPL-3.0-only, same as upstream. Not affiliated with the Negs project; please report localization issues here rather than upstream.
