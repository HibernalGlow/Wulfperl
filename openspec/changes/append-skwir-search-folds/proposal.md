## Why

分组菜单遗漏书签保存的搜索，更新预设还会覆盖旧折叠组。

## What Changes

允许把当前折叠组追加到已保存搜索或跨目录预设，在侧栏逐项移除，并保留另存入口。

## Capabilities

### New Capabilities

- skwir-search-folds

## Impact

vendor/skwir/crates/plugins/query/src/ 的 lib.rs（place、query.group_menu、query.update_preset、query.apply_preset）、saved.rs（Edit::apply）复用 query.saved 和撤销链。search-pool/src/fold_edit.rs 共享 FoldEdit、capture_folds、apply_saved_folds 与菜单。增量预设通过 lib.rs 的 publish_sidebar、pool_folds.rs 的 register 及 store.rs、store/folds.rs 的 edit_folds 保存到按预设 ID 级联删除的 preset_folds，复用已有 SQLite 库。两个插件同步中英文词条。
