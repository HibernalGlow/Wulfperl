# Design: Skwir Native File Favorites (`skwir-plugin-favorites`)

## 实现边界

### 1. 插件定位与许可证边界
- 新增内置插件 crate：`crates/plugins/favorites`（包名 `skwir-plugin-favorites`，插件 ID `favorites`）。
- 严格保持 Apache-2.0 许可证与上游 `skwir-org/skwir` 风格一致，零耦合 `ptilo-dictionary` 或任何 GPL-3.0 组件。
- 在 `crates/skwir/src/lib.rs` 的 `built_in()` 中注册，位于 `tags`、`tagspaces`、`shelf` 等基础插件之后，确保其启动时 `Notes` 与 `Executor` 基础设施均已就绪。

### 2. 双备份数据模型与持久化

#### 2.1 集中式主清单（`data.toml`）
- 通过 `SettingSpec::data("favorites.items", ...)` 声明持久化数据，由 Skwir 标准 `app.settings.set(...)` + `app.settings.save()` 写入 `Settings::default_data_path()`（`data.toml`），天然兼容独立 Skwir 与 Venire 嵌入式宿主（`crates/venire-view/src/freya_config.rs`）。
- 每条收藏记录结构：
  - `path: String`（规范化后的绝对路径，作为主键去重）
  - `added_at: i64`（收藏时的 Unix 秒级时间戳，支持按收藏时间排序）
  - `file_id: Option<FileIdentity>`（Unix 平台可选记录 `dev` + `ino` 辅助同卷移动恢复；Windows 平台优雅降级为 `None` 并仅以路径匹配，避免引入平台不可编译 API）

#### 2.2 分布式普通标签镜像（`NotesStore`）
- 新增两个用户设置项（归属 `settings::page::NOTES`）：
  - `favorites.mirror_tag_enabled`（`SettingSpec::toggle`，默认 `true`）
  - `favorites.mirror_tag`（`SettingSpec::text`，默认 `"favorite"`）
- 标签名在读取与写入前统一调用 Skwir 既有的 `clean_tag` 规范化；若用户将 `favorites.mirror_tag` 置空或关闭开关，则仅维护集中式清单，不执行分布式标签写入。
- 启用镜像时：
  - **收藏文件**：先更新集中式清单，再通过 `app.notes.edit(entry_ref).change_tags(TagChange { add: [mirror_tag], .. })` 原子写入全部已启用的 `NotesStore`（TagSpaces `.ts/<file>.json` / `dir/.ts/tsm.json`、Finder xattr、XDG、AppleDouble），复用现有 `Plan` 与 Undo/Redo 链路。
  - **取消收藏**：从集中式清单移除条目，并通过 `app.notes.edit(entry_ref).change_tags(TagChange { remove: [mirror_tag], .. })` 移除镜像标签。
- **只读与压缩包保护**：
  - 若目标路径位于只读挂载卷、权限不足、或属于压缩包内部成员（archive member / 虚拟路径），分布式标签写入必须静默降级为仅保存集中式清单，不报错阻断用户收藏，也不为压缩包内部成员生成 `.ts/` sidecar。

### 3. 虚拟位置 `favorites:` 与交互入口（遵循 ADR-032）
- 实现 `LocationProvider` 与 `OpenLocation`：
  - `scheme() -> "favorites"`
  - `icon() -> Some("star")`
  - `verbs()`：
    - `drop: Some(Invocation::new("favorites.add"))`（支持从任意视图拖拽或粘贴文件到收藏夹）
    - `remove: Some(Verb::new(..., Invocation::new("favorites.remove")))`（在 `favorites:` 视图内执行 `Delete` / `take_out` 仅移出收藏夹，绝不删除物理文件）
  - `empty_state()`：提供引导文案（说明可通过快捷键、右键菜单或拖拽收藏文件）。
- 侧边栏与状态栏：
  - 通过 `app.registry.places.add(ID, Place::new(groups::PLACES.id, ...))` 注册到侧边栏 `PLACES` 分组。
  - 通过 `app.tallies` 可选暴露收藏数量统计。
