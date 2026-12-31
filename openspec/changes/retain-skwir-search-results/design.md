## Context

普通搜索历史只记条件，已保存搜索和预设才保留结果。

## Decisions

skwir-recent-results。vendor/skwir/crates/plugins/query/src/ 下 lib.rs 的 query.search 处理用户确认，field.rs 的 change 管理记录淘汰，recent_results.rs 管理有界路径快照，provider.rs 的 Shared::seed_cached 复用现有按行更新流程。crates/ui/src/views/list.rs 与 grid.rs 在 listing 顺序局部变化时迁移可见锚点。保存搜索和预设独立维护。

## Risks / Trade-offs

最近 20 条搜索沿用既有淘汰规则，每个隐藏项范围最多保留 1024 条路径，保存在可清理的应用缓存。快照只用于首批显示，最终结果以本轮搜索为准。加密位置、虚拟位置和按相关性排名的搜索不使用普通快照。
