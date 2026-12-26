## Why

在 Skwir（独立版 Wulfperl 及 Venire 内嵌模式）处于搜索状态时，双击或回车打开文件夹、符号链接目录、虚拟位置、包内容、虚拟压缩包，或执行“在文件夹中显示”（`show_in_folder`）会直接在当前窗格导航并替换搜索结果列表，打断检索流程并丢失当前浏览上下文。

## What Changes

- 变更分类为 `FEATURE`、`BEHAVIOR`（无 `VISUAL` 设计 token 变更，不修改 `venire.DESIGN`）。
- 新增持久化开关 `core.search_open_in_tab`（默认 `true`），在设置 **General → Tabs**、地址栏 **View 菜单** 和命令面板（`ui.search_open_in_tab`）中暴露“搜索中打开默认以新标签页打开”。
- 在 `skwir-core` 中新增统一的搜索态判定与打开辅助函数：`App::search_open_in_tab`、`App::is_search_result_location`、`App::opens_search_in_new_tab`、`App::open_location_from`。
- 搜索态覆盖 `query:`（`app.is_search`）、增量搜索预设池 `pool:` 以及无 lens 的目录内过滤（`pane.is_filtered() && pane.lens().is_none()`）。
- 将 `open`（`open-with` 插件中的文件夹、位置、指向文件夹的符号链接）、`open_with.show_package_contents`、`Shell::open_fallback`、`show_in_folder` 以及 Venire 内嵌适配层 `crates/venire-view/src/lib.rs` 的 `on_open_entry` 统一接入新开关。

## Capabilities

### New Capabilities

- `skwir-search-open-in-tab` 规定搜索结果视图下打开目标默认在新标签页中打开、开关关闭时原地替换以及开关在设置/视图菜单/命令面板中的持久化暴露契约。

### Modified Capabilities

无。

## Impact

在 fork 更新搜索路由和内嵌适配层 `crates/venire-view/src/lib.rs`。无需数据迁移。
