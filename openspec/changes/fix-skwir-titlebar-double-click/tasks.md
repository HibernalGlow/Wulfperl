## 1. 事件处理

- [x] 1.1 限定命中区域，防止一次按下重复触发窗口动作，保留控件和标签栏原操作。
- [x] 1.2 同步 macOS 标题栏切换和拖窗权限，保护宿主窗口。

## 2. 验证

- [x] 2.1 运行无界面回归、锁定编译和规格校验。
- [ ] 2.2 在隔离的 macOS 桌面验证缩放、还原、切换标题栏、输入框选词及双击文件。

## 3. 验证记录

- 在 fork 中运行 `cargo nextest run --locked -p skwir-ui --lib -E 'test(/^(title_bar::tests::|elements::window_drag::tests::|tabs::tests::|address::tests::|toolbar::tests::)/)'`，28 项通过。另用临时模拟窗口回放 `area` 注册的监听器，放置两个独立标题栏区域。与 `e1e3b5ea7` 对比，双击内容区的标题栏动作调用次数从 2 降为 0，双击标题栏从 2 降为 1。
- `cargo check --locked -p skwir -p skwir-macos-view -p skwir-ui --tests`、`cargo check --locked -p skwir-ui --no-default-features` 和 `cargo build --locked -p skwir --bin skwir` 通过。
- Wulfperl 的 `openspec validate fix-skwir-titlebar-double-click --strict` 与 `openspec validate --specs --strict` 通过。未启动图形宿主，保留实机验收项。
