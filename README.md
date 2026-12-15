# Wulfperl

Wulfperl 是 Rossi 使用的框架无关 Rust 核心分发仓库。

当前内容来自 mImageViewer 的精选 Rust crate，首批包含：

- `local-adjust-core`：局部调整与智能锐化核心
- `unrar-patched`：Rossi 使用的 RAR 读取实现及其补丁

## 来源基线

- 上游仓库：`https://github.com/MikageSawatari/mimageviewer.git`
- 基准 commit：`2d784d462da04ac8b5a83b92449af98a92e31a1e`
- Rossi 当前 mImageViewer 检出：`b3c94aaa5bc6acd62129323206cbde01d631af33`
- 提取范围：`crates/local-adjust-core`、`crates/unrar-patched`

完整来源和同步映射见 `UPSTREAM_PROVENANCE.json`。Wulfperl 不承载 mImageViewer 的桌面 UI、应用层、模型文件或未被 Rossi 使用的 crate。

## 验证

```bash
cargo metadata --no-deps
cargo test --workspace
```
