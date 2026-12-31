## ADDED Requirements

### Requirement: 独立 Wulfperl 配置与内嵌覆盖层分别恢复
系统 SHALL 区分独立版和内嵌版偏好，保留双方手工数据。沿用原生目录 settings.toml、Freya projects/skwir/settings.toml 和共享 data.toml。旧覆盖层中的手工项目允许只读导入。无需独立版运行或另配网络服务。

#### Scenario: 旧数据首次同步
- **WHEN** 设备已有固定标签、互斥类别、颜色、保存的搜索或文件收藏
- **THEN** 系统 SHALL 按条合并，缺失的块、文件和新设备默认值不得清空已有内容

#### Scenario: 分开恢复
- **WHEN** 下载含有两套偏好的快照
- **THEN** 系统 SHALL 将可迁移设置分别恢复到原宿主，保留本地窗口、凭据、缓存和文件旁注

#### Scenario: 取消收藏
- **WHEN** 用户从已同步的清单中移除一项并再次同步
- **THEN** 系统 SHALL 传播该项移除且保留其他设备新加的项目
