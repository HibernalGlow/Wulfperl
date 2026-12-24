# Wulfperl Agent 规则

Wulfperl 是 Freya 生态（Venire / Rossi）的独立 Rust 核心与 Skwir 嵌入层专属仓库。所有在本仓库开展的研发与同步工作必须遵守以下底线：

## 上游解耦与拓展优先

1. **优先拓展与解耦补丁**：对上游项目（如 `vendor/skwir`、`mimageviewer` 等）新增能力或修复缺陷时，**优先以插件/独立 crate 拓展或解耦补丁（`embed/patches/*.patch`）形式实现**；只有在拓展接口或补丁机制确实无法实现时，才允许直接改动上游源码。
2. **与上游代码保持物理隔离**：不得污染上游工作树或把业务专属逻辑硬编码进上游默认分支，确保升级或合并上游（`git merge` / `rebase` / 升级锁定提交）保持干净可复现。
3. **修改位置必须登记 OpenSpec**：凡新增功能、补丁或上游适配改动，必须在 `openspec/changes/`（及归档后的 `openspec/specs/`）与 `UPSTREAM_PROVENANCE.json` 中记录精确修改位置（文件、函数、补丁文件名、适用上游基线提交及验证命令）。
4. **专属仓库双向同步**：在 Venire（如 `tools/skwir/*.patch`）或 Rossi 中沉淀的通用 Skwir / Wulfperl 补丁与拓展，需同步回本仓库（`embed/patches/`、`crates/` 及 `openspec/`），保持单一权威来源。

## Git 与验证

- 提交使用用户指定的 Git 身份，不修改身份配置，不添加 Agent 署名或 `Co-authored-by`。未获明确要求时不执行 `git commit`。
- 补丁须可对目标上游提交以严格上下文（`patch -p1 -F0`）干净应用，并附带对应单元测试验证。
