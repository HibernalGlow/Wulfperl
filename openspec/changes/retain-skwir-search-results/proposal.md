## Why

普通搜索历史只记条件，已保存搜索和预设才保留结果。

## What Changes

BUGFIX / BEHAVIOR / INTEGRATION。最近搜索复用匹配结果。

## Capabilities

### New Capabilities

- skwir-recent-results，普通目录搜索的结果复用

## Impact

vendor/skwir/crates/plugins/query/src/ 下 lib.rs 的 query.search 处理用户确认，field.rs 的 change 管理记录淘汰，recent_results.rs 管理有界路径快照，provider.rs 的 Shared::seed_cached 复用现有按行更新流程。保存搜索和预设独立维护。

本次不改变界面样式或发布版本。
