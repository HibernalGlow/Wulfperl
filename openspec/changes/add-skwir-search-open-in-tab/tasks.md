变更分类：`FEATURE`、`BEHAVIOR`（无 `VISUAL` 设计 token 变更）。

## 1. 实施与同步

- [x] 1.1 通过 `openspec new change add-skwir-search-open-in-tab` 创建 OpenSpec 变更并登记 `openspec/ids.yaml` 条目 `behavior.skwir.search_open_in_tab`。
- [x] 1.2 在 fork 实现搜索结果新标签页路由。
- [x] 1.3 更新 fork 的内嵌适配层 `crates/venire-view/src/lib.rs`。
- [x] 1.4 同步 OpenSpec 与 `UPSTREAM_PROVENANCE.json` 到 Wulfperl 仓库。

## 2. 验证

- [x] 2.1 校验锁定的 fork 源码与依赖。
- [x] 2.2 在 fork 运行 `skwir-core`、`skwir-plugin-open-with`、`skwir-ui`、`venire-view` 定向单元测试及 `skwir` `cargo check`。
- [x] 2.3 运行 `openspec validate add-skwir-search-open-in-tab --strict` 与 `openspec validate --specs --strict`。

## 3. Needs Verification

- [ ] 3.1 通过 `bash tools/skwir/package_standalone_dmg.sh --install` 重新打包并重启 Wulfperl，实机验证在搜索状态下双击打开文件夹、使用 View 菜单 / Settings → General → Tabs / 命令面板切换开关以及关闭新标签页返回原搜索结果。

`dec2d6be5` 通过锁定编译检查与定向测试，包含从搜索结果打开目录和目录符号链接。两仓本变更严格校验通过。长期规格严格校验中 Wulfperl 通过，Venire 的既有 `ptilo-reader-auto-save` 因 Purpose 少于 50 字符未通过。
