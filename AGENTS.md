# Wulfperl Agent 规则

## Skwir 桌面代码

- `vendor/skwir` 是 HibernalGlow/skwir 的 Git 子模块。开发在 `venire`，从 `upstream` 合并 skwir-org/skwir。不得在上游默认分支落地业务改动。
- 优先在 fork 内维护独立插件和 crate，必要时直接修改 fork 的工作区、UI 或 GPUI。禁止维护 Wulfperl 或 Venire 下游补丁栈。独立版和 Venire 内嵌视图都使用该 fork。Wulfperl 专有宿主留在 `embed`。
- 两仓 OpenSpec 及 `UPSTREAM_PROVENANCE.json` 登记上游基线、fork 版本、文件和函数边界、验证命令。其他外部依赖（含 mimageviewer）仍优先使用扩展或解耦补丁，记录修改位置及适用基线。

## Git 与验证

- 保留现有工作，未经明确授权不得提交或推送。使用用户指定身份，不修改身份配置，不添加 Agent 署名。
- 先验证并发布子仓，再更新本仓 gitlink 和 Venire 的 `tools/skwir/fork.lock`。不要让已发布的父仓引用只在本机可见的提交。
- 运行来源清单内的锁定检查及相关单元测试。根工作区应能在不初始化桌面子模块时独立构建。
