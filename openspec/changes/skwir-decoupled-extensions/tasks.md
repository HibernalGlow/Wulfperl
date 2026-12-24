## Tasks

- [x] 1.1 在 `Venire/tools/skwir/tagspaces_rating.patch` 实现 TagSpaces 顶层 `"rating"`（1–5 星 / 0.5 步进）与 `.ts/tsi.json` `meta.tags` 支持并同步至 `Wulfperl/embed/patches/tagspaces_rating.patch`
- [x] 1.2 在 `Venire/tools/skwir/search_tab_preserve.patch` 修复新标签页关闭后原搜索重置问题并同步至 `Wulfperl/embed/patches/search_tab_preserve.patch`
- [x] 1.3 更新 `Wulfperl/UPSTREAM_PROVENANCE.json`、`Wulfperl/AGENTS.md` 及本 OpenSpec 变更记录
- [x] 1.4 运行 `python3 tools/skwir/prepare.py` 验证 `-F0` 严格应用，并通过单元测试验证 `skwir-plugin-tagspaces`、`skwir-core`（tabs）与 `skwir-ui` 编译检查
- [x] 1.5 在 `Venire/tools/skwir/query_path_exclude.patch` 实现 `path:` / `-path:` / `NOT path:` 路径关键词匹配与排除并同步至 `Wulfperl/embed/patches/query_path_exclude.patch`
- [x] 1.6 在 `Venire/tools/skwir/query_presets.patch` 实现跨文件夹通用搜索预设（`query.save_preset`、`query.apply_preset`、侧边栏 `Presets` 与新标签页无 lens 污染应用）并同步至 `Wulfperl/embed/patches/query_presets.patch`
- [x] 1.7 更新 `Wulfperl/UPSTREAM_PROVENANCE.json` 与双仓 OpenSpec，运行 `python3 tools/skwir/prepare.py` 并通过 Paseo 终端执行 `skwir-plugin-query` 定向单元测试（6/6 通过）
