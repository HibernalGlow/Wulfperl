# Rust Core Distribution

## Purpose

Wulfperl 为 Rossi 提供可独立构建、可固定版本消费并保留上游来源证据的框架无关 Rust 核心。仓库只包含明确纳入范围的 crate 与同步元数据，不复制 mImageViewer 的完整应用源码树。

## Requirements

### Requirement: Workspace SHALL build independently

Wulfperl 的 Cargo workspace MUST 在不检出 mImageViewer 完整仓库的情况下解析和测试其纳入的 crate。

#### Scenario: Clean checkout
- **WHEN** 构建者从 Wulfperl 干净检出并运行 workspace metadata 与 tests
- **THEN** Cargo SHALL 只使用 Wulfperl 声明的源码和外部 registry 依赖完成操作

### Requirement: Upstream provenance SHALL be recorded

每个来自上游的 crate MUST 在 provenance 清单中记录来源仓库、基准 commit、提取路径、许可证和本地补丁。

#### Scenario: Audit a crate
- **WHEN** 维护者审查任一 Wulfperl crate
- **THEN** 能从 provenance 清单定位其上游来源和验证命令
