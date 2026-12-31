## 1. 实施
- [x] 1.1 分离宽度分配、悬浮挂载与停靠偏好。
- [x] 1.2 接入位置按钮、无标题入口和本地化。
- [x] 1.3 补充布局边界和位置切换回归用例。

## 2. 验证
- [x] 2.1 检查桌面和内嵌编译、纯布局用例、语言目录和变更规格。
- [ ] 2.2 在隔离环境核对窄窗点击、触控、快捷键、双侧叠放、拖拽及重启恢复。

`skwir-ui` 的 `cargo check --locked --tests` 和 `cargo check --locked --no-default-features --lib` 均通过。独立无界面 nextest 验证包含 `panel_layout.rs` 及从原文件抽取的布局、宽度与序列化用例，共 13 项通过。完整工作区可用 `cargo nextest run --locked -p skwir-ui --lib -E 'test(/^(panel_layout|layout)::tests::|the_sidebar_may_take|the_panel_may_take/)'` 复核。语言目录 `python3 tools/words/extract.py --check` 和本变更严格校验通过。尚未验证图形交互。

## 3. 固定与密度
- [x] 3.1 左右独立固定、底部悬浮、位置和内嵌会话。
- [x] 3.2 网格、行、看板与泳道的尺寸选择和布局验证。
- [ ] 3.3 后台编译、纯逻辑回归、本地化和规格校验。
- [ ] 3.4 隔离环境下检查 422 宽度、图钉、右下互换、焦点与恢复。
