## ADDED Requirements

### Requirement: 桌面构建共享 Skwir fork
桌面应用及其内嵌视图 SHALL 使用同一个可追溯的 fork 源码版本，构建期间 SHALL NOT 应用下游补丁栈。

#### Scenario: 构建两个入口
- **WHEN** 开发者从相同版本构建独立程序与内嵌视图
- **THEN** 两者及配套工作进程使用同一源码树和依赖锁，保留各自的启动方式

#### Scenario: 源码不可用
- **WHEN** 指定的源码不完整或缺少宿主适配
- **THEN** 构建明确失败并指出来源，禁止回退至未经定制的上游或旧缓存
