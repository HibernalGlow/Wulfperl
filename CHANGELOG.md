# Changelog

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
