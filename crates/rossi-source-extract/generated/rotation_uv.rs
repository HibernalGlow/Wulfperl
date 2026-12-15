// Copyright (c) 2026 SANO Taku (Mikage Sawatari), MIT.
// Generated from mImageViewer@src/displayed_image_transform.rs; do not edit.
pub fn inverse_uv(rotation: Rotation, u: f32, v: f32) -> (f32, f32) {
    match rotation {
        Rotation::None => (u, v),
        Rotation::Cw90 => (v, 1.0 - u),
        Rotation::Cw180 => (1.0 - u, 1.0 - v),
        Rotation::Cw270 => (1.0 - v, u),
    }
}
pub fn forward_uv(rotation: Rotation, s: f32, t: f32) -> (f32, f32) {
    match rotation {
        Rotation::None => (s, t),
        Rotation::Cw90 => (1.0 - t, s),
        Rotation::Cw180 => (1.0 - s, 1.0 - t),
        Rotation::Cw270 => (t, 1.0 - s),
    }
}
