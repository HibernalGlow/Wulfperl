## Why

现有 Skwir「看板」（Board）视图在搜索结果下会默认原地展开匹配到的子文件夹并占用横向列宽，导致搜索结果本身被挤压；同时按文件夹分组缺少向上合并共享父级的能力、泳道列不能折叠，卡片也固定为单一紧凑的左图右文小缩略图。

本变更新增独立的「泳道 / Swimlanes」视图（`swimlanes`），保留原始「看板 / Board」（`board`）。泳道让搜索结果默认平铺占满全宽，支持按最小文件夹分组与合并等级向上聚合、单列/全局折叠，以及左图右文/上大图下文切换与多档缩略图缩放。

## What Changes

- 变更分类为 `FEATURE`、`BEHAVIOR`、`VISUAL`（仅作用于 Skwir 内部 GPUI 主题；不涉及 Flutter `venire.DESIGN` token，不修改 `venire.DESIGN`）。
- 视图菜单同时提供「看板」和「泳道」。泳道默认在地址栏旁显示独立按钮，原看板的按钮偏好、会话和命令保持原样。
- 搜索结果（`query:`、`pool:` 或无 lens 的目录内过滤）默认不展开子文件夹，使用全宽多列平铺展示搜索命中项；提供 `ui.swimlanes_search_expand` 开关（默认 `false`）切回展开子文件夹列。
- 多文件夹场景支持 `ui.swimlanes_group_by_folder`（默认 `false`）按最小文件夹成列分组，并新增 `ui.swimlanes_folder_merge_level`（默认 `0`，范围 `0..=6`）按最长公共祖先（LCA）相对最大深度向上合并父文件夹泳道；超过 64 列时末列汇总剩余分组，文件夹名称下方可显示小号父路径，长名称可悬停横向滚动。两个选项独立保存。
- 泳道工具条在搜索期间显示实时命中数，并在可用时显示已检查项数、耗时和最近扫描的文件夹，省去独占一行的搜索提示。
- 泳道列支持单列折叠/展开（折叠为 38px 窄轨并保留拖放目标）与顶部「全部折叠 / 全部展开」。
- 卡片支持 `ui.swimlanes_card_style`（`compact` 左图右文 / `gallery` 上大图下文）与 `session.swimlanes_zoom` 5 档缩放（支持顶部按钮、视图菜单与 `Ctrl+滚轮`），并复用网格视图的文件夹封面、标签马赛克与压缩包命中页封面逻辑。
- 大图沿用网格的卡片、填充方式与「名称下方」字段。保留多列，短文件夹组可在同一列上下叠放，长组独占一列。
- 在顶部轻量控制条、视图菜单与设置页「文件夹与视图 → 泳道」同步暴露相关开关。

- 网格按文件夹分组时可并排放置相邻短组，开关独立保存。泳道可用滚轮、拖动和跳列按钮横向浏览。

## Capabilities

### New Capabilities

- `skwir-swimlanes-view` 规定看板与泳道独立注册、搜索结果默认平铺与子文件夹展开开关、按最小文件夹分组与合并等级聚合、同叶名消歧、单列/全局折叠、卡片形态切换及缩略图缩放持久化契约。

### Modified Capabilities

无。

## Impact

仅修改 Wulfperl 子模块 `vendor/skwir`（`HibernalGlow/skwir:venire` 分支）中 `skwir-core`（设置分区、搜索进度接口与 l10n）、`skwir-plugin-query`（搜索进度采样）与 `skwir-ui`（视图、设置、会话、命令、菜单与本地化），并同步生成 `skwir` 的本地化目录。保留 `views/board.rs` 的原实现。新增 `views/swimlanes/`、`assets/toolbar/swimlanes.svg`，在 `toolbar.rs::asset` 注册图标。通过 `embed.rs::prepare_embedded_app` 注册设置及会话，在 `mount_embedded_shell` 恢复视图与缩放。
