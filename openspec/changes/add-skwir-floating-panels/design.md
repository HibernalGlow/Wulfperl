## Context

Skwir 0.11.0 的 `venire` 分支在 `59ae7bf6c` 上开发。插件可提供地点与菜单命令，窗口的布局分配、键盘焦点和面板挂载由 Shell 独占。

## Decisions

- `crates/ui/src/panel_layout.rs` 的 `Space::resolve` 根据宿主紧凑标记、视口、横排窗格数量、原停靠偏好和临时展开请求分配宽度。`shell/panels.rs` 的 `Shell::floating_panel` 复用现有节点，按阅读方向定位，位于菜单与弹窗下方。
- `shell.rs`、`sidebar.rs` 和 `tabs.rs` 处理挂载、开关、焦点及选择后收起。`preview.rs` 复用原有预览、属性和缩放控制。`address.rs` 的 `panel_position` 根据 `layout.rs` 的 `Layout::other_preview_edge` 发送 `ui.layout`，由既有 `preview_at` 保存位置。
- 内嵌宿主可以调用 `Shell::set_compact_panels` 提示内容区为紧凑模式。该标记不写入会话。
- `crates/ui/l10n` 维护按钮提示，`crates/skwir/src/catalogs.rs` 由提取器生成。发布时再对齐来源与版本锁。

## Risks / Trade-offs

两边同时展开时临时导航在上层。右侧面板仍由属性与预览各自的开关控制。需在隔离桌面核对拖拽、键盘、菜单层级与触控。

## 独立固定与视图密度

- `crates/ui/src/view_sizes.rs` 由 `commands::declare_all` 在独立和内嵌入口注册。通过菜单注册表 `view_options:grid_sizes` 贡献网格预设，`address::view_options` 用原有 `MenuPart::Choice` 渲染，当前值按活动窗格读取。扩展入口复用 `ui.zoom`，原有方向参数和快捷键继续有效。
- `MenuItem` 无法接管窗口布局、标题栏或内置视图量测。图钉使用 `address::sidebar_header`、`panel_toggles` 和 `preview::header` 的 `Button`，发送 `ui.layout`。状态由 `panel_layout::Pins`、`layout::Layout::keep_preview_edge`、`Shell::layout_command` 管理。未固定时临时展开，`list::pane_container` 在文件区按下时调用 `Shell::dismiss_preview_overlay`。固定时保留面板开关，宽度不足先悬浮预览，保留图钉。
- `view::Zooms`、`Shell::zoom_to` 维护缩放路由。`views/grid.rs` 的 `GridView::label_width` 统一换行与列宽，列数仍由 `Columns::fit` 在 prepaint 决定。看板 `views/board.rs` 的 `column_width`、`card_height` 供虚拟列表、滚动锚点与键盘翻页共用。泳道沿用 `views/swimlanes/card.rs` 的 `CardMetrics`，最小紧凑列宽 192。行类视图共用原行高。地图、用量保留原生缩放。
- `session.rs` 的 `Session` 和 `Looks` 保留尺寸，`embed::embedded_shape` 仅恢复面板与视图相关设置。未固定的临时展开不带到下个窗口。沿用原生侧栏、工具按钮、分段选项和主题，未增加逐帧计算或额外的缩略图请求通道。
