## Context

适用 Skwir v0.11.0 上游基线 `82bc1a359ce3c3c2abcaf068fa203c01af733bab`。

在当前实现中，从搜索结果列表打开文件夹、位置、符号链接目录、包内容、虚拟压缩包或执行 `show_in_folder` 均直接调用 `app.navigate(pane, location)`（或内嵌模式返回 `OpenEntryOutcome::Navigate(dest)`），导致当前搜索窗格的搜索结果被原地替换。尽管已有搜索保留机制 保证后台搜索标签页不休眠，但缺少“从搜索中打开时默认使用新标签页”的开关与路由逻辑。

## Goals / Non-Goals

- 目标：
  - 新增默认开启的持久化布尔设置 `core.search_open_in_tab`（默认 `true`）。
  - 在 `query:`、`pool:` 与无 lens 的目录内过滤状态下打开文件夹/位置/符号链接目录/包内容/`show_in_folder`/内嵌虚拟位置时，新开激活标签页（`show = true`），保留原搜索标签页在后方。
  - 开关关闭时维持原地导航行为；未过滤的普通文件夹不受影响；单标签对话框/查看器窗口经由 `App::new_tab` 的 `one_tab_pane` 自动回退为原地导航。
  - 在 Settings → General → Tabs、View 菜单（非对话框/查看器窗口）以及命令面板（`ui.search_open_in_tab`，纳入 `KEEPS`）提供开关。
  - 在锁定的 fork 源码上同时检查独立版与内嵌入口。
- 非目标：
  - 保留 skwir-org/skwir 上游工作树，修改只落在自维护 fork。
  - 不改变 `venire.DESIGN` 设计 token。
  - 不影响在外部应用程序中打开普通文件（如图片/PDF）的行为。

## Decisions

以下修改位于 HibernalGlow/skwir 的 `venire` 分支。

1. `crates/core/src/tabs.rs`：
   - 新增常量 `pub const SEARCH_OPEN_IN_TAB_KEY: &str = "core.search_open_in_tab";`。
   - 在 `impl App` 新增 `search_open_in_tab`、`is_search_result_location`（`self.is_search(location) || &*location.scheme == "pool"`）、`opens_search_in_new_tab`（开关为真且当前窗格位置为搜索结果或 `p.is_filtered() && p.lens().is_none()`）与 `open_location_from`（调用 `self.new_tab(Some(self.files_of(pane)), Some(location.clone()), true)` 或 `self.navigate(pane, location)`，返回目标 `PaneId`）。
   - 在 `tabs::register` 注册 `SEARCH_OPEN_IN_TAB_KEY` 到 `section::TABS`（默认 `true`）。
   - 在 `mod tests` 之前新增独立 `#[cfg(test)] mod search_open_in_tab_tests`。
2. `crates/core/src/app.rs`：
   - `show_in_folder` 改用 `let target_pane = app.open_location_from(pane, &Location::from_path(parent))?; app.reveal(target_pane, name.to_owned());`。
3. `crates/core/l10n/{en,zh-Hans}.ftl`：
   - 在 `tabs_sleep_description_more` 后新增 `tabs_search_open_in_tab`、`tabs_search_open_in_tab_description`、`tabs_search_open_in_tab_description_more`。
4. `crates/plugins/open-with/src/lib.rs`：
   - `open_targets` 的单个位置、单个非包目录及异步解析为目录的符号链接/未知项分支改为 `app.open_location_from`。
   - `show_package_contents` 改为 `app.open_location_from(pane, &location)?;`。
   - 在 `mod tests` 新增针对搜索位置打开目录与符号链接的单元测试。
5. `crates/ui/src/shell.rs`：
   - `Preferences` 与 `Preferences::default` 新增 `search_open_in_tab: true`。
   - `Shell::run_ui` 新增 `"search_open_in_tab"` 分支并调用 `crate::settings::remember`。
   - `Shell::open_fallback` 在 `self.app.opens_search_in_new_tab(self.pane)` 时调度 `tab.new`（`show: true`），否则调度 `navigate`。
   - `Shell::sync` 同步读取 `skwir_core::tabs::SEARCH_OPEN_IN_TAB_KEY`（默认 `true`）。
6. `crates/ui/src/commands.rs`：
   - `const KEEPS` 追加 `"ui.search_open_in_tab"`。
   - `declare_all` 在 `Topic::Tabs` 区块声明 `ui.search_open_in_tab`（`declare::<On>`）。因属于 `Topic::Tabs` 且无冗余 `IN_DIALOGS`/`NOT_IN_DIALOGS` 标注，自动满足 `commands.rs` 契约测试。
7. `crates/ui/src/address.rs`：
   - `view_panel` 在 `shell.chooser.is_none() && shell.viewer.is_none()` 时添加 View 菜单开关项 `menu-search-open-in-tab`（触发 `ui.search_open_in_tab`）。
8. `crates/ui/l10n/{en,zh-Hans}.ftl`：
   - 按字母序位置新增 `address_search_open_in_tab*` 与 `commands_search_open_in_tab*`。
9. `crates/venire-view/src/lib.rs`（仅 Venire 内嵌层）：
   - `on_open_entry` 回调在 `rossi_plugin::handle_entry` 返回 `OpenEntryOutcome::Navigate(dest)` 时，若 `app_for_open.opens_search_in_new_tab(active_pane)` 为真，则升级为 `OpenEntryOutcome::OpenInNewTab(dest)`。

## Risks / Trade-offs

- **与 `lens` 过滤区分**：带 `lens` 的过滤会在导航时沿用至新位置，本开关仅把“无 lens 的目录内过滤”（`p.is_filtered() && p.lens().is_none()`）视作临时搜索状态，避免误伤常规带 lens 浏览。
- **默认开启行为变化**：旧用户默认行为会从“原地替换搜索结果”变为“新标签页打开”，可在 Settings → General → Tabs 或 View 菜单一键关闭恢复原状。
- 回退时在 fork 同步恢复搜索路由和内嵌适配，并更新锁定版本。
- **实机验证**：重打包并替换运行中的 `/Applications/Wulfperl.app` 不在本次自动执行范围内，保留于 `Needs Verification`。
