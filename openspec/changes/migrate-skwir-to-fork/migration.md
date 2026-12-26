# 迁移对照表

旧输入以文件名追溯。下列路径相对于 HibernalGlow/skwir，文件级明细由原清单导出。

## 分支维护规则

- `AGENTS.md`

## workspace.patch

- `Cargo.lock`
- `Cargo.toml`

## macos.patch

- `vendor/zed/crates/gpui_apple/src/metal_renderer.rs`
- `vendor/zed/crates/gpui_macos/src/events.rs`
- `vendor/zed/crates/gpui_macos/src/platform.rs`
- `vendor/zed/crates/gpui_macos/src/window_appearance.rs`
- `vendor/zed/crates/gpui_platform/src/gpui_platform.rs`

## macos_title_bar.patch

- `crates/ui/Cargo.toml`
- `crates/ui/src/finishing.rs`
- `crates/ui/src/settings.rs`
- `crates/ui/src/shell.rs`

## window.patch

- `vendor/zed/crates/gpui_macos/src/window.rs`

## shell.patch

- `crates/core/src/app.rs`
- `crates/core/src/settings.rs`
- `crates/skwir/src/lib.rs`
- `crates/skwir/src/main.rs`
- `crates/ui/src/address.rs`
- `crates/ui/src/desktop_style.rs`
- `crates/ui/src/finishing.rs`
- `crates/ui/src/lib.rs`
- `crates/ui/src/menu.rs`
- `crates/ui/src/shell.rs`
- `crates/ui/src/theme.rs`

## folder_covers.patch

- `crates/plugins/thumbnails/src/folder_covers.rs`
- `crates/plugins/thumbnails/src/lib.rs`
- `crates/ui/src/views/grid.rs`

## folder_loading.patch

- `crates/core/src/metadata.rs`
- `crates/core/src/workspace.rs`
- `crates/plugins/thumbnails/src/folder_covers.rs`
- `crates/plugins/thumbnails/src/lib.rs`
- `crates/ui/src/views/grid.rs`
- `crates/ui/src/views/grid/covers.rs`

## archive_match_cover.patch

- `crates/ui/src/views/grid.rs`

## single_click.patch

- `crates/ui/l10n/zh-Hans.ftl`
- `crates/ui/src/address.rs`
- `crates/ui/src/commands.rs`
- `crates/ui/src/dnd.rs`
- `crates/ui/src/list.rs`
- `crates/ui/src/settings.rs`
- `crates/ui/src/shell.rs`
- `crates/ui/src/views/entry.rs`

## tagspaces_rating.patch

- `crates/plugins/tagspaces/src/lib.rs`
- `crates/plugins/tagspaces/src/tests.rs`

## query_path_exclude.patch

- `crates/plugins/query/src/assist.rs`
- `crates/plugins/query/src/lang.rs`
- `crates/plugins/query/src/lens.rs`
- `crates/plugins/query/src/lib.rs`

## query_presets.patch

- `crates/plugins/query/src/lib.rs`
- `crates/plugins/query/src/saved.rs`

## search_tab_preserve.patch

- `crates/core/src/tabs.rs`
- `crates/ui/src/tabs.rs`

## search_pool_wire.patch

- `crates/skwir/Cargo.toml`
- `crates/skwir/src/lib.rs`

## system_menu_wire.patch

- `crates/skwir/Cargo.toml`
- `crates/skwir/src/lib.rs`

## light_reader_wire.patch

- `crates/skwir/Cargo.toml`
- `crates/skwir/src/lib.rs`

## tagspaces_index_wire.patch

- `crates/skwir/Cargo.toml`
- `crates/skwir/src/lib.rs`

## tag_pins_ui.patch

- `crates/core/src/registry.rs`
- `crates/plugins/tags/l10n/zh-Hans.ftl`
- `crates/plugins/tags/src/sidebar.rs`
- `crates/ui/src/sidebar.rs`
- `crates/ui/src/tags.rs`

## tag_categories.patch

- `crates/core/src/lib.rs`
- `crates/core/src/tag_categories.rs`
- `crates/plugins/query/src/facets.rs`
- `crates/plugins/query/src/lang.rs`
- `crates/ui/src/quick_filters.rs`

## tag_categories_ui.patch

- `crates/plugins/tags/src/sidebar.rs`
- `crates/ui/src/properties.rs`
- `crates/ui/src/sidebar.rs`
- `crates/ui/src/tags.rs`

## tag_categories_standalone.patch

- `crates/skwir/Cargo.toml`
- `crates/skwir/src/lib.rs`

## tagspaces_provenance.patch

- `crates/core/src/entry.rs`
- `crates/core/src/notes/edit.rs`
- `crates/core/src/notes/mod.rs`
- `crates/plugins/query/src/lang.rs`
- `crates/plugins/tags/src/attrs.rs`
- `crates/plugins/tags/src/count.rs`
- `crates/plugins/tags/src/finder.rs`
- `crates/plugins/tags/src/xdg.rs`
- `crates/plugins/tagspaces/src/lib.rs`
- `crates/plugins/tagspaces/src/tests.rs`
- `crates/plugins/xmp/src/lib.rs`
- `crates/plugins/xmp/src/packet.rs`

