# Wulfperl

Wulfperl 的根工作区分发 Rossi 使用的框架无关 Rust 核心。桌面文件管理器 Skwir 在仓库内单独维护。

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

## 桌面文件管理器 Skwir

`vendor/skwir` 是保留上游历史的完整 Git 子模块，基线为 v0.11.0 后的上游提交 `0f583302d`。上面的 mImageViewer 路径过滤规则只适用于原来的核心提取。Skwir 在 fork 内维护 Cargo 工作区、锁文件和 GPUI 源码，根工作区排除该目录。只测试核心时可跳过初始化。

为避免 Rossi 通过 Cargo Git 依赖获取 Wulfperl 时连带下载桌面源码，`.gitmodules` 对 Skwir 设定了 `update = none`。桌面开发者从新检出的 Wulfperl 根目录显式初始化。已有本地开发分支时先检查改动，不在开发中的子模块上执行更新。

```bash
git submodule update --init --checkout -- vendor/skwir
git -C vendor/skwir status --short --branch
cargo check --manifest-path vendor/skwir/Cargo.toml --locked \
  -p skwir -p skwir-ui --features gpui_platform/runtime_shaders
```

桌面检查需要 Rust 1.97 或更高版本。macOS 使用运行时编译 Metal 着色器。独立入口在 `crates/skwir`，完整工作区视图在 `crates/ui`，路径均相对于子模块。Venire 的内嵌动态库由子模块的 `crates/venire-view` 构建。Wulfperl 自有 NSH 与 macOS 宿主由 `embed/Cargo.toml` 构建并通过路径依赖同一子模块。

子模块远端 `origin` 指向自维护 fork `https://github.com/HibernalGlow/skwir.git`（跟踪 `venire` 分支），上游同步远端 `upstream` 指向 `https://github.com/skwir-org/skwir.git`。新检出默认停在主仓固定的提交，首次开发可在该提交上运行 `git -C vendor/skwir switch --track origin/venire`，并按需添加上游远端 `git -C vendor/skwir remote add upstream https://github.com/skwir-org/skwir.git`。发布自有修改时，先将子仓提交推送到 `origin/venire`，再回到主仓更新 `vendor/skwir` 指针；不要让主仓引用仅本地可见的提交。

发布时将 `git -C vendor/skwir rev-parse HEAD 'HEAD^{tree}'` 与 Venire 的 `tools/skwir/fork.lock` 对齐。插件和宿主改动直接在 fork 中维护。详见 [迁移对照表](openspec/changes/migrate-skwir-to-fork/migration.md)。

## 核心验证

```bash
cargo metadata --no-deps
cargo test --workspace
```
