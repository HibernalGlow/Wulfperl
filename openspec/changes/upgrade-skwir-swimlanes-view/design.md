## Context

Skwir 的 `BoardView`（ID 为 `"board"`）位于 `vendor/skwir/crates/ui/src/views/board.rs`，现有实现会在 `render` 时自动对列表中的子文件夹派发 `expand`，固定使用 `COLUMN_W = 240`、`CARD_H = 48`、`PICTURE = 36` 的左图右文卡片，且 `Zooms::Nothing` 不支持缩放。`GridView` 已具备 `VisibleCovers`、`folder_cover`、`mosaic` 与 `archive_match_cover` 封面能力。

## Goals / Non-Goals

**Goals:**
- 独立注册「泳道 / Swimlanes」与「看板 / Board」。旧会话和命令继续按 `board` 打开原看板，泳道使用 `swimlanes`。
- 搜索结果默认收起子文件夹并使用全宽多列平铺，把空间还给搜索命中项。
- 提供按最小文件夹分组与向上合并等级（LCA 相对最大深度），自然聚合同父目录子文件夹。
- 支持泳道单列及全局折叠，折叠窄轨仍保留拖放投放能力。
- 支持 `compact`（左图右文）与 `gallery`（上大图下文）两种卡片形态及 5 档缩放，并复用 `GridView` 封面渲染。

**Non-Goals:**
- 不修改 `GridView` 自身渲染逻辑或 `venire.DESIGN` token。
- 不更改 `board` 内部视图 ID 或引入跨仓库数据迁移。
- 不在未获授权前提交/推送子仓或更新 `tools/skwir/fork.lock`。

## Decisions

### 1. 设置与会话契约
- `ui.swimlanes_search_expand`（bool，默认 `false`）：搜索态下是否展开子文件夹为泳道列。
- `ui.swimlanes_group_by_folder`（bool，默认 `false`）：多文件夹场景是否按最小文件夹成列分组。
- `ui.swimlanes_folder_merge_level`（设置以字符串枚举存储，运行时为 u32，默认 `0`，范围 `0..=6`）：相对最长公共祖先最大深度的向上合并级数。
- `ui.swimlanes_card_style`（`"compact"` | `"gallery"`，默认 `"compact"`）：左图右文或上大图下文卡片形态。
- `session.swimlanes_zoom`（u32，`SWIMLANES_ZOOMS = [64, 96, 128, 176, 224]`，默认 `96`）：卡片缩略图缩放档位。`Compact` 默认档保持 `36px` 缩略图 / `48px` 卡片高 / `240px` 列宽。
- 对应设置分区：`section::SWIMLANES`（位于 `page::VIEWS` 中 `section::GRID` 之后）。
- 对应窗口命令（均加入 `KEEPS`）包括 `ui.swimlanes_show_paths`、`ui.swimlanes_scroll_names`、`ui.swimlanes_search_expand`、`ui.swimlanes_group_by_folder`、`ui.swimlanes_folder_merge`、`ui.swimlanes_card_style`。

### 2. 四模式渲染判定矩阵
- `is_search`: `shown.is_some_and(|l| app.is_search_result_location(l)) || (pane.is_filtered() && pane.lens().is_none())`
- `multi_folder`: `shell.column_applies(Detail::Folder)`
1. **FolderGrouped**: `multi_folder && (pane_group_key == Some(SortKey::Folder) || (!pane_grouped && prefs.swimlanes_group_by_folder))` → 收起 `expanded` → `build_folder_swimlanes` 列模式。
2. **PaneGrouped**: `pane_grouped`（非 Folder 分组）→ 收起 `expanded` → `group_columns_capped(..., MAX_GROUP_COLUMNS)` 列模式。
3. **FlatResults**: `is_search && !prefs.swimlanes_search_expand` → 收起 `expanded` → `uniform_grid` 全宽平铺多列（支持框选与 `zoom_wheel`）。
4. **ClassicColumns**: 其余情况 → 原有 `columns()` + 按需 `expand` 列模式。

