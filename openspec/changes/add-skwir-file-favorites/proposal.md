# Proposal: Add Native File Favorites Plugin to Skwir

## Why

Skwir 目前缺少真正持久化的原生文件收藏能力：
- `shelf:`（暂存夹）仅为内存态临时托盘，重启应用后即清空；
- `places` 书签仅面向文件夹与远程位置，不支持单文件收藏；
- 仅依赖标签虽然具备分布式便携性，但缺少统一的 `favorites:` 虚拟位置、一键收藏/取消收藏交互、离线外置卷条目保留，以及应用内移动/重命名的集中式追踪。

同时，用户的工作流采用 Skwir 与 TagSpaces 共用 `.ts/` sidecar 的双工具模式，且媒体库常存放于外置卷或包含只读压缩包。因此需要一种“集中式主清单 + 分布式标签镜像”的双备份原生收藏方案：既能提供类 `shelf:` 的一等虚拟位置体验，又能复用现有 `NotesStore` 将收藏状态镜像为可配置的普通标签（默认 `favorite`），实现跨设备与跨工具自愈。

## What Changes

变更分类：`FEATURE`、`BEHAVIOR`（不涉及 `venire.DESIGN` 视觉令牌变更）。

- **新增内置插件 `skwir-plugin-favorites` (`crates/plugins/favorites`)**：
  - 提供虚拟位置 `favorites:`（遵循 ADR-032），并在侧边栏 `groups::PLACES` 注册原生“收藏夹”入口。
  - 实现集中式持久化清单（`SettingSpec::data` 写入 `data.toml`），在独立 Skwir 与 Venire 嵌入式宿主间共享。
  - 实现分布式普通标签镜像：新增配置项 `favorites.mirror_tag_enabled`（默认 `true`）与 `favorites.mirror_tag`（默认 `favorite`），复用 `app.notes` 写入/移除全部已启用的 `NotesStore`（TagSpaces `.ts/`、Finder xattr、XDG、AppleDouble）。
  - 实现实时追踪与双向对账：监听 `app.executor` 文件变更（重命名/移动/移入废纸篓/恢复/删除）与 `keys::TAGS` 元数据变更，并支持水合期与手动 `favorites.reconcile` 双向自愈。
  - 保护只读与离线场景：对只读路径与压缩包内部成员自动降级为仅集中式收藏（不写 `.ts/` sidecar）；对未挂载外置卷上的收藏项予以保留而非静默清除。
- **注册与本地化**：
  - 在 `crates/skwir` 工作区与 `built_in()` 中注册 `favorites` 插件。
  - 同步补齐 `en.ftl` 与 `zh-Hans.ftl` 词条并重新生成 `crates/skwir/src/catalogs.rs`。

## Capabilities

### New Capabilities

- `skwir-file-favorites`: 为 Skwir 提供原生 `favorites:` 虚拟位置、集中式持久化清单、可配置普通标签（默认 `favorite`）分布式镜像及双向对账能力。

### Modified Capabilities

- 无（新增独立内置插件，不破坏现有 `shelf:`、标签系统与 `places` 书签的既有语义）。

## Impact

- `vendor/skwir/Cargo.toml`：新增 workspace 成员 `crates/plugins/favorites`。
- `vendor/skwir/crates/plugins/favorites/**`：新增内置插件 crate（纯 Apache-2.0，不依赖 `ptilo-dictionary`，兼容 macOS / Linux / Windows）。
- `vendor/skwir/crates/skwir/Cargo.toml`、`vendor/skwir/crates/skwir/src/lib.rs`：引入并注册 `skwir_plugin_favorites::plugin()`。
- `vendor/skwir/crates/plugins/favorites/locales/{en,zh-Hans}.ftl` 与 `vendor/skwir/crates/skwir/src/catalogs.rs`：新增中英文本地化词条。
