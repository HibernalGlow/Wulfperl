## Why

普通标签搜索和保存的搜索可能先找到压缩包，再建立内页索引。用户需要在第一次查看时就看到首个命中页，并能独立控制预览和阅读器的页序。

## What Changes

为可见的压缩包按需解析内页，缓存匹配结果和图片。将命中页放在原封面上方，视图菜单集中显示封面、置顶和仅传命中页开关。全屏预览显示原页码。

## Capabilities

### New Capabilities

- skwir-matched-covers

## Impact

维护于 vendor/skwir 的 venire 分支。crates/plugins/query/src/provider.rs 的 Shared::seed_cached、publish、answer 负责缓存重开与可见行补全。crates/plugins/search-pool/src/ 的 query_hits.rs、store/query.rs、store.rs、refresh.rs 与 archive_index.rs 管理筛选、失效与提图，lib.rs 声明开关。crates/plugins/light-reader/src/ 的 query_hits.rs、lib.rs 负责面板条件与 page_order。crates/ui/src/ 的 address.rs、list.rs、views/grid.rs、views/swimlanes/card.rs、thumbs/tilted.rs、shell.rs、fullscreen.rs 负责菜单、按需补全、叠图与预览。crates/venire-view/src/ 的 rossi_plugin.rs、lib.rs 同步模式和宿主打开事件。Venire 的 skwir_component.rs 和 venire-reader 消费同一筛选语义。发布时再同步版本指针。
