## Why

带大量标签的搜索在视图隐藏时仍占用内存并持续读取文件。

## What Changes

标签插件共享字符串。查询插件延迟加载结果详情。内嵌视图隐藏时撤销搜索工作并释放图像，重新显示时恢复。

## Capabilities

### New Capabilities

- skwir-search-memory

## Impact

保留标签字段、历史结果与查询语义。独立应用沿用原窗口生命周期。
