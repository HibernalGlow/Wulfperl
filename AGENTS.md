# Wulfperl Agent 规则

## Skwir 桌面代码

- `vendor/skwir` 是自有 fork `HibernalGlow/skwir` 的子模块：开发直接在 `venire` 分支进行，`upstream` 仅用于合并 `skwir-org/skwir`。
- 插件、工作区、UI 或 GPUI 改动均维护在 fork 内；Wulfperl 专有宿主留在 `embed`。独立版与 Venire 内嵌视图共用该 fork。
- 仅在**发布**时推送 fork，再对齐本仓 gitlink、Venire `tools/skwir/fork.lock` 与 `UPSTREAM_PROVENANCE.json`（登记基线、fork 版本、文件/函数边界与验证命令）。
- 其他外部依赖（含 `mimageviewer`）优先用扩展或解耦补丁，并记录修改位置与适用基线。
- **日常开发默认对齐上游 Skwir 规范（方便直接 PR、免二次返工）**：在 `vendor/skwir` 编写通用功能或修复时，默认遵守 `vendor/skwir/AGENTS.md`、`CONTRIBUTING.md`、`clippy.toml` 与对应 `docs/invariants/*.md`：
  - 禁用 API 遵守 `clippy.toml`（用 `skwir_platform::process::command` 替代 `Command::new`，用 `skwir_platform::open`、`skwir_core::locale::zone`/`now`、`skwir_core::fs::watch`、`desktop_style::appearance(cx)`）。
  - UI 字号只用 `sizes::TextSizes`（`.text_body()` / `.text_small()`，禁用 `.text_xs()` 或硬编码字号），颜色走 `theme.rs` token，尺寸相关布局放 `prepaint`；文案写整句 `words!`，改动后运行 `python3 tools/words/extract.py` 并以 `--check` 校验零漂移。
  - 跨平台默认兼顾 macOS、Linux、Windows：路径比较/去重/共同祖先走 `skwir_core::os_path::as_compared` 或 `same_name_any_case`；location 参数用 `Address::location()` 或 `skwir_core::location::escape`；`#[cfg(...)]` 仅用于真正 OS 专属逻辑（辅助函数保持同 `cfg`），非 xattr 测试断言在 Windows/Wine 下保持可运行。
  - 所有 `#[allow(...)]` 必须写明 `reason = "..."`；测试夹具只用合成名称与路径，严禁个人用户名或本机真实路径。

## Git 与验证

- 保留现有工作；使用用户指定身份，不改身份配置、不加 Agent 署名；未获明确授权不提交或推送。
- 运行 `UPSTREAM_PROVENANCE.json` 中的锁定检查及相关单元测试；根工作区需在不初始化桌面子模块时独立构建；Rust 编译产物一律使用 `/Volumes/BOX/rossi-target/...`。
