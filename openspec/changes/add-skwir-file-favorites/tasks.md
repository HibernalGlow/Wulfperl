## 1. 实施

- [x] 1.1 创建 `vendor/skwir/crates/plugins/favorites` crate（`Cargo.toml`、`src/lib.rs`、`src/store.rs`、`src/reconcile.rs`），遵守 Apache-2.0 许可证与 macOS/Linux/Windows 跨平台要求
- [x] 1.2 实现集中式持久化清单（`SettingSpec::data("favorites.items")` 写入 `data.toml`），包含路径去重、`added_at` 时间戳与平台可选 `file_id`
- [x] 1.3 新增可配置镜像标签设置项 `favorites.mirror_tag_enabled`（默认 `true`）与 `favorites.mirror_tag`（默认 `"favorite"`），并复用 `app.notes.edit(...).change_tags(...)` 完成读写与只读/压缩包路径静默降级
- [x] 1.4 实现 `favorites:` 虚拟位置（`LocationProvider`、`OpenLocation`、`Verbs::drop` / `Verbs::remove`）、侧边栏 `groups::PLACES` 入口以及 `favorites.{toggle,add,remove,open,list,reconcile}` 命令与菜单绑定
- [x] 1.5 实现 `app.executor.observe`（`Follow` 文件移动/重命名/删除追踪）与 `Change::Metadata`（`keys::TAGS` 双向防重入同步）及外置卷离线条目保留逻辑
- [x] 1.6 在 `vendor/skwir/Cargo.toml`、`crates/skwir/Cargo.toml` 与 `crates/skwir/src/lib.rs` (`built_in()`) 中接入 `skwir-plugin-favorites`
- [x] 1.7 补齐 `en.ftl` 与 `zh-Hans.ftl` 本地化词条并运行 `just words` 更新 `crates/skwir/src/catalogs.rs`
- [x] 1.8 为 `skwir-plugin-favorites` 补充单元测试与集成测试（持久化重启恢复、镜像标签读写与禁用、只读/压缩包降级、重命名跟随、双向防重入同步、未挂载卷保留、`Delete` 不删物理文件）

## 2. 验证

- [x] 2.1 运行 `CARGO_TARGET_DIR=/Volumes/BOX/rossi-target/venire-skwir-011 cargo check -p skwir -p skwir-plugin-favorites --all-targets` 验证主程序与插件编译通过（全工作区 `cargo check --workspace` 因本机未安装 `gstreamer-1.0` 停在无关的 `gstreamer-sys`）
- [x] 2.2 运行 `CARGO_TARGET_DIR=/Volumes/BOX/rossi-target/venire-skwir-011 cargo test -p skwir-plugin-favorites`（7/7 通过）、`cargo clippy --locked -p skwir-plugin-favorites --all-targets --no-deps -- -D warnings`（0 警告）及 `cargo test -p skwir --test plugins_toggle`（`favorites` 相关断言全部通过，仅存既有 `search_pool`/`light_reader` 两项无关失败）
- [x] 2.3 在 Wulfperl 与 Venire 中运行 `openspec validate add-skwir-file-favorites --strict` 验证规范无误
