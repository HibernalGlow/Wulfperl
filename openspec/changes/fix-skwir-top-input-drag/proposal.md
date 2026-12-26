## Why

在 macOS 上将 **Settings → Appearance → Title bar** 设为 **In the top row** (`ui.title_bar = "top_row"`) 且仅打开一个标签页时，顶部地址/搜索输入框与系统透明标题栏重叠。用户在该输入框内拖拽选择文本时，会直接拖动整个窗口而非选中文本。上游 Issue：https://github.com/skwir-org/skwir/issues/63 。

## What Changes

- 变更分类为 `BUGFIX`、`BEHAVIOR`。
- 在客户端自绘标题栏模式下，将 macOS 标题栏拖拽所有权交给应用自身（设置 `WindowOptions::app_owns_titlebar_drag`，并在运行时切换 `request_decorations` 时同步更新），避免 AppKit 截获顶部输入框内的拖拽事件。
- 在地址栏外层容器 `address-field` 上挂接无副作用的左键 `on_mouse_down` 监听器以生成常规 hitbox，防止点击/拖拽落在输入框内部 padding 区域时穿透到后方的 `top_row_drag`。
- 不改变空区域的窗口拖拽、按钮点击、光标样式，也不使用 `.occlude()` 阻断全局鼠标事件。

## Capabilities

### New Capabilities

- `skwir-top-input-drag` 规定 macOS 自绘顶栏模式下顶部地址/搜索输入框的拖拽选择文本与窗口拖拽边界。

### Modified Capabilities

无。

## Impact

在 HibernalGlow/skwir 的 `venire` 分支修复自绘标题栏和地址栏命中区域。独立版和内嵌视图使用同一 fork。无需数据迁移。
