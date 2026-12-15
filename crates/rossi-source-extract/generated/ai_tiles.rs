// Copyright (c) 2026 SANO Taku (Mikage Sawatari), MIT.
// Generated from mImageViewer@src/ai/upscale.rs; do not edit.
#[derive(Debug, Clone)]
pub struct TileRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}
pub fn compute_tiles(
    img_w: u32,
    img_h: u32,
    tile_size: u32,
    overlap: u32,
) -> Vec<TileRect> {
    let mut tiles = Vec::new();
    let step = tile_size.saturating_sub(overlap).max(1);
    let mut y = 0u32;
    loop {
        let ty = y;
        let th = tile_size.min(img_h.saturating_sub(ty));
        if th == 0 {
            break;
        }
        let mut x = 0u32;
        loop {
            let tx = x;
            let tw = tile_size.min(img_w.saturating_sub(tx));
            if tw == 0 {
                break;
            }
            tiles
                .push(TileRect {
                    x: tx,
                    y: ty,
                    w: tw,
                    h: th,
                });
            if tx + tw >= img_w {
                break;
            }
            x += step;
            if x + tile_size > img_w {
                x = img_w.saturating_sub(tile_size);
            }
        }
        if ty + th >= img_h {
            break;
        }
        y += step;
        if y + tile_size > img_h {
            y = img_h.saturating_sub(tile_size);
        }
    }
    tiles
}
