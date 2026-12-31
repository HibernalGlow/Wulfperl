## Context

沿用原生目录 settings.toml、Freya projects/skwir/settings.toml 和共享 data.toml。旧覆盖层中的手工项目允许只读导入。无需独立版运行或另配网络服务。

## Decisions

Rossi 的 `sync_service.dart` 在 Freya 租约内调用 `FreyaSyncLease.sync_skwir`。由 `rust/skwir_sync` 在本地解析已知文件，生成 `blocks.skwir`。设置按宿主和键、清单按身份独立记时。仅接受指定字段，远端不指定文件落点。读取依据为 Skwir 的 `Settings::default_path/default_data_path`、`crates/venire-view/src/freya_config.rs::resolve_paths` 与收藏插件的 `FavoriteRecord`。不修改 fork、发布指针或凭据。

## Risks

旧客户端重新上传可能遗漏新块。显式强制覆盖保留原有整包替换语义。打开中的窗口可能需要重新载入。
