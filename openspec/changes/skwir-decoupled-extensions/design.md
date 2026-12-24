# Design: Skwir 解耦补丁与精确修改位置

## 上游基线

- 仓库：`https://github.com/skwir-org/skwir.git`
- 目标提交：`v0.11.0`（`82bc1a359ce3c3c2abcaf068fa203c01af733bab`）
- 应用方式：`patch -s -p1 -F0 -i <patch>`（Venire `tools/skwir/prepare.py` 自动计算 SHA-256 隔离构建目录，不污染上游工作树）

## 补丁与修改位置清单

### 1. `embed/patches/tagspaces_rating.patch`（同步源：`Venire/tools/skwir/tagspaces_rating.patch`）

为什么采用补丁而非外部独立插件：Skwir 的 TagSpaces 侧车存储（`TagSpacesStore`）与 `.ts/tsi.json` 提示提供者（`IndexHint`）内置于 `skwir-plugin-tagspaces` crate，未暴露覆盖单个字段读写钩子；若另写平行插件会与内置 `tagspaces` NotesStore 产生双写冲突，因此以最小化补丁直接增强该插件 crate。

| 目标文件 | 修改函数 / 符号 | 行为说明 |
| --- | --- | --- |
| `crates/plugins/tagspaces/src/lib.rs` | `notes_of(json: &Value)` | 读取顶层 `"rating"` 数值（范围 `(0.0, 5.0]` 且有限），按 `(v * 2.0).round()` 映射到 Skwir 内部 `1..=10`（`RATING_MAX`）半星 `u64`；非法值忽略。 |
| `crates/plugins/tagspaces/src/lib.rs` | `edit(json: &Value, notes: &Notes)` | 写回顶层 `"rating"`：偶数半星写整数（如 `8 -> 4`），奇数半星写 `.5` 浮点（如 `7 -> 3.5`）；`None` 或超界时移除 `"rating"` 字段。保留侧车其余未知字段不变。 |
| `crates/plugins/tagspaces/src/lib.rs` | `TagSpacesStore::holds()` | 将 `rating` 从 `false` 改为 `true`，`limits` 设为 `None`。 |
| `crates/plugins/tagspaces/src/lib.rs` | `TagSpacesStore::write()` | `has_notes` 新增 `notes.rating.is_some()`，仅设置评分时也可新建侧车。 |
| `crates/plugins/tagspaces/src/lib.rs` | `IndexHint::index()` | 解析 `.ts/tsi.json` 时同时读取顶层 `tags` 与 `meta.tags`，按 `same_tag` 大小写不敏感去重。 |
| `crates/plugins/tagspaces/src/tests.rs` | `rating_is_read_written_in_half_star_steps_and_cleared`、`a_locations_index_reads_meta_tags_and_deduplicates` | 覆盖文件 `.ts/<name>.json` 与目录 `.ts/tsm.json` 的半星/整星读写、清空、非法值过滤，以及 `tsi.json` 的 `meta.tags` 提取与去重。 |

### 2. `embed/patches/search_tab_preserve.patch`（同步源：`Venire/tools/skwir/search_tab_preserve.patch`）

为什么采用补丁而非外部插件：标签页休眠调度位于 `skwir-core`（`App::select_tab` / `settle_window` / `apply_tabs_sleep` / `move_tab_to_window`）与 `skwir-ui`（`Shell::sync_tabs` / `present`）内部，无外部插件钩子可拦截 `Pane::suspend()` 与 `PaneUi::let_go()`。

| 目标文件 | 修改函数 / 符号 | 行为说明 |
| --- | --- | --- |
| `crates/core/src/tabs.rs` | `App::sleepable_panes()`、`select_tab()`、`settle_window()`、`apply_tabs_sleep()`、`move_tab_to_window()` | 过滤掉当前展示搜索位置（`self.is_search(location)`）的面板，使其在隐藏时保持唤醒而不调用 `Pane::suspend()`，避免关闭新标签页返回原搜索页时重新执行搜索导致结果与状态重置。 |
| `crates/core/src/tabs.rs` | `tests::search_tab_stays_awake_when_opening_and_closing_another_tab` | 在 `core.sleep_hidden_tabs = true` 下验证：打开并切换至新标签页、执行 `settle_tabs()` 后搜索面板仍非休眠；关闭新标签页后原搜索位置与非休眠状态保持完整。 |
| `crates/ui/src/tabs.rs` | `Shell::sync_tabs()`、`Shell::present()` | `present()` 先执行 `self.app.settle_window(self.window_id)`；随后在 `sync_tabs()` 与 `present()` 中仅当面板已移除或核心面板实际处于 `Pane::is_dormant()` 时才调用 `ui.let_go()` 与 `release_usage()`，完整保留搜索标签页的列表与滚动位置。 |

