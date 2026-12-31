## Why

在 Skwir（Wulfperl 独立版与 Venire 内嵌视图）中，标签右键菜单目前只提供原地筛选（「在此显示其文件」）和打开标签位置（「打开标签」），缺少直接为该标签发起干净独立新搜索的入口。用户希望保留现有右键菜单，同时能从菜单中直接在新标签页打开该标签的全新搜索，不覆盖当前页面或当前搜索结果。

## What Changes

- 变更分类为 `FEATURE`、`BEHAVIOR`（无 `VISUAL` 设计 token 变更，不修改 `venire.DESIGN`）。
- 在 `skwir-plugin-query` 的 `query.location` 命令中支持 `facet: "ai"`，安全格式化 AI 标签查询项（`ai:<tag>`），并拒绝空或纯空白值。
- 在 `skwir-plugin-tags` 中新增 `tags.search` 命令，按当前窗格路径、trail 基准目录（当前搜索根目录、`tags:` 目录作用域等）或主文件夹解析根目录，调用 `query.location` 构造干净 `query:` 位置；在多标签窗口默认通过 `App::new_tab_as_kept` 在新激活标签页中打开（不继承当前筛选/透镜），在单标签对话框中原地打开（`tab: false`）。
- 在 `tags.tag_menu`（覆盖属性面板手动/AI 标签、列表/网格/看板/预览头部标签及侧栏标签胶囊）与 `tags.place_menu`（覆盖 `tags:` 位置中单选标签）的 `0..99` 导航组顶部（order `9`）新增「在新标签页中搜索 / Search in New Tab」（单标签对话框降级为「打开新的搜索 / New Search」），保留全部既有菜单项。

## Capabilities

### New Capabilities

- `skwir-tag-menu-new-search` 规定标签右键菜单发起独立新搜索的行为、AI 标签查询支持、搜索范围继承以及单标签对话框降级契约。

### Modified Capabilities

无。

## Impact

在 Skwir fork（`HibernalGlow/skwir:venire`）修改 `skwir-plugin-query`、`skwir-plugin-tags` 及其 `en.ftl`/`zh-Hans.ftl` 本地化，并在 `crates/skwir/tests/search_tags.rs` 补充端到端集成测试。无需数据迁移。
