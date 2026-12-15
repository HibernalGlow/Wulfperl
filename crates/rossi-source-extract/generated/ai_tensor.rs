// Copyright (c) 2026 SANO Taku (Mikage Sawatari), MIT.
// Generated from mImageViewer@src/ai/upscale.rs; do not edit.
/// `extract_tile` 第 3 引数: `tile_size` (= 物理 tile サイズ、tile.w/.h より大きいことがある)。
/// 画像端の不完全 tile (= img_w/h < tile_size のとき発生) でも、テンソルは常に
/// `tile_size × tile_size` の形状で生成し、不足領域はゼロ詰めする。
///
/// なぜ必要か (Apr 29 ユーザー報告):
///   pre-built TRT engine は warmup shape (例: 512×512) で固定されている。
///   640×480 画像を tile_size=512 で処理すると th=480 の不完全 tile が出来、
///   shape (1,3,480,512) でセッション実行 → engine と不一致 → TRT が再 build を
///   試みるが pack に builder_resource が無いため `TensorRT EP failed to create
///   engine from network` エラー。常に shape を tile_size に揃えれば回避できる。
///
/// 出力テンソルの不要領域 (tile.w..tile_size の右端、tile.h..tile_size の下端) は
/// 後段の `build_tile_output` で `tile.w * scale × tile.h * scale` に crop して
/// 捨てるので、最終画像には混入しない。pad は zero (= 黒)。
pub fn extract_tile(
    rgb: &image::RgbImage,
    tile: &TileRect,
    tile_size: u32,
) -> ndarray::Array4<f32> {
    let canvas = tile_size as usize;
    let tw = tile.w as usize;
    let th = tile.h as usize;
    debug_assert!(tw <= canvas && th <= canvas, "tile larger than tile_size");
    let mut tensor = ndarray::Array4::<f32>::zeros((1, 3, canvas, canvas));
    for dy in 0..th {
        for dx in 0..tw {
            let px = rgb.get_pixel(tile.x + dx as u32, tile.y + dy as u32);
            for c in 0..3 {
                tensor[[0, c, dy, dx]] = px.0[c] as f32 / 255.0;
            }
        }
    }
    tensor
}
