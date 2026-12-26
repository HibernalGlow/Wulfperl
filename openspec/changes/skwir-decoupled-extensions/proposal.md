> 当前源码在 HibernalGlow/skwir 的 `venire` 分支。本文及配套设计和任务中的补丁与旧路径只记录迁移前的实现。现行构建和维护方式见[迁移说明](../migrate-skwir-to-fork/design.md)及[文件对照表](../migrate-skwir-to-fork/migration.md)。

# Skwir 插件与扩展

## 变更原则

Skwir 定制在 HibernalGlow/skwir 的 `venire` 分支实现。优先在插件内维护功能，缺少扩展点时直接修改 fork。两仓同步规格和来源版本。下列旧文件名仅用于追溯。

## 纳入范围

1. `embed/patches/tagspaces_rating.patch`：TagSpaces 侧车顶层 `"rating"`（1–5 星 / 0.5 步进）读写、清空与 `.ts/tsi.json` 兼容 `meta.tags` 去重。
2. `embed/patches/search_tab_preserve.patch`：在隐藏标签页休眠机制中豁免展示搜索结果的面板，并让 UI 仅在核心面板实际休眠时释放视图状态，修复关闭新标签页后原搜索页被重置的问题。
3. `embed/patches/query_path_exclude.patch`：在现有 `-tag:` / `-#tag` / `NOT` 语法基础上新增 `path:` / `-path:` / `NOT path:` 路径关键词匹配与排除，支持自动补全与语法高亮。
4. `embed/patches/query_presets.patch`：新增不绑定固定目录的搜索预设（`preset: true`、`query.save_preset`、`query.apply_preset`、侧边栏 `Presets` 分组与右键「Apply to Current Folder」），可将任意搜索条件组合复用到当前任意文件夹。
