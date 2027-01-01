## 目标与同步边界

基于 Wulfperl 的 Skwir fork，开发分支为 `venire`，修改时 HEAD 为 `1fb559551`。不更改持久化格式、索引版本、依赖和发布指针。上游合并时按以下入口复核，保留默认宿主原有的显示行为。

- `crates/plugins/tags/src/attrs/shared.rs` 封装有界字典。`attrs.rs` 的 `fill_entry` 先计算列表长度，复用名称、颜色和来源标识。`lib.rs` 在注册 `AttributesProvider` 时创建字典。32 个分片采用集合查询和先进先出淘汰，合计预算 8 MiB，按文本长度加固定开销估算。比较全文防止哈希碰撞，淘汰时条目持有的引用仍有效。独立加密卷只在当前批次共享字典。
- `crates/plugins/query/src/provider/retention.rs` 在 `Shared::publish` 和 `Shared::recheck` 发布新增结果前，评估完谓词和分数之后精简结果。保留 stat、匹配位置、评分和伴随文件。标签列表、颜色、置信度、备注、来源及存储标识延迟到原有的 `hydrate` 路径。依赖提供者的排序、分组、已请求详情和已补齐的行继续保留完整内容。不会强制清除用户已展开的当前行。
- `crates/plugins/query/src/provider.rs` 在启动、刷新、重查及关闭处接入可见性。隐藏时取消当前遍历。相对日期到期或主动刷新延至恢复。已完成且无刷新请求的查询无须重跑，仍接受必要的文件操作变更。未完成的普通查询重新扫描并就地核对结果，排名查询沿用重排语义。旧任务的令牌不能向新一轮发布。
- `crates/plugins/search-pool/src/provider/visibility.rs` 合并每个窗口的列表刷新请求，`provider.rs` 的 `Open::relist` 通过独立令牌取消。其他窗口共享的索引任务仍独立运行。`store/summary.rs` 在原 SQLite 索引上按压缩包汇总首个命中页码和总数，仅在请求行详情时读取首个成员。`archive_index.rs` 的 `mark_match` 与 `attach_matched_cover` 分离。封面提取在列表锁外执行，打开命中页时继续取完整有序清单。测试在 `store.rs`、`refresh.rs`。
- 核心只提供 `crates/core/src/location.rs` 的默认空实现 `OpenLocation::set_host_visible` 和 `workspace.rs` 的 `Pane::take_background_searches`，已有插件无须实现新方法。后退历史和当前列表保留，之前搜索的推测缓存移交后台释放。已交付的旧帧沿用 `keep_drawn` 的保护。
- `crates/ui/src/embed/visibility.rs` 按内嵌窗口处理挂起、恢复、释放。`embed.rs` 在共享 pump 中保留消息投递，暂停隐藏窗口的视图同步。`shell.rs` 处理窗口可见性和 `ThumbCache` 初始化。`thumbs.rs` 为嵌入窗口单独跟踪图集引用，滚出一整帧后释放纹理，CPU 像素仍由 LRU 管理。隐藏时取消该窗口的缩略图请求并释放缓存。`preview.rs` 的 `release_hidden_previews` 回收推测预览、局部高清图和当前预览的图集资源。保留当前文档和播放位置。
- `crates/venire-view/src/lib.rs` 的 `EmbeddedSkwirRoot` 通过现有命令通道处理 `setSuspended`。Venire GPUI 宿主直接调用同一个 `EmbeddedHandle::set_suspended`。不修改 GPUI 及 NSH 依赖源码。
- 编译兼容涉及 `crates/ui/src/views/{arriving,grid}.rs` 的匹配页提示框和 `shell.rs::open_matched_entry` 的类型路径，沿用现有 toolbar 与 skwir_core 接口。

## 无界面复现

使用 `CARGO_TARGET_DIR=/Volumes/BOX/rossi-target/skwir-pr`。在 fork 根目录后台执行以下命令，禁止启动应用或图形测试宿主。

```sh
cargo test --offline --locked -p skwir-plugin-query -p skwir-plugin-tags --lib -- retention attrs::shared
cargo build --offline --locked -p skwir-archive-worker
SKWIR_ARCHIVE_WORKER="$CARGO_TARGET_DIR/debug/skwir-archive-worker" cargo test --offline --locked -p skwir-plugin-search-pool --lib -- --test-threads=1
cargo test --offline --locked -p skwir-ui --lib -- thumbs::tests::hiding_releases
cargo check --offline --locked -p skwir -p skwir-macos-view -p skwir-archive-worker -p skwir-index-cli
cargo test --offline --locked -p skwir-plugin-tags --lib --no-run
SKWIR_TAG_BASELINE=1 /usr/bin/time -l "$TAG_TEST_BIN" --ignored dense_rows --nocapture --test-threads=1
/usr/bin/time -l "$TAG_TEST_BIN" --ignored dense_rows --nocapture --test-threads=1
```

`TAG_TEST_BIN` 为上一行编译返回的单元测试可执行文件。两种模式分别生成 10,000 行，每行 115 个手动标签，词汇量 20,000。对照组复现手动标签的临时名称向量与两个独立名称列表分配，优化组使用实际 `fill_entry`。未优化测试构建，交替运行三轮独立进程。peak memory footprint 中位数从 173.38 MiB 降至 70.73 MiB，减少 59.2%。墙钟时间中位数 0.76 秒和 0.64 秒。结果只覆盖该夹具，不能外推整个应用或真实搜索耗时。

- 普通查询 512 个命中先不携带标签列表，请求中间 24 行后仅此 24 行携带。排序依赖元数据或已显式展开的行保留详情。
- 4,096 个逆序命中在列表中只取一个汇总，核对第一项和总数，打开时完整页序一致。实际 tar 测试基于三张合成图片，验证第 3 页命中、按需提取与图片字节。运行时显式指定已编译的归档辅助程序。
- 当前 fork 的 skwir、skwir-macos-view、归档和索引辅助程序以及 Venire 的 GPUI full 宿主、AppKit 扩展通过离线锁定编译检查。额外检查发现独立旧的 `Wulfperl/embed` 工程使用过期 GPUI 接口，`skwir-plugin-open-with` 两个 `from_search` 测试在旧窗格位置断言处得到 None。保留问题记录，未修改这些工程或断言。
- 仍需隔离桌面测量实际工作区、分屏与 Reader 往返的显存、进程峰值、滚动位置和首帧耗时。
