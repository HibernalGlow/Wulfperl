# Proposal: Skwir 解耦拓展与补丁管理（skwir-decoupled-extensions）

## 背景与动机

Venire / Rossi 通过 Wulfperl 嵌入固定版本的 Skwir 桌面文件管理器（当前锁定上游 `v0.11.0`，commit `82bc1a359ce3c3c2abcaf068fa203c01af733bab`）。为了满足 TagSpaces 侧车评分、`.ts/tsi.json` `meta.tags` 索引识别以及「在新标签页打开搜索结果后关闭新标签页不重置原搜索」的交互需求，同时确保未来合并上游更新时无源码冲突，需要将所有面向 Skwir 上游的定制能力以**拓展/解耦补丁**形式维护并统一在 Wulfperl OpenSpec 中登记修改位置。

## 变更原则

- **优先拓展/插件或解耦补丁**：不得直接改写上游工作树源码；只有在扩展点无法触达时才以最小化、严格上下文（`patch -p1 -F0`）补丁实现。
- **单一归档与双向同步**：Venire 中 `tools/skwir/*.patch` 与 Wulfperl 中 `embed/patches/*.patch` 保持逐字节一致，所有修改点、边界与单测验收记录在 OpenSpec 与 `UPSTREAM_PROVENANCE.json`。

## 纳入范围

1. `embed/patches/tagspaces_rating.patch`：TagSpaces 侧车顶层 `"rating"`（1–5 星 / 0.5 步进）读写、清空与 `.ts/tsi.json` 兼容 `meta.tags` 去重。
2. `embed/patches/search_tab_preserve.patch`：在隐藏标签页休眠机制中豁免展示搜索结果的面板，并让 UI 仅在核心面板实际休眠时释放视图状态，修复关闭新标签页后原搜索页被重置的问题。
3. `embed/patches/query_path_exclude.patch`：在现有 `-tag:` / `-#tag` / `NOT` 语法基础上新增 `path:` / `-path:` / `NOT path:` 路径关键词匹配与排除，支持自动补全与语法高亮。
4. `embed/patches/query_presets.patch`：新增不绑定固定目录的搜索预设（`preset: true`、`query.save_preset`、`query.apply_preset`、侧边栏 `Presets` 分组与右键「Apply to Current Folder」），可将任意搜索条件组合复用到当前任意文件夹。