- 命令集：
  - `favorites.toggle`：对选中项切换收藏状态（若全部已收藏则批量取消收藏，否则将未收藏项加入收藏）；绑定默认快捷键并注册到文件右键菜单。
  - `favorites.add`：将指定或选中的文件/文件夹加入收藏夹。
  - `favorites.remove`：将指定或选中的条目移出收藏夹（不删文件）。
  - `favorites.open`：导航打开 `favorites:` 虚拟位置。
  - `favorites.list`：返回当前收藏列表快照（供命令面板、脚本或测试调用）。
  - `favorites.reconcile`：触发一次显式双向对账，并返回补齐/吸收/跳过统计。

### 4. 实时追踪与双向对账（自愈）
- **应用内文件系统变动追踪**：
  - 通过 `app.executor.observe(ID, ...)` 结合 `skwir_core::op::Follow::new(changes)`，监听应用内的重命名、移动、移入废纸篓、恢复与彻底删除事件：
    - 重命名/移动：同步更新集中式清单中的 `path`（若路径位于已收藏目录之下，按前缀同步迁移）。
    - 彻底删除：从集中式清单移除对应条目。
- **分布式 → 集中式吸收**：
  - 监听 `Change::Metadata { path, field: keys::TAGS, .. }`：当启用镜像且检测到某路径的标签集合新增了当前 `mirror_tag` 时，自动吸收至集中式清单；当检测到 `mirror_tag` 被显式移除时，同步从集中式清单移出。
  - 避免循环写回：在内部执行由 `favorites` 自身发起的 `change_tags` 期间，通过防重入标记或幂等状态比对阻止双向回调死循环。
  - 在 `favorites.reconcile` 或首次水合时，可结合已加载标签索引（或当前目录/已读 `Notes`）吸收外部工具（如 TagSpaces、Finder）新增的带 `mirror_tag` 文件，实现跨机重建与外部移动自愈。
- **集中式 → 分布式补齐**：
  - 在水合或 `favorites.reconcile` 期间，若集中式清单中的条目在本地存在且可写，但 `app.notes.read_path(...)` 缺少 `mirror_tag`，则自动补写镜像标签；不可写或不支持 sidecar 的路径静默跳过。
- **外置卷/离线路径容错**：
  - 解析收藏条目时区分“父挂载卷离线（如 `/Volumes/BOX` 未挂载）”与“卷在线但文件不存在”：
    - 未挂载卷的条目**必须保留**在集中式清单中，不得静默清除，视图中跳过不可达条目或以离线占位方式安全展示，待卷重新挂载后自动恢复可用。
    - 仅在用户显式移除或确认彻底删除时清理条目。

### 5. 本地化与跨平台兼容
- 新增 `crates/plugins/favorites/locales/en.ftl` 与 `crates/plugins/favorites/locales/zh-Hans.ftl`，覆盖侧边栏名称、空状态文案、命令标题、设置项标签与通知文案。
- 运行 `just words` 同步更新 `crates/skwir/src/catalogs.rs`。
- 跨平台代码遵循 `#[cfg(unix)]` / `#[cfg(windows)]` 条件编译隔离，不在通用路径中硬编码 Unix 专属 metadata 方法。

## 验证命令

```bash
# 1. OpenSpec 严格校验（Wulfperl 与 Venire 同步目录）
openspec validate add-skwir-file-favorites --strict

# 2. 编译与单元测试（构建产物严格卸载至外置 SSD）
CARGO_TARGET_DIR=/Volumes/BOX/rossi-target/venire-skwir-011 cargo check --workspace
CARGO_TARGET_DIR=/Volumes/BOX/rossi-target/venire-skwir-011 cargo test -p skwir-plugin-favorites
CARGO_TARGET_DIR=/Volumes/BOX/rossi-target/venire-skwir-011 cargo test -p skwir

# 3. 本地化词条同步检查
just words
```
