# localization

Simplified Chinese localization layer for the Negs Windows app (`noahhaasis/negs` @ `d3d6a6ea26696e30e3494fb491b8285bb7a37c5f`).

## 内容

```
localization/
├─ apply.ps1                  覆盖脚本：apply.ps1 -NegsDir <negs checkout>
├─ negs-zh-d3d6a6e.patch      相对上游 d3d6a6e 的完整 unified diff
├─ overlay/                   129 个汉化/修复文件（99 个 .rs、28 个 profile JSON、2 个生成脚本；相对 d3d6a6e 全部 129 个均有差异）
├─ dict/                      词表（zh-map.json + zh-extra-1..18.json）
└─ tools/gen_zh.py            由 dict/ 生成 overlay/windows/src/ui/zh.rs（1411 条 + 82 个模板）
```

## 使用

```powershell
# 1. 取上游源码并切到基线提交
git clone https://github.com/noahhaasis/negs.git
cd negs
git checkout d3d6a6ea26696e30e3494fb491b8285bb7a37c5f

# 2. 应用汉化（两种方式任选其一）
..\Negs-zh\localization\apply.ps1 -NegsDir .
git apply ..\Negs-zh\localization\negs-zh-d3d6a6e.patch

# 3. 编译
cargo build --release --locked -p spektrafilm-native
cargo build --release --locked -p spektrafilm-cli --bin spektrafilm
cargo build --release --locked -p spektrafilm-cli --features precision-f64 --bin spektrafilm-f64
cargo build --release --locked --manifest-path windows/Cargo.toml
```

## 修改词表

编辑 `dict/zh-extra-*.json` 或 `dict/zh-map.json` 后：

```powershell
python localization\tools\gen_zh.py
```

会自动重新生成 `overlay\windows\src\ui\zh.rs`（排序、转义、补齐全大写标题形式）。

## 说明

- `overlay/` 里的文件是完整文件（不是片段），覆盖即生效；`apply.ps1` 只做复制。
- `negs-zh-d3d6a6e.patch` 仅供审阅或 `git apply`，基线必须严格为 `d3d6a6e`。
- 词表键为英文原文（区分大小写与标点，含弯引号 `’` `“”`、`…` 等），改动时请保持原文完全一致。
- 含 `{name}` 或 `{}` 占位符的键会按模板处理，生成 `tf()` / `tfv()` 辅助函数；普通精确映射仍走 `tr()`。
- `overlay/` 中除 `windows/src/ui/zh.rs` 外，还包含 `negs-library`、`spektrafilm-io`、`spektrafilm-model`、`spektrafilm-core`、`spektrafilm-cli`、`spektrafilm-native` 的源码与测试同步，以及 Windows UI 与公共 crate 的汉化改动；另含上游已确认 Bug 修复：#45 颗粒密度下限（`spektrafilm-core/src/grain.rs`）、#61 Windows 只读目录属性（`negs-library/src/library.rs`）、#49 RAW 高光重建（`spektrafilm-io/src/highlights.rs` 等）、#51 profile 密度曲线层轴顺序（`spektrafilm-core/src/profile.rs`、28 个 `data/profiles/*.json`、2 个 `tools/film_profiles/*.py`）、#50 GFX100 RAW 回退与 rawler 越界/panic 防护（`vendor/rawler`、`spektrafilm-io/src/lib.rs`、`bounded.rs`）、#20 轴对齐裁切区域高倍放大导出与 2026-12-23 加固（`spektrafilm-io/src/image_size.rs`、`crates/spektrafilm-io/src/resize.rs` 与 `spektrafilm-core/src/tiled_export.rs`：区域路径判定、f32 逐位一致 Catmull–Rom、边界 halo 上下文与整图测光）、预览颗粒缩放 `44d93f39`（`spektrafilm-model/src/preview_scale.rs`、`grain.rs` 与 core 渲染管线）、#62 rawler 解码 panic 回退 LibRaw，以及富士 RAF 内嵌预览 EXIF 方向（`negs-app/src/embedded_preview.rs`）与 Windows WIC 缩略图 EXIF 5/7 方向修正（`negs-app/src/thumbnail.rs`）。
