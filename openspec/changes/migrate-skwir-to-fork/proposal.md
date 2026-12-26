## Why

独立版、嵌入版与 Wulfperl 子模块曾使用不同的 Skwir 代码。统一源码可让同一修复同时进入三条构建路径。

## What Changes

- 由 HibernalGlow/skwir 的 venire 分支维护插件、工作区和宿主接线。
- 从同一 fork 构建独立程序、工作进程和内嵌视图。旧补丁名仅用于迁移追溯。

## Impact

影响 Venire 的 macOS 构建、Wulfperl 的桌面子模块与宿主。保留根 Rust 核心独立分发和上游隔离。
