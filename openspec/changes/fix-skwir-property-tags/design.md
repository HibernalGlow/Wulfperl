## 实现边界

在 HibernalGlow/skwir 的 `venire` 工作树（HEAD `dec2d6be5d70a55ede613e9c2375136e3a816348`，上游 `0f583302df16a67231094550856cc2bf7b02665f`）直接修改。属性面板的标签布局没有插件扩展点。沿用 ADR-175 的双语详情、现有主题与标签交互，不改发布锁定值。

- `crates/ui/src/properties.rs` 的 `Row::stacked`、`render`、`row_element` 为标签提供全宽，标题和操作位于内容上方。
- `crates/ui/src/properties/tag_chips.rs` 的 `groups`、`render`、`chip` 共用手动和 AI 标签的置顶、分组、计数与交互。
- `crates/ui/src/tags.rs` 的 `TagPins::rank`、`detail_chip`、`detail_text` 用原名匹配收藏，限制标签宽度并允许自然换行。菜单和紧凑视图保留原布局。
- `crates/plugins/tags/src/appledouble.rs` 的测试 `a_sidecar_started_for_a_file_is_one_a_mac_reads_and_holds_every_note` 通过 `Tag::named` 创建带颜色的手动标签，补齐新版字段的默认值。存储逻辑不变。

## 验证

使用 macOS 隐藏 GPUI 窗口测量带标题、留白和滚动容器的标签区域。测试使用合成的中文译名与连续英文原名，调用实际的 `detail_chip`。单位为逻辑像素。

| 可用宽度 | 已置顶手动标签高度 | 已置顶 AI 标签高度（95%） |
| --- | --- | --- |
| 180 | 138.5 | 177.5 |
| 317 | 80 | 99.5 |
| 600 | 41 | 60.5 |

三档宽度下长标签均未超宽，两个短标签保持同排，高度为 20。复用现有文字、图钉、标签色和虚线样式，未调整全局设计契约。测量未覆盖实际宿主中的右键菜单、悬停和截图，保留人工验收任务。

在 fork 工作树运行 `cargo check --locked -p skwir-ui --tests` 通过。`cargo nextest run --locked -p skwir-ui -p skwir-plugin-tags --lib -E 'test(/^properties::|^tags::|pin|appledouble::/)'` 通过 55 项，筛选外 1078 项未运行。两仓均通过 `openspec validate fix-skwir-property-tags --strict`。本次改动尚未发布到锁定版本。
