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

## Rossi 纯逻辑源码选择

`crates/rossi-source-extract` 保存 Rossi 的 AST 选择器、命令行生成器和 15 项选择清单。
`generated/` 保存以来源基准 commit 生成的 Rossi 兼容源码切片，`direct/` 保存两项完整纯逻辑模块，
可供无 mImageViewer 检出的 Rossi 构建使用。消费端 build script 调用 `copy_baseline_sources` 导出这 17 个源码文件。
上游同步时提供一个 mImageViewer 源码目录重新生成：

```bash
cargo run -p rossi-source-extract --bin wulfperl-extract -- \
  /path/to/mimageviewer \
  crates/rossi-source-extract/manifest/rossi-upstream-sources.json \
  crates/rossi-source-extract/generated
```

生成器会在符号缺失、重复或兼容适配失效时失败关闭。Wulfperl checkout 的测试验证清单与 15 个已生成 Rust 文件，无需检出 mImageViewer。

## 验证

```bash
cargo metadata --no-deps
cargo test --workspace
```
