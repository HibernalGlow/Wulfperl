# Changelog

## [0.5.0](https://github.com/HibernalGlow/Wulfperl/compare/v0.4.0...v0.5.0) (2027-01-02)


### Features

* **skwir:** bump nsh-platform-gpui 0.12.0 & skwir 149405c ([28f444d](https://github.com/HibernalGlow/Wulfperl/commit/28f444d37fadfccbc4e149c0cbe4779877738441))
* **skwir:** bump submodule to 149405c with folds, reading progress, and panel fixes ([a89efce](https://github.com/HibernalGlow/Wulfperl/commit/a89efce63142a05fe73931afe20759c7052b6c7f))


### Bug Fixes

* **skwir-nsh-host:** await async open_window in main and smoke test ([57b8d90](https://github.com/HibernalGlow/Wulfperl/commit/57b8d90a711ca414a47d753823eb8fed9e31f316))

## [0.4.0](https://github.com/HibernalGlow/Wulfperl/compare/v0.3.0...v0.4.0) (2027-01-01)


### Features

* add creative LUT preview for images and video ([3afb837](https://github.com/HibernalGlow/Wulfperl/commit/3afb83787ec1526d0d8146775ebf953364ba3109))
* **adjustment:** 最終表示段スマートシャープ (シャープ化スライダー) を追加 ([bcea851](https://github.com/HibernalGlow/Wulfperl/commit/bcea85129bbd1cd86812bc4d6c22ef157d96a001))
* **edit:** 修復ツールと編集プレビューキャッシュを追加 ([0dac279](https://github.com/HibernalGlow/Wulfperl/commit/0dac2796a827b684b97f7ba3574cef759cc918be))
* **embed:** update nsh-platform-gpui for gpui-fast and archive provider ([a3a06e5](https://github.com/HibernalGlow/Wulfperl/commit/a3a06e5eaa37527da08846808e91153d2b938da2))
* **embed:** 引入 vendored nsh-platform-gpui 桌面宿主 ([acf131c](https://github.com/HibernalGlow/Wulfperl/commit/acf131cb374a3a31e18c3d79a4220612396fc6be))
* **embed:** 新增 Skwir 解耦补丁与 macOS/NSH 宿主 ([2887962](https://github.com/HibernalGlow/Wulfperl/commit/2887962a4b89b568138dfb2c3cd9fef852f0644e))
* GPUI Fast build, floating panels, and view size presets ([2eaa321](https://github.com/HibernalGlow/Wulfperl/commit/2eaa321a921cddea45f66b564abf940fa6d395e8))
* **mask:** Bucket fill bounded by the drawn mask in erase, conceal and local adjustment (1.673) ([af15985](https://github.com/HibernalGlow/Wulfperl/commit/af159854e3e626c9d2e01db74e645d3f89da1f17))
* **rossi-source:** export pinned source snapshots ([2d118cf](https://github.com/HibernalGlow/Wulfperl/commit/2d118cf2892e62827286b87d1dd62088c47104da))
* **rossi-source:** move AST extraction to Wulfperl ([b9f6bf8](https://github.com/HibernalGlow/Wulfperl/commit/b9f6bf821fdb793ec07bd87dc5960c0969b1894a))
* **skwir:** update submodule to gpui-fast standalone build ([564962f](https://github.com/HibernalGlow/Wulfperl/commit/564962fa82c25066a968dbd2f25fa0615e61f52f))
* **skwir:** update submodule to gpui-fast standalone build ([32d313f](https://github.com/HibernalGlow/Wulfperl/commit/32d313fe7de5ec1f34ba115880b4015341cf4270))
* **wulfperl:** establish Rossi Rust core repository ([82d64d5](https://github.com/HibernalGlow/Wulfperl/commit/82d64d53c7b8e69df604299cb5d257b4ad11aa41))


### Bug Fixes

* **ci:** enable bundled sqlite and macOS 12 target for DMG build ([cc60acf](https://github.com/HibernalGlow/Wulfperl/commit/cc60acfc817c891541189b23c643ef6080ed29fe))
* **ci:** enable bundled sqlite and macOS 12 target for DMG build ([feb4f30](https://github.com/HibernalGlow/Wulfperl/commit/feb4f3009ad73b0d163c7f35b0915513dc79b32f))
* **embed:** intercept NSH overlay pointer events above native views ([80a52b5](https://github.com/HibernalGlow/Wulfperl/commit/80a52b53d6013834205e699c186fd879d808f2c4))
* **rar:** 分割ボリューム通知のクラッシュを修正 ([b60cda7](https://github.com/HibernalGlow/Wulfperl/commit/b60cda7109c3ebb08d8478d847ccd295a92ed294))


### Performance Improvements

* **edit:** avoid expanding raster masks during paste ([1658f61](https://github.com/HibernalGlow/Wulfperl/commit/1658f61c6355cf164a46d58dabee2a76ec49730a))
* **mask:** Rasterise local-adjust shapes by row spans; check the clicked pixel first (1.673 review P2) ([e03ccc1](https://github.com/HibernalGlow/Wulfperl/commit/e03ccc168a889f6daf67d1f5a298e4d6cd32a96c))

## [0.3.0](https://github.com/HibernalGlow/Wulfperl/compare/v0.2.0...v0.3.0) (2027-01-01)


### Features

* add creative LUT preview for images and video ([3afb837](https://github.com/HibernalGlow/Wulfperl/commit/3afb83787ec1526d0d8146775ebf953364ba3109))
* **adjustment:** 最終表示段スマートシャープ (シャープ化スライダー) を追加 ([bcea851](https://github.com/HibernalGlow/Wulfperl/commit/bcea85129bbd1cd86812bc4d6c22ef157d96a001))
* **edit:** 修復ツールと編集プレビューキャッシュを追加 ([0dac279](https://github.com/HibernalGlow/Wulfperl/commit/0dac2796a827b684b97f7ba3574cef759cc918be))
* **embed:** update nsh-platform-gpui for gpui-fast and archive provider ([a3a06e5](https://github.com/HibernalGlow/Wulfperl/commit/a3a06e5eaa37527da08846808e91153d2b938da2))
* **embed:** 引入 vendored nsh-platform-gpui 桌面宿主 ([acf131c](https://github.com/HibernalGlow/Wulfperl/commit/acf131cb374a3a31e18c3d79a4220612396fc6be))
* **embed:** 新增 Skwir 解耦补丁与 macOS/NSH 宿主 ([2887962](https://github.com/HibernalGlow/Wulfperl/commit/2887962a4b89b568138dfb2c3cd9fef852f0644e))
* GPUI Fast build, floating panels, and view size presets ([2eaa321](https://github.com/HibernalGlow/Wulfperl/commit/2eaa321a921cddea45f66b564abf940fa6d395e8))
* **mask:** Bucket fill bounded by the drawn mask in erase, conceal and local adjustment (1.673) ([af15985](https://github.com/HibernalGlow/Wulfperl/commit/af159854e3e626c9d2e01db74e645d3f89da1f17))
* **rossi-source:** export pinned source snapshots ([2d118cf](https://github.com/HibernalGlow/Wulfperl/commit/2d118cf2892e62827286b87d1dd62088c47104da))
* **rossi-source:** move AST extraction to Wulfperl ([b9f6bf8](https://github.com/HibernalGlow/Wulfperl/commit/b9f6bf821fdb793ec07bd87dc5960c0969b1894a))
* **skwir:** update submodule to gpui-fast standalone build ([564962f](https://github.com/HibernalGlow/Wulfperl/commit/564962fa82c25066a968dbd2f25fa0615e61f52f))
* **skwir:** update submodule to gpui-fast standalone build ([32d313f](https://github.com/HibernalGlow/Wulfperl/commit/32d313fe7de5ec1f34ba115880b4015341cf4270))
* **wulfperl:** establish Rossi Rust core repository ([82d64d5](https://github.com/HibernalGlow/Wulfperl/commit/82d64d53c7b8e69df604299cb5d257b4ad11aa41))


### Bug Fixes

* **ci:** enable bundled sqlite and macOS 12 target for DMG build ([cc60acf](https://github.com/HibernalGlow/Wulfperl/commit/cc60acfc817c891541189b23c643ef6080ed29fe))
* **ci:** enable bundled sqlite and macOS 12 target for DMG build ([feb4f30](https://github.com/HibernalGlow/Wulfperl/commit/feb4f3009ad73b0d163c7f35b0915513dc79b32f))
* **embed:** intercept NSH overlay pointer events above native views ([80a52b5](https://github.com/HibernalGlow/Wulfperl/commit/80a52b53d6013834205e699c186fd879d808f2c4))
* **rar:** 分割ボリューム通知のクラッシュを修正 ([b60cda7](https://github.com/HibernalGlow/Wulfperl/commit/b60cda7109c3ebb08d8478d847ccd295a92ed294))


### Performance Improvements

* **edit:** avoid expanding raster masks during paste ([1658f61](https://github.com/HibernalGlow/Wulfperl/commit/1658f61c6355cf164a46d58dabee2a76ec49730a))
* **mask:** Rasterise local-adjust shapes by row spans; check the clicked pixel first (1.673 review P2) ([e03ccc1](https://github.com/HibernalGlow/Wulfperl/commit/e03ccc168a889f6daf67d1f5a298e4d6cd32a96c))

## [0.2.0](https://github.com/HibernalGlow/Wulfperl/compare/v0.1.0...v0.2.0) (2027-01-01)


### Features

* add creative LUT preview for images and video ([3afb837](https://github.com/HibernalGlow/Wulfperl/commit/3afb83787ec1526d0d8146775ebf953364ba3109))
* **adjustment:** 最終表示段スマートシャープ (シャープ化スライダー) を追加 ([bcea851](https://github.com/HibernalGlow/Wulfperl/commit/bcea85129bbd1cd86812bc4d6c22ef157d96a001))
* **edit:** 修復ツールと編集プレビューキャッシュを追加 ([0dac279](https://github.com/HibernalGlow/Wulfperl/commit/0dac2796a827b684b97f7ba3574cef759cc918be))
* **embed:** update nsh-platform-gpui for gpui-fast and archive provider ([a3a06e5](https://github.com/HibernalGlow/Wulfperl/commit/a3a06e5eaa37527da08846808e91153d2b938da2))
* **embed:** 引入 vendored nsh-platform-gpui 桌面宿主 ([acf131c](https://github.com/HibernalGlow/Wulfperl/commit/acf131cb374a3a31e18c3d79a4220612396fc6be))
* **embed:** 新增 Skwir 解耦补丁与 macOS/NSH 宿主 ([2887962](https://github.com/HibernalGlow/Wulfperl/commit/2887962a4b89b568138dfb2c3cd9fef852f0644e))
* GPUI Fast build, floating panels, and view size presets ([2eaa321](https://github.com/HibernalGlow/Wulfperl/commit/2eaa321a921cddea45f66b564abf940fa6d395e8))
* **mask:** Bucket fill bounded by the drawn mask in erase, conceal and local adjustment (1.673) ([af15985](https://github.com/HibernalGlow/Wulfperl/commit/af159854e3e626c9d2e01db74e645d3f89da1f17))
* **rossi-source:** export pinned source snapshots ([2d118cf](https://github.com/HibernalGlow/Wulfperl/commit/2d118cf2892e62827286b87d1dd62088c47104da))
* **rossi-source:** move AST extraction to Wulfperl ([b9f6bf8](https://github.com/HibernalGlow/Wulfperl/commit/b9f6bf821fdb793ec07bd87dc5960c0969b1894a))
* **skwir:** update submodule to gpui-fast standalone build ([564962f](https://github.com/HibernalGlow/Wulfperl/commit/564962fa82c25066a968dbd2f25fa0615e61f52f))
* **skwir:** update submodule to gpui-fast standalone build ([32d313f](https://github.com/HibernalGlow/Wulfperl/commit/32d313fe7de5ec1f34ba115880b4015341cf4270))
* **wulfperl:** establish Rossi Rust core repository ([82d64d5](https://github.com/HibernalGlow/Wulfperl/commit/82d64d53c7b8e69df604299cb5d257b4ad11aa41))


### Bug Fixes

* **ci:** enable bundled sqlite and macOS 12 target for DMG build ([cc60acf](https://github.com/HibernalGlow/Wulfperl/commit/cc60acfc817c891541189b23c643ef6080ed29fe))
* **ci:** enable bundled sqlite and macOS 12 target for DMG build ([feb4f30](https://github.com/HibernalGlow/Wulfperl/commit/feb4f3009ad73b0d163c7f35b0915513dc79b32f))
* **embed:** intercept NSH overlay pointer events above native views ([80a52b5](https://github.com/HibernalGlow/Wulfperl/commit/80a52b53d6013834205e699c186fd879d808f2c4))
* **rar:** 分割ボリューム通知のクラッシュを修正 ([b60cda7](https://github.com/HibernalGlow/Wulfperl/commit/b60cda7109c3ebb08d8478d847ccd295a92ed294))


### Performance Improvements

* **edit:** avoid expanding raster masks during paste ([1658f61](https://github.com/HibernalGlow/Wulfperl/commit/1658f61c6355cf164a46d58dabee2a76ec49730a))
* **mask:** Rasterise local-adjust shapes by row spans; check the clicked pixel first (1.673 review P2) ([e03ccc1](https://github.com/HibernalGlow/Wulfperl/commit/e03ccc168a889f6daf67d1f5a298e4d6cd32a96c))

## [0.1.0](https://github.com/HibernalGlow/Wulfperl/compare/v0.1.0...v0.1.0) (2026-12-30)


### Features

* add creative LUT preview for images and video ([3afb837](https://github.com/HibernalGlow/Wulfperl/commit/3afb83787ec1526d0d8146775ebf953364ba3109))
* **adjustment:** 最終表示段スマートシャープ (シャープ化スライダー) を追加 ([bcea851](https://github.com/HibernalGlow/Wulfperl/commit/bcea85129bbd1cd86812bc4d6c22ef157d96a001))
* **edit:** 修復ツールと編集プレビューキャッシュを追加 ([0dac279](https://github.com/HibernalGlow/Wulfperl/commit/0dac2796a827b684b97f7ba3574cef759cc918be))
* **embed:** 引入 vendored nsh-platform-gpui 桌面宿主 ([acf131c](https://github.com/HibernalGlow/Wulfperl/commit/acf131cb374a3a31e18c3d79a4220612396fc6be))
* **embed:** 新增 Skwir 解耦补丁与 macOS/NSH 宿主 ([2887962](https://github.com/HibernalGlow/Wulfperl/commit/2887962a4b89b568138dfb2c3cd9fef852f0644e))
* **mask:** Bucket fill bounded by the drawn mask in erase, conceal and local adjustment (1.673) ([af15985](https://github.com/HibernalGlow/Wulfperl/commit/af159854e3e626c9d2e01db74e645d3f89da1f17))
* **rossi-source:** export pinned source snapshots ([2d118cf](https://github.com/HibernalGlow/Wulfperl/commit/2d118cf2892e62827286b87d1dd62088c47104da))
* **rossi-source:** move AST extraction to Wulfperl ([b9f6bf8](https://github.com/HibernalGlow/Wulfperl/commit/b9f6bf821fdb793ec07bd87dc5960c0969b1894a))
* **wulfperl:** establish Rossi Rust core repository ([82d64d5](https://github.com/HibernalGlow/Wulfperl/commit/82d64d53c7b8e69df604299cb5d257b4ad11aa41))


### Bug Fixes

* **ci:** enable bundled sqlite and macOS 12 target for DMG build ([cc60acf](https://github.com/HibernalGlow/Wulfperl/commit/cc60acfc817c891541189b23c643ef6080ed29fe))
* **rar:** 分割ボリューム通知のクラッシュを修正 ([b60cda7](https://github.com/HibernalGlow/Wulfperl/commit/b60cda7109c3ebb08d8478d847ccd295a92ed294))


### Performance Improvements

* **edit:** avoid expanding raster masks during paste ([1658f61](https://github.com/HibernalGlow/Wulfperl/commit/1658f61c6355cf164a46d58dabee2a76ec49730a))
* **mask:** Rasterise local-adjust shapes by row spans; check the clicked pixel first (1.673 review P2) ([e03ccc1](https://github.com/HibernalGlow/Wulfperl/commit/e03ccc168a889f6daf67d1f5a298e4d6cd32a96c))

## 0.1.0 (2026-12-30)


### Features

* add creative LUT preview for images and video ([3afb837](https://github.com/HibernalGlow/Wulfperl/commit/3afb83787ec1526d0d8146775ebf953364ba3109))
* **adjustment:** 最終表示段スマートシャープ (シャープ化スライダー) を追加 ([bcea851](https://github.com/HibernalGlow/Wulfperl/commit/bcea85129bbd1cd86812bc4d6c22ef157d96a001))
* **edit:** 修復ツールと編集プレビューキャッシュを追加 ([0dac279](https://github.com/HibernalGlow/Wulfperl/commit/0dac2796a827b684b97f7ba3574cef759cc918be))
* **embed:** 引入 vendored nsh-platform-gpui 桌面宿主 ([acf131c](https://github.com/HibernalGlow/Wulfperl/commit/acf131cb374a3a31e18c3d79a4220612396fc6be))
* **embed:** 新增 Skwir 解耦补丁与 macOS/NSH 宿主 ([2887962](https://github.com/HibernalGlow/Wulfperl/commit/2887962a4b89b568138dfb2c3cd9fef852f0644e))
* **mask:** Bucket fill bounded by the drawn mask in erase, conceal and local adjustment (1.673) ([af15985](https://github.com/HibernalGlow/Wulfperl/commit/af159854e3e626c9d2e01db74e645d3f89da1f17))
* **rossi-source:** export pinned source snapshots ([2d118cf](https://github.com/HibernalGlow/Wulfperl/commit/2d118cf2892e62827286b87d1dd62088c47104da))
* **rossi-source:** move AST extraction to Wulfperl ([b9f6bf8](https://github.com/HibernalGlow/Wulfperl/commit/b9f6bf821fdb793ec07bd87dc5960c0969b1894a))
* **wulfperl:** establish Rossi Rust core repository ([82d64d5](https://github.com/HibernalGlow/Wulfperl/commit/82d64d53c7b8e69df604299cb5d257b4ad11aa41))


### Bug Fixes

* **rar:** 分割ボリューム通知のクラッシュを修正 ([b60cda7](https://github.com/HibernalGlow/Wulfperl/commit/b60cda7109c3ebb08d8478d847ccd295a92ed294))


### Performance Improvements

* **edit:** avoid expanding raster masks during paste ([1658f61](https://github.com/HibernalGlow/Wulfperl/commit/1658f61c6355cf164a46d58dabee2a76ec49730a))
* **mask:** Rasterise local-adjust shapes by row spans; check the clicked pixel first (1.673 review P2) ([e03ccc1](https://github.com/HibernalGlow/Wulfperl/commit/e03ccc168a889f6daf67d1f5a298e4d6cd32a96c))