### 3. 文件夹分组与合并算法（`views/swimlanes/grouping.rs`）
- 计算所有有效父目录按 `Path::components()` 的最长公共祖先 `lca`。
- 对每个目录计算相对 `lca` 的深度 `rel_depth`，求全局 `max_depth`。
- 给定 `merge_level`，`effective_merge = merge_level.min(max_depth)`，`target_depth = max_depth - effective_merge`。若 `rel_depth <= target_depth` 保留原目录，否则截断至 `lca` 后前 `target_depth` 个组件。
- 结果统计每泳道吸收的原始最小文件夹数 `merged_folders`，按自然排序键排列并遵循升降序；泳道内维持 `list.sorted` 顺序。
- 为文件夹泳道计算相对 `lca` 的父路径作为副标题 `subtitle` 消歧；无磁盘路径条目统一归入 `"No folder"` / `"无文件夹"` 泳道。
- 超过 `MAX_GROUP_COLUMNS = 64` 时，末列聚合剩余分组并使用 `views_swimlanes_more_groups`。

### 4. 模块与符号边界
- `crates/core/src/settings.rs`: `section::SWIMLANES`
- `crates/ui/src/views/mod.rs::specs` 保留原看板的 `alternate()` 注册，新增默认有按钮的 `view::SWIMLANES`，由独立的 `SwimlanesView` 渲染。
- `crates/ui/src/toolbar.rs::asset` 注册 `crates/ui/assets/toolbar/swimlanes.svg`。在 `view.rs` 的 `board_and_swimlanes_have_distinct_renderers_and_controls` 验证两个渲染器、图标、按钮和缩放的独立性。
- `crates/ui/src/embed.rs::prepare_embedded_app` 声明设置和会话，`mount_embedded_shell` 仅从会话恢复视图和缩放，窗口布局由宿主管理。`embedded_swimlanes_register_preferences_and_session_storage` 覆盖嵌入初始化。
- `crates/ui/src/views/swimlanes/grouping.rs::folder_label` 将文件夹名称的换行显示为 ↵，使控制字符在固定高度的标题内可见。
- `crates/ui/src/views/grid.rs` & `crates/ui/src/views/grid/covers.rs`: 导出 `pub(crate)` 封面与几何辅助函数
- `crates/ui/src/view.rs`: `Zooms::Swimlanes`、`PaneView::folder_merge_depth`
- `crates/ui/src/settings.rs`: 6 个 `SWIMLANES_*` 常量与 `page::VIEWS` 声明
- `crates/ui/src/session.rs`: `Session::swimlanes_zoom` 与文件选择窗口的 `Looks::swimlanes_zoom`
- `crates/ui/src/commands.rs` & `crates/ui/src/palette.rs`: 6 条命令声明与面板入口
- `crates/ui/src/shell.rs`: `Preferences` 6 字段、`Shell::swimlanes_zoom`、`zoom_to`、`run_ui`、设置同步
- `crates/ui/src/address.rs`: `view_options` 泳道分支
- `crates/ui/src/views/swimlanes/mod.rs` 管理 `SwimlanesView`、`decide_mode`、`folder_toggle`、`folder_merge_steps` 和 `column_offsets`。
- `crates/ui/src/views/swimlanes/flat.rs` 的 `SwimlanesView::render_flat` 按搜索结果顺序绘制网格并保留选中项的滚动锚点。
- `crates/ui/src/views/swimlanes/column.rs` 的 `column` 与 `render_collapsed_column` 共用 `attach_column_drop`。
- `crates/ui/src/views/swimlanes/{card,grouping,bar,tests}.rs` 包含卡片、分组、控制条和回归测试。菜单与控制条的合并级数均受当前结果的最大深度限制。
- `crates/{core,ui}/l10n/{en,zh-Hans}.ftl` 提供中英文文案，`crates/skwir/src/catalogs.rs` 由文案工具生成。

