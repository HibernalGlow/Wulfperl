## Context

适用 Skwir v0.11.0 `82bc1a359ce3c3c2abcaf068fa203c01af733bab`（上游 Issue：https://github.com/skwir-org/skwir/issues/63 ）。

确认存在两处根因：

1. `crates/ui/src/finishing.rs`（`open_window`）在客户端标题栏模式下设置了 `appears_transparent` 与 `window_decorations: Some(asks)`，但未设置 `WindowOptions::app_owns_titlebar_drag`，导致其保持默认 `false`。`vendor/zed/crates/gpui_macos/src/window.rs` 中的 `opaque_rect_for_window_move_when_in_titlebar` 因此返回 `NSZeroRect`，AppKit 会把顶部透明标题栏区域（与 `address-field` 重叠）当作系统窗口拖拽区。同时 `MacWindow::request_decorations` 切换标题栏模式时仅更新了 `transparent_titlebar`，未同步更新 `app_owns_titlebar_drag`。
2. `crates/ui/src/address.rs`（`pane_row`）中的 `address-field`（`FIELD_HEIGHT = 30`，内部 `TextInput` 为 `ADDRESS_LINE = 24` 且带 `.px_2()` 左右内边距）本身不满足 `Div::should_insert_hitbox`，不会注册 hitbox。指针落在内部 padding 时，后方的 `top_row_drag`（`elements::window_drag::area`）成为 `Hitbox::is_frontmost`，在 macOS 下左键按下即触发 `window.start_window_move()`。

## Goals / Non-Goals

- 目标：在 macOS `top_row`（及其他客户端标题栏）模式下，在顶部地址/搜索输入框内及其内边距按下并拖拽均不会移动窗口；运行时切换 `ui.title_bar` 同步维护标题栏拖拽所有权；顶部栏空白区域仍可拖动窗口。
- 非目标：修改上游工作树、重做标题栏布局、在 `address-field` 使用 `.occlude()` 或覆盖子按钮光标。

## Decisions

改动位于 HibernalGlow/skwir 的 `venire` 分支。

- `crates/ui/src/finishing.rs`（`open_window`）：在 `gpui::WindowOptions` 中添加 `app_owns_titlebar_drag: asks == gpui::WindowDecorations::Client,`。
- `vendor/zed/crates/gpui_macos/src/window.rs`（`MacWindow::request_decorations`）：在 `this.transparent_titlebar = transparent;` 之后同步设置 `this.app_owns_titlebar_drag = transparent;`。
- `crates/ui/src/address.rs`（`pane_row`）：在 `address-field` 容器 `.key_context(context)` 后添加 `.on_mouse_down(gpui::MouseButton::Left, |_, _, _| {})`，注册 `HitboxBehavior::Normal` hitbox 拦截内边距穿透，不改动光标且不阻断事件冒泡。

## Risks / Trade-offs

- 通过 `app_owns_titlebar_drag` 将客户端标题栏的拖拽完全交由 Skwir 自身的 `elements::window_drag::area` 处理，同时避免 macOS 27 上的标题栏点击延迟。
- 回退时在 fork 同步还原以上三处代码并更新两仓的锁定版本。
- 实机交互验证需重新打包并重启应用。
