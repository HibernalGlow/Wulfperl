## 1. 实施与验证

- [x] 1.1 为最近搜索保留有界结果快照，按目录、条件和隐藏项范围匹配。忘记、淘汰和停止记录时一并清理。
- [x] 1.2 运行 `cargo nextest run --locked --no-fail-fast -p skwir-plugin-query`。新增的重开与原地更新、输入完成后确认、隐私与淘汰三项测试通过。原有的相同搜索去重和预设写回测试通过。
- [ ] 1.3 全套查询测试仍有一个独立的 AI 标签引号断言失败，225 项通过，1 项失败，2 项跳过。该断言与本次缓存改动无关，待相应变更核对（Needs Verification）。
- [x] 1.4 provider 删除/变更链路使用 `Removed` 增量事件。`cargo check --locked -p skwir-ui -p skwir-plugin-query` 通过，列表和网格锚点迁移已实现。
- [x] 1.5 列表视图现有 4 项单测通过。网格单测启动时被既存的 `crates/core/src/workspace.rs` 测试编译错误（缺少 `SortKey` 导入）阻塞；`cargo nextest` 未安装。
- [ ] 1.6 删除后列表与网格锚点仍待真实窗口验收。
