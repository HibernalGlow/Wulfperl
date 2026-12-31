## Context

适用 Skwir v0.11.0 `82bc1a359ce3c3c2abcaf068fa203c01af733bab`。通用元数据接口无法区分网格请求和排序、筛选请求，现有缩略图缓存仅在选定源文件后生效。

## Goals / Non-Goals

缩短首屏等待、减少重复枚举和过期工作。保留原生缩略图、标签位置拼图及现有选图预算。范围外包括改动上游工作树、索引服务、解码器与外观。

## Decisions

提供者仍由插件所有，卸载时从注册表移除。

封面与加载优化共同维护在 fork 的 `venire` 分支。

- `crates/core/src/metadata.rs` 的 `MetadataProvider::visible_only`、`MetadataProviders::visible`、`fill` 和 `fill_listed` 隔离按需提供者。即使元数据已填满，网格仍可独立请求封面。
- `crates/core/src/workspace.rs` 的 `Pane::folder_read_lifetime` 将位置与文件夹重新读取的取消令牌关联。手动刷新时即便目录修改时间未变，也会重新读取封面文件的身份与时间。
- `crates/plugins/thumbnails/src/lib.rs` 的 `ThumbnailsPlugin::register` 注册 `folder_covers::Provider::new`。同目录 `folder_covers.rs` 的 `Provider::{visible_only,fill}`、`update_best`、`scan_dir`、`ScanCache::{scan,pick_cover}` 在工作线程检查取消和缓存。缓存只保存候选路径及目录身份与时间戳，文件状态重新读取。
- `crates/ui/src/views/grid.rs` 的 `GridView::render`、`GridView::reset`、`cell` 和 `grid/covers.rs` 的 `VisibleCovers::{sync,request,pictures}`、`Slot::{new,keep,drop}` 按可见范围派发任务。使用原生调度器的本地限流队列和各远程挂载的独立队列。每次请求独占结果槽，旧请求即使晚到也无法更新新槽。沿用 `PLACE_PICTURES`、`mosaic_of` 和 `Shell::thumb_of`。
- `VisibleCovers::sync` 取消离屏未完成扫描，同时保留已完成 `Pictures` 槽位供滚动返回复用。最多保留 256 个离屏已完成槽位，按最近可见时间淘汰；切换 listing 或 provider 时整体失效。刷新及目录身份、修改时间变化仍会重新扫描。
- `crates/ui/src/views/grid.rs` 的 `GridView::measure` 使用与 `DrawnName` 相同的控制字符显示规则，测量时借用名称。切入小目录后仍可复用最多 32,768 个名称的行数，超过阈值时按当前列表大小修剪。字号、字体和缩放变更仍使测量失效。
- 封面功能在缩略图插件的 `ThumbnailsPlugin::register` 中注册设置与提供者，向网格的 `cell` 和 `folder_cover` 接入封面。加载优化沿用其图标回退、自然排序、显式封面优先和受限递归规则。

## Risks / Trade-offs

目录修改时间精度受卷限制，取消无法中断内核中正在执行的文件操作。真实网络盘和交互帧耗时需要另行测量。回退时在 fork 还原加载优化，保留基础封面功能。
