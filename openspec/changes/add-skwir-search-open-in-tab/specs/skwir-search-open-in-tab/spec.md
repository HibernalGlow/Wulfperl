## Purpose

为 Skwir 提供持久化开关 `core.search_open_in_tab`（默认开启），避免在搜索结果视图下打开文件夹、位置、包内容、虚拟压缩包或执行“在文件夹中显示”时原地替换当前搜索结果。

范围外包括改变普通未过滤文件夹的导航方式、修改外部文件默认打开行为或变更 `venire.DESIGN` 设计 token。

## ADDED Requirements

### Requirement: 搜索状态下打开目标默认以新标签页打开

系统 SHALL 提供持久化布尔设置 `core.search_open_in_tab`（默认 `true`），在 Settings → General → Tabs、View 菜单（非对话框与查看器窗口）以及命令面板（`ui.search_open_in_tab`）中暴露“搜索中打开默认以新标签页打开”开关。

#### Scenario: 开关开启时从搜索结果打开目录或位置
- **WHEN** `core.search_open_in_tab` 为 `true`，且当前窗格处于 `query:` 搜索、`pool:` 增量搜索预设池或无 lens 的目录内过滤状态，用户打开文件夹、指向文件夹的符号链接、位置或包内容
- **THEN** 目标在新的激活标签页中打开（`show = true`），原搜索结果标签页保持原样留在后方

#### Scenario: 开关开启时从搜索结果执行在文件夹中显示
- **WHEN** `core.search_open_in_tab` 为 `true`，且当前窗格处于搜索状态，用户执行 `show_in_folder`
- **THEN** 文件所在父目录在新的激活标签页中打开并选中该文件，原搜索结果标签页保持不变

#### Scenario: 开关开启时内嵌模式从搜索结果导航到虚拟压缩包或目录
- **WHEN** `core.search_open_in_tab` 为 `true`，且 Venire 内嵌 Skwir 当前活动窗格处于搜索状态，入口打开回调产生 `OpenEntryOutcome::Navigate(dest)`
- **THEN** 内嵌适配层将其升级为 `OpenEntryOutcome::OpenInNewTab(dest)`，在新标签页打开目标并保留原搜索标签页

#### Scenario: 开关关闭时原地替换
- **WHEN** 用户将 `core.search_open_in_tab` 设为 `false`，并在搜索状态下打开目标或执行 `show_in_folder`
- **THEN** 目标在当前窗格原地导航并替换搜索结果，不新增标签页

#### Scenario: 普通未过滤文件夹与单标签窗口保持原有行为
- **WHEN** 当前窗格显示未过滤的普通文件夹，或当前窗口为不支持多标签的对话框/查看器窗口
- **THEN** 未过滤普通文件夹仍在当前窗格原地导航；单标签对话框/查看器窗口由 `App::new_tab` 回退为原地导航，且 View 菜单隐藏该开关项

#### Scenario: 开关持久化与多入口同步
- **WHEN** 用户在 Settings → General → Tabs、View 菜单或通过命令 `ui.search_open_in_tab` 切换该开关
- **THEN** 变更持久化写入 `core.search_open_in_tab`，并在 Settings 与 View 菜单间保持同步
