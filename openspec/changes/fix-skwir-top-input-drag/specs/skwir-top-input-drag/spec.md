## Purpose

确保 macOS 自绘顶栏（`ui.title_bar = "top_row"` 及其他客户端标题栏模式）下，顶部地址/搜索输入框的点击与拖拽操作用于文本编辑与选择，而不被系统标题栏拖拽或后方窗口拖拽热区截获。

范围外包括改变标题栏视觉样式、修改空区域拖拽规则以及替换上游 `elements::window_drag` 机制。

## ADDED Requirements

### Requirement: 顶部输入框拖拽优先用于文本选择

系统 SHALL 在客户端标题栏模式下由应用持有 macOS 标题栏拖拽判定，并确保顶部地址/搜索输入框及其内边距覆盖后方的窗口拖拽热区，仅将真正的空白区域留给窗口移动。

#### Scenario: 顶栏模式下在输入框内拖拽选择文本
- **WHEN** 用户在 macOS 上启用 `In the top row`（`ui.title_bar = "top_row"`）且地址栏位于窗口顶部，在顶部地址/搜索输入框内按下并横向拖拽文本
- **THEN** 应用持有标题栏拖拽所有权，AppKit 不截获该拖拽移动窗口，输入框正常选中文本

#### Scenario: 运行时切换标题栏模式
- **WHEN** 用户在已打开的窗口中切换 `ui.title_bar`，触发 `request_decorations`
- **THEN** `app_owns_titlebar_drag` 与 `transparent_titlebar` 同步更新，切换为系统标题栏时交回系统拖拽，切换为客户端标题栏时由应用接管

#### Scenario: 按下或拖拽输入框内边距区域
- **WHEN** 用户在 `address-field` 边框内、`TextInput` 外的上下左右内边距位置按下或拖拽左键
- **THEN** `address-field` 自身的 hitbox 位于后方 `top_row_drag` 之前，不触发 `start_window_move`，且顶部栏空白区域仍可拖动窗口
