## 1. 规格与基础配置

- [x] 1.1 在 Venire 与 Wulfperl 双仓创建 OpenSpec 变更 `upgrade-skwir-swimlanes-view` 并登记 `behavior.skwir.swimlanes_view`
- [x] 1.2 在 `skwir-core` 新增 `section::SWIMLANES` 与 l10n，保留「看板 / Board」，注册独立的「泳道 / Swimlanes」视图及工具栏图标
- [x] 1.3 在 `views/grid.rs` 与 `views/grid/covers.rs` 导出 `pub(crate)` 封面与几何辅助函数（不改 `GridView` 逻辑）

## 2. 设置、会话、缩放与命令接线

- [x] 2.1 在 `view.rs`、`settings.rs`、`session.rs`、`commands.rs`、`palette.rs`、`shell.rs`、`embed.rs` 完成 `Zooms::Swimlanes`、4 个设置项、`swimlanes_zoom` 与 4 条命令接线
- [x] 2.2 在 `address.rs` 的 `view_options` 同步泳道菜单项（卡片形态、按文件夹分组、合并等级、展开子文件夹、填充缩略图）

## 3. 泳道视图模块化实现

- [x] 3.1 拆分实现 `views/swimlanes/card.rs`（`SwimlanesCardStyle`、`SWIMLANES_ZOOMS`、`CardMetrics`、卡片与到达卡片渲染及封面复用）
- [x] 3.2 拆分实现 `views/swimlanes/grouping.rs`（LCA `common_ancestor`、`fold_folder`、`build_folder_swimlanes`、消歧、`group_columns_capped`）
- [x] 3.3 拆分实现 `views/swimlanes/bar.rs`（顶部轻量控制条：按文件夹分组、合并等级步进器、展开子文件夹、全局折叠/展开、卡片形态与缩放）
- [x] 3.4 拆分实现 `views/swimlanes/{mod,flat,column}.rs`（四模式判定、`FlatResults` 全宽网格、单列折叠窄轨、每列独立 `VisibleCovers`、`kept::across` 与键盘/滚动导航）

## 4. 测试、构建验证与记录

- [x] 4.1 运行视图、命令、设置、会话、菜单、工具栏、封面与嵌入初始化的定向测试（87/87 通过），并通过 fork 和 `embed` 宿主的 `cargo check --locked`
- [x] 4.2 更新 `Wulfperl/UPSTREAM_PROVENANCE.json`（`local_worktree`）并通过双仓 `openspec validate upgrade-skwir-swimlanes-view --strict`
- [x] 4.3 在嵌入宿主验证旧看板、独立泳道、重启恢复大图和缩放、折叠与展开、搜索平铺、按文件夹分成四列和向上合并成两列
- [x] 4.4 在已安装的中文独立版验证看板与泳道入口、视图切换和搜索结果分组
- [x] 4.5 核对独立版与嵌入窗口的视觉截图，检查卡片、封面和窄轨布局

## 5. 列头显示与搜索反馈

- [x] 5.1 实现小字路径和悬停滚动，接入独立设置、命令、视图菜单及中英文文案
- [x] 5.2 在工具条显示实时搜索命中数、检查次数、耗时和最近扫描的目录，保留失败与非泳道提示
- [x] 5.3 验证开关组合、长短名称、重启恢复和安装版

## 6. 大图复用网格与文件夹组叠放

- [x] 6.1 共用网格卡片、到达项、「名称下方」菜单及设置，按字段数计算高度
- [x] 6.2 短组纵向叠放，长组和窄轨独占一列，适配滚动与方向键，补充布局回归测试
- [x] 6.3 在嵌入宿主和安装版检查叠放、缩放重排、网格字段共享和折叠

## 7. 网格和泳道互补布局

- [ ] 7.1 网格并排设置、同排标题与卡片、选择和导航
- [ ] 7.2 泳道横向滚动、拖动与工具条跳列
- [ ] 7.3 验证几何、语言目录、编译、真实窗口和独立提交边界

## 范围外

不含发布、推送、更新子模块引用或改动 Flutter 设计令牌。