### 5. 折叠交互与封面隔离
- 按 `Location` 在 `SwimlanesView::collapsed` 记录折叠态，`reset()` 清空；折叠态泳道宽 `scale.px(38.)`，不挂载 `uniform_list`，点击轨道展开，保留拖放接收。
- `kept::across` 使用各列实际累计 `(start_x, width)` 偏移，适配展开列与折叠窄轨混排。
- 每列持有独立的 `Rc<RefCell<VisibleCovers>>`，平铺模式使用 `flat_covers`，防止跨列互相取消封面请求。

### 6. 列头与搜索状态
- `ui.swimlanes_show_paths` 和 `ui.swimlanes_scroll_names` 分别控制小字路径和悬停滚动，默认开启，使用同名窗口命令。
- `views/swimlanes/grouping.rs::parent_subtitle` 优先给出相对父路径，没有相对部分时使用缩写主目录的父路径。`column.rs::column` 以正文和小字分行显示，`title.rs::FolderTitle` 只滚动溢出的文件夹名。
- `crates/core/src/location.rs` 的 `OpenLocation::search_progress` 默认返回空。`crates/plugins/query/src/provider.rs` 在 `Shared::start` 重置 `WalkProgress`，由 `Batcher::walking` 隔离各次搜索，`consider` 累计检查次数，每 128 项采样一次父目录叶名。`QueryLocation::search_progress` 直接从内存返回 `SearchProgress`，包括耗时，不记录完整路径。
- `crates/ui/src/loading.rs` 的 `Shell::sync_loading` 沿用 200 ms 延迟，搜索期间每秒唤醒一次。`shell.rs::render_pane` 仅在泳道工具条实际渲染时让 `loading::message` 省去普通搜索横幅，保留错误与重连。`views/swimlanes/bar.rs` 的 `render_bar`、`search_status` 和 `search_label` 复用 `status.rs::searching`，在中间区域显示可截断的单行进度，结束后移除。

## 大图与纵向空间

- `views/grid.rs::tile` 和 `arriving_cell` 供两个视图共用。泳道通过 `Shell::grid_captions` 读取适用于当前位置的字段，复用 `Shell::row_data`、`caption_columns` 和地址栏「名称下方」菜单。
- `views/grid.rs::uses_grid_tiles` 供 `address.rs::view_options` 和 `views/list.rs::Shell::fields_shown` 共用，确保勾选图片尺寸、时长或拍摄时间后，泳道大图按需请求对应元数据。网格设置即时共享，泳道缩放和文件夹合并等级仍单独保存。
- `views/swimlanes/packing.rs` 按实际视口宽度先铺开多列，再按原顺序把短组放入能容纳整组的最短列。高度包含列头、路径、到达项及网格卡片的说明行。视口、缩放、字段和折叠状态变化后重新计算。窄轨与过高的组独占列。每组保留原始位置、滚动状态和拖放目标。
- `SwimlanesView` 用组到列的映射定位选择项，上下键可跨越同列组边界，左右键跳到相邻展开列的相近位置。纵向叠放仅改变展示，原有文件夹合并仍在分组阶段完成。

## Risks / Trade-offs
- `uniform_grid` 在 `FlatResults` 模式下需使用固定卡片高度与 `TileHeights`，保证无分组平铺与滚动锚点稳定。
- 切换 `ui.swimlanes_group_by_folder` 时同步处理 `GroupBy::Key(SortKey::Folder)` / 其他分组冲突，避免按钮状态与窗格分组不一致。
- `crates/ui/l10n/{en,zh-Hans}.ftl` 存在既有属性标签本地改动，本次仅做定向替换与末尾追加，避免覆盖。

## 网格横排和泳道横向浏览

在 skwir-ui 的 elements/uniform_grid.rs 中由 Slots 统一计算标题分段、置顶、卡片位置和命中区域，views/grid.rs 的 grid_groups 与 nav 使用同一物理行。views/groups.rs 保留完整的分组标识与可访问名称。ui.grid_pack_folders 通过 settings、commands、shell、address 和中英文目录接入。独立设置默认开启，关闭沿用原布局。折叠组单独占标题行。

泳道仅移动分组容器的水平滚动位置。views/swimlanes 的 mod、bar 与导航辅助代码使用实际列宽，保留原有选择、搜索进度、缩放和长列的垂直滚动。