## ui_ai_tags_layer.patch

- `crates/plugins/tags/src/browse.rs`
- `crates/plugins/tags/src/lib.rs`
- `crates/ui/src/menu.rs`
- `crates/ui/src/properties.rs`
- `crates/ui/src/quick_filters.rs`
- `crates/ui/src/tags.rs`
- `crates/ui/src/views/entry.rs`

## view_stack.patch

- `crates/ui/src/commands.rs`
- `crates/ui/src/lib.rs`
- `crates/ui/src/list.rs`
- `crates/ui/src/shell.rs`
- `crates/ui/src/stack.rs`
- `crates/ui/src/views/grid.rs`

## view_color_filter.patch

- `crates/ui/src/color_filter.rs`
- `crates/ui/src/lib.rs`
- `crates/ui/src/list.rs`
- `crates/ui/src/quick_filters.rs`
- `crates/ui/src/shell.rs`
- `crates/ui/src/thumbs.rs`

## macos_title_bar_drag.patch

- `crates/ui/src/address.rs`
- `crates/ui/src/finishing.rs`
- `vendor/zed/crates/gpui_macos/src/window.rs`

## search_open_in_tab.patch

- `crates/core/l10n/en.ftl`
- `crates/core/l10n/zh-Hans.ftl`
- `crates/core/src/app.rs`
- `crates/core/src/tabs.rs`
- `crates/plugins/open-with/src/lib.rs`
- `crates/ui/l10n/en.ftl`
- `crates/ui/l10n/zh-Hans.ftl`
- `crates/ui/src/address.rs`
- `crates/ui/src/commands.rs`
- `crates/ui/src/shell.rs`

## tag_fuzzy_predict.patch

- `crates/plugins/query/Cargo.toml`
- `crates/plugins/query/src/assist.rs`
- `crates/plugins/query/src/field.rs`

## view

- `crates/venire-view/Cargo.toml`
- `crates/venire-view/src/archive_provider.rs`
- `crates/venire-view/src/freya_config.rs`
- `crates/venire-view/src/lib.rs`
- `crates/venire-view/src/rossi_book_nav.rs`
- `crates/venire-view/src/rossi_penetration.rs`
- `crates/venire-view/src/rossi_plugin.rs`
- `crates/skwir/src/tag_categories.rs`（合并两个入口的加载器）

## plugins/search_pool

- `crates/plugins/search-pool/Cargo.toml`
- `crates/plugins/search-pool/src/archive_index.rs`
- `crates/plugins/search-pool/src/lib.rs`
- `crates/plugins/search-pool/src/provider.rs`
- `crates/plugins/search-pool/src/refresh.rs`
- `crates/plugins/search-pool/src/store.rs`

## plugins/light_reader

- `crates/plugins/light-reader/Cargo.toml`
- `crates/plugins/light-reader/src/lib.rs`

## plugins/system_menu

- `crates/plugins/system-menu/Cargo.toml`
- `crates/plugins/system-menu/src/cache.rs`
- `crates/plugins/system-menu/src/lib.rs`
- `crates/plugins/system-menu/src/macos_services.rs`
- `crates/plugins/system-menu/src/menumate.rs`
- `crates/plugins/system-menu/src/reveal.rs`

## plugins/tagspaces_indexer

- `crates/tagspaces_indexer/Cargo.toml`
- `crates/tagspaces_indexer/src/archive.rs`
- `crates/tagspaces_indexer/src/export.rs`
- `crates/tagspaces_indexer/src/lib.rs`
- `crates/tagspaces_indexer/src/parser.rs`
- `crates/tagspaces_indexer/src/scanner.rs`
- `crates/tagspaces_indexer/src/store.rs`

## plugins/tagspaces_index

- `crates/plugins/tagspaces-index/Cargo.toml`
- `crates/plugins/tagspaces-index/src/lib.rs`

## plugins/skwir_index_cli

- `crates/skwir_index_cli/Cargo.toml`
- `crates/skwir_index_cli/src/main.rs`

## ptilo-dictionary

- `crates/ptilo-dictionary/LICENSE`
- `crates/ptilo-dictionary/README.md`
- `crates/ptilo-dictionary/Cargo.toml`
- `crates/ptilo-dictionary/src/cross_site.rs`
- `crates/ptilo-dictionary/src/fuzzy.rs`
- `crates/ptilo-dictionary/src/importer.rs`
- `crates/ptilo-dictionary/src/lib.rs`
- `crates/ptilo-dictionary/src/manifest.rs`
- `crates/ptilo-dictionary/src/models.rs`
- `crates/ptilo-dictionary/src/parsers.rs`
- `crates/ptilo-dictionary/src/query.rs`
- `crates/ptilo-dictionary/src/resolver.rs`
- `crates/ptilo-dictionary/src/schema.rs`
- `crates/ptilo-dictionary/src/store.rs`
- `crates/ptilo-dictionary/src/sync_state.rs`
- `crates/ptilo-dictionary/src/tests.rs`

## host

- `crates/skwir/src/tag_categories.rs`
- `crates/ui/src/embed.rs`
- `vendor/zed/crates/gpui_apple/src/metal_target.rs`
- `vendor/zed/crates/gpui_macos/src/host_frame.rs`
