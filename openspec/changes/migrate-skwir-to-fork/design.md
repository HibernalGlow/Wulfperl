## Context

本次为架构与集成变更。上游 v0.11.0 之后的四项更新已合入 HibernalGlow/skwir 的 `venire` 分支，基线为 `0f583302df16a67231094550856cc2bf7b02665f`。旧构建从 v0.11.0 单独生成源码，导致桌面子模块的改动无法进入两个 Venire 构建入口。

## Goals / Non-Goals

统一桌面源码、内嵌接口和配套工作进程。保留 Wulfperl 根核心的独立构建能力、现有 Flutter 接口、视觉设计和用户数据。上游仓库及其历史保持原状。

## Decisions

- 由 fork 的 `Cargo.toml` 与 `Cargo.lock` 管理插件、索引工具、共享字典依赖及内嵌视图。[迁移对照表](migration.md) 记录原 28 项输入及宿主、插件的文件去向。具体功能的符号边界沿用各行为变更，路径以此表为准。
- `crates/skwir/src/lib.rs::at_start` 调用 `crates/skwir/src/tag_categories.rs::spawn_loader`。内嵌视图 `crates/venire-view/src/lib.rs::init_skwir_app` 与独立程序共享初始化。字典只读快照来自 Ptilo，更新时整体比对源目录并保留许可。标题栏修改见 `fix-skwir-top-input-drag`。
- Wulfperl 的 `embed/skwir-nsh-host/src/main.rs` 和 `embed/skwir-macos-view/src/lib.rs` 在 `init_skwir_app`、`handle_embedded_open` 和 `handle_open_entry` 中适配新接口。该宿主工作区仍使用自己的 `embed/Cargo.lock`，路径依赖同一子模块。
- Venire 的 `tools/skwir/prepare.py` 通过 `prepare` 和 `validate` 检查工作树、远端和分支。开发者可用 `SKWIR_SOURCE` 或本地链接调试。`pinned_checkout` 验证 `fork.lock` 中的提交属于远端分支历史，检出该提交并校验源码树。`source_tree` 在临时索引计算含新文件的版本。CI 禁用本地链接，显式来源也要匹配锁。
- `embed_macos.sh` 与 `package_standalone_dmg.sh` 共用解析入口和锁定构建。独立版通过 `source_version` 记录提交和源码树，复用时核对主程序与十个工作进程的 SHA-256 摘要。签名前再次核对复制后的文件，防止共用输出目录时混入另一版辅助程序。两条路径都附带字典许可。`verify_macos.sh` 检查内嵌 ABI、架构和签名。`sync_gpui_host.py::sync_tree` 只为通用包导出 GPUI 差异，产物不进入 Skwir 构建。

## 测试兼容性

`crates/ui/src/color_filter.rs`、`stack.rs`、`tags.rs` 与 `properties.rs` 的单元测试改用 `EntryId::place`。标签测试从 crate 根导入 `Provenance`，属性测试向 `entry_groups` 传入可选笔记与默认用户。保留原行为断言。

`crates/plugins/open-with/src/lib.rs::SearchProviderFixture` 用公开的 `PathProvider` 在真实目录上构造搜索状态。文件夹和指向文件夹的符号链接都要打开新标签页。

Venire 在 `tools/skwir/smoke.sh` 和 `tools/skwir/engine_smoke.sh::run_probe` 为离屏测试隔离用户目录。`engine_smoke.dart::main` 按当前宿主接口接收位置事件。`EngineSmoke.swift::probe` 为隐藏窗口显式触发 Flutter 控制器的 `viewWillAppear`，以便引擎启动。两个测试均覆盖纹理和直接渲染。

## Risks / Trade-offs

本地锁定树在子仓发布前无法从远端检出。发布顺序为先验证和发布 fork，再对齐 Wulfperl 的 gitlink、来源清单与 Venire 的锁，最后在空缓存中验证 CI。回退时选择已发布且包含相同宿主接口的版本，同步恢复双方锁定记录。上游更新需在 fork 中复核 GPUI、宿主回调和插件注册。
