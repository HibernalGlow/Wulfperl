## Why

迁移至 gpui-fast 后，双击文件区也可能缩放窗口。同一次双击由多个标题栏区域响应时，窗口会放大后立即还原。

## What Changes

按 Skwir ADR-138 修复双击分发（BUGFIX）。空白标题栏执行一次系统设定的动作，控件和内容保留原操作。运行时更换标题栏后由当前标题栏负责双击。

## Capabilities

### New Capabilities

- `skwir-titlebar` 记录独立窗口标题栏的双击边界。

### Modified Capabilities

## Impact

只涉及 Skwir fork 的窗口事件和 macOS 装饰适配。无布局、偏好存储或依赖变更。
