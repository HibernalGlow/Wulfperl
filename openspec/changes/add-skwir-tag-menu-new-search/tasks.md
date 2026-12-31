## 1. 实施
- [ ] 1.1 在 `skwir-plugin-query` 的 `query.location` 支持 `facet: "ai"` 并补单元测试。
- [ ] 1.2 在 `skwir-plugin-tags` 新增 `tags.search` 命令，提取共享错误文案并接入 `tag_menu` / `place_menu`。
- [ ] 1.3 更新 `crates/plugins/tags/l10n/en.ftl` 与 `zh-Hans.ftl`。
- [ ] 1.4 在 `crates/skwir/tests/search_tags.rs` 新增端到端集成测试。

## 2. 验证
- [ ] 2.1 运行锁定编译检查（`skwir`、`skwir-ui`、`skwir-plugin-tags`、`skwir-plugin-query`、`skwir-macos-view` 与 `embed` 宿主）。
- [ ] 2.2 运行 `skwir-plugin-query`、`skwir-plugin-tags`、`search_tags`、`dialogs_offer`、`viewer_offers` 与 `tags_location` 测试。
- [ ] 2.3 运行 `tools/skwir/test_prepare.py`、`prepare.py --tree` 并校验两仓 OpenSpec 变更。
- [ ] 2.4 在独立版与内嵌窗口中人工核对右键菜单文案、点击新开搜索标签页与单标签对话框降级。
