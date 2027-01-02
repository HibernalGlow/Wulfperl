## Context

`gpui-fast` 的鼠标监听器按窗口分发。原 `crates/ui/src/gpui_compat.rs` 中的 `HitboxCompatExt::is_frontmost` 恒为真，单靠悬停检查也无法区分重叠热区。

## Goals / Non-Goals

恢复 ADR-138 的命中与事件归属，沿用系统偏好。保留 `fix-skwir-top-input-drag` 的输入框保护，不改变标题栏样式。

## Decisions

- `crates/ui/src/elements/window_drag.rs` 的 `area` 和 `action` 只处理命中且未被认领的按下事件。焦点控件已通过 `prevent_default` 标记按下。命中的拖窗区域也使用这个标记，执行标题栏双击时停止冒泡，标签栏则可继续配对按下与释放。下一次事件重新判定。
- `crates/ui/src/` 下的 `tabs.rs::tab`、`title_bar.rs::button_element`、`preview.rs::trail` 和 `tags.rs::Shell::tag_act` 保护可点击但不取焦点的控件，保留滚轮事件。`address.rs::pane_row` 保留输入框及内边距已有的按下拦截。
- `vendor/gpui-fast/macos/src/window.rs` 中 `MacWindow::request_decorations`、`window_decorations`、`titlebar_double_click` 与 `MacWindowState::move_traffic_light` 保持装饰、拖窗归属和窗口按钮位置一致。`crates/ui/src/shell.rs::Shell::sync` 让内嵌视图沿用宿主设置。

## Risks / Trade-offs

无界面测试可核对操作次数和层叠顺序。AppKit 的实际拖动、系统偏好与切换动画仍需隔离桌面验证。
