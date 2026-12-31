## 实现边界

在 `HibernalGlow/skwir` 的 `venire` 分支本地工作树直接修改（当前本地 HEAD `c8b3dbee3cbdb93599c56298de6caaa58fd9fbb6`，上游基线 `0f583302df16a67231094550856cc2bf7b02665f`）。`tools/skwir/fork.lock` 与 `UPSTREAM_PROVENANCE.json` 的锁定提交暂不更新，待发布子仓后同步。

- `crates/plugins/query/src/lib.rs`（`query.location` handler 与单元测试）：复用 `needs_value` 闭包构造 `query_needs_value` 错误，新增 `("ai", Some(value))` 分支，经 `clean_tag` 清理后以 `lang::Term::AiTag(value).to_string()` 输出安全引用后的 `ai:` 条件。
- `crates/plugins/tags/src/everywhere.rs`（`no_location`、`needs_search`）：提取 `pub(crate)` 消息辅助函数供 `browse.rs` 复用，避免重复 Fluent 消息 ID。
- `crates/plugins/tags/src/browse.rs`（`SearchArgs`、`search`、`pane_holds_tabs`、`search_item`、`tag_menu`、`place_menu`）：
  - `tags.search` 优先使用显式 `root`，否则取 `shown.path()` 或 `app.trail(&shown).and_then(|trail| trail.base)`，最后回落主文件夹。
  - 调用 `query.location` 生成干净 `query:` 位置后，`tab: true` 使用 `App::new_tab_as_kept(Some(pane), location, None, true)` 在新激活标签页打开且不继承当前透镜/过滤；`tab: false` 使用 `App::navigate_as_kept(pane, &location, None)` 原地打开。
  - `search_item` 仅在已注册 `query.location` 且标签非空时生成菜单项（order `9`，图标 `"search"`）。多标签窗口标题为 `Search in New Tab` / `在新标签页中搜索`（`tab: true`），单标签窗口为 `New Search` / `打开新的搜索`（`tab: false`）。
  - 接入 `tag_menu`（单标签，覆盖属性手动/AI 标签、列表/网格/看板/预览头部标签及侧栏标签胶囊；忽略 `All Tags` 与非标签位置）和 `place_menu`（单选标签，透传 `root`）。
- `crates/plugins/tags/src/lib.rs`：在 `tags.open` 旁注册 `tags.search`（`Topic::Notes`，`.shows()`，`.in_dialogs_by(...)` 在 `tab` 为 `true` 或省略时返回 `InDialogs::Not`，`tab: false` 返回 `InDialogs::Offered`），并新增菜单与对话框规则单元测试。
- `crates/plugins/tags/l10n/en.ftl` 与 `crates/plugins/tags/l10n/zh-Hans.ftl`：按字母序新增 `tags_new_search`、`tags_search`、`tags_search_description`、`tags_search_new_tab`。
- `crates/skwir/tests/search_tags.rs`：新增端到端集成测试，覆盖普通目录、搜索态再次右键标签、AI 标签、侧栏标签胶囊和带作用域 `tags:` 位置。

## 验证命令

```sh
CARGO_TARGET_DIR=/Volumes/BOX/rossi-target/venire-skwir-011 cargo check --locked --manifest-path vendor/skwir/Cargo.toml -p skwir -p skwir-ui -p skwir-plugin-tags -p skwir-plugin-query -p skwir-macos-view
CARGO_TARGET_DIR=/Volumes/BOX/rossi-target/venire-skwir-011 cargo test --locked --manifest-path vendor/skwir/Cargo.toml -p skwir-plugin-query --lib -- location
CARGO_TARGET_DIR=/Volumes/BOX/rossi-target/venire-skwir-011 cargo test --locked --manifest-path vendor/skwir/Cargo.toml -p skwir-plugin-tags --lib
CARGO_TARGET_DIR=/Volumes/BOX/rossi-target/venire-skwir-011 cargo test --locked --manifest-path vendor/skwir/Cargo.toml -p skwir --test search_tags --test dialogs_offer --test viewer_offers --test tags_location
cargo check --locked --manifest-path embed/Cargo.toml -p skwir-macos-view -p skwir-nsh-host
openspec validate add-skwir-tag-menu-new-search --strict
```
