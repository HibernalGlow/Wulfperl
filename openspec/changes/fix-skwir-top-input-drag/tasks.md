变更分类：`BUGFIX`、`BEHAVIOR`。上游 Issue：https://github.com/skwir-org/skwir/issues/63 。

## 1. 实施与同步

- [x] 1.1 在 `skwir-org/skwir` 提交上游 Issue #63。
- [x] 1.2 在 fork 修复窗口创建、运行时装饰切换及输入框内边距命中。
- [x] 1.3 同步两仓 OpenSpec 与 Wulfperl 来源清单。

## 2. 验证

- [x] 2.1 运行 Venire 的 `python3 tools/skwir/prepare.py --check`。
- [x] 2.2 在 fork 运行锁定编译检查和标题栏单元测试。
- [x] 2.3 严格校验本变更并单独记录长期规格校验结果。

## 3. Needs Verification

- [ ] 3.1 重新打包并重启 Wulfperl，实机验证顶部输入框文本拖拽选择、内边距点击以及空白处拖动窗口与运行时切换标题栏模式。

`d0072d9f2` 已随 `dec2d6be5` 发布。锁定编译检查和 7 项 `title_bar` 测试通过。这些用例覆盖标题栏配置及布局，未模拟 AppKit 鼠标拖拽。
