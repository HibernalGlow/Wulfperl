## Why

目录封面与普通元数据绑定，按标签排序、筛选或加载详情时会深入读取屏幕外的文件夹。一批中较慢的目录也会延迟其余封面的显示。

## What Changes

- 变更分类为 BEHAVIOR、ARCHITECTURE、BUGFIX。把封面读取限制在网格当前可见目录，切换位置即取消，返回时复用有效结果。
- 保留封面优先级、远程读取策略、现有设置、原生解码和图标回退。范围外包括重新设计网格、更改排序、建立磁盘索引和批量生成其他能力规格。

## Capabilities

### New Capabilities

- `skwir-folder-loading` 规定封面提供者和可见网格之间的按需读取契约。

### Modified Capabilities

无。兼容原有文件夹封面和归档搜索预览。

## Impact

在 fork 优化 Skwir 核心元数据、缩略图插件和网格。无需数据迁移。