### 3. `embed/patches/query_path_exclude.patch`（同步源：`Venire/tools/skwir/query_path_exclude.patch`）

为什么采用补丁而非外部独立插件：Skwir 查询语法的词法/语法树（`Term`）、求值器（`matches`）与自动补全/高亮均封装在内置 `skwir-plugin-query` crate 内部，未对外部插件开放自定义 `Term` 变体；采用最小化补丁仅修改 `skwir-plugin-query`，零改动 `skwir-core` 与 `skwir-ui`。

| 目标文件 | 修改函数 / 符号 | 行为说明 |
| --- | --- | --- |
| `crates/plugins/query/src/lang.rs` | `Term::Path`、`parse_keyed()`、`matches()`、`print_term()`、`tests::path_terms_match_exclude_and_round_trip` | 新增 `path:<text>` 词项解析与回写，对 `Candidate::path` 进行大小写不敏感子串匹配，自动兼容前置 `-path:`、`NOT path:` 与分组排除 `-(...)`。 |
| `crates/plugins/query/src/assist.rs` | `KEYS`、`complete_key()`、`tokenize()`、`tests::path_key_completes_and_tokenizes` | 为 `path:` 注册自动补全与语法高亮词元。 |
| `crates/plugins/query/src/lens.rs` | `reads_metadata()` | 确认 `Term::Path` 仅读取路径无需额外元数据读取，并补充对应分支。 |
| `crates/plugins/query/src/lib.rs` | `tests::path_terms_match_and_exclude_subtrees` | 端到端验证 `path:` 正向筛选、`-path:` 子目录排除及与 `-tag:` 组合筛选。 |

### 4. `embed/patches/query_presets.patch`（同步源：`Venire/tools/skwir/query_presets.patch`）

为什么采用补丁而非外部独立插件：已保存搜索持久化（`SavedQuery` / `SavedList`）、侧边栏分组与 `query.*` 命令均由 `skwir-plugin-query` 统一管理；复用同一存储模型并扩展 `preset: true` 可避免重复侧边栏/命令入口，且完全不触碰 `skwir-core` 与 `skwir-ui`。

| 目标文件 | 修改函数 / 符号 | 行为说明 |
| --- | --- | --- |
| `crates/plugins/query/src/saved.rs` | `SavedQuery`（`preset: bool`）、`Key`、`strip_scope()`、`SavedList`、CRUD 与撤销/重做、`tests::presets_edit_and_coexist_with_saved_searches` | 支持无目录绑定的预设存储，保存时自动剥离 `in:` 作用域；与既有目录绑定 Saved Search 共存并完整支持编辑、重命名、移动、删除与撤销/重做。 |
| `crates/plugins/query/src/lib.rs` | `query.save_preset`、`query.apply_preset`、侧边栏 `Presets` 分组与右键菜单、`tests::presets_save_without_folder_and_apply_to_any_folder` | 将预设应用到当前面板所在目录（支持 `mode: "filter"` 或搜索模式）；左键当前面板应用、中键 `tab: true` 通过 `new_tab(Some(pane), None, true)` + `navigate_as_is` 在新标签页独立应用且不继承原面板 lens；右键「Apply to Current Folder」同时支持将普通已保存搜索复用到当前目录。 |

## 上游合并与升级指引

升级 Skwir 锁定提交时：
1. 更新 `Venire/tools/skwir/prepare.py` 中的 `REV` 并运行 `python3 tools/skwir/prepare.py` 校验 `-F0` 补丁应用结果。
2. 若上游已原生合入对应能力，直接删除对应补丁并归档本 OpenSpec 变更；若仅上下文漂移，刷新补丁并同步更新 `Wulfperl/embed/patches/` 与 `Wulfperl/UPSTREAM_PROVENANCE.json`。
