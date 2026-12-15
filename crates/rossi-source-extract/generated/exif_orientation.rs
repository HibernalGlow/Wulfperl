// Copyright (c) 2026 SANO Taku (Mikage Sawatari), MIT.
// Generated from mImageViewer@src/thumb_loader.rs; do not edit.
/// バイト列から EXIF Orientation を読み取る（ZIP 内画像用）。
pub fn apply_exif_orientation_from_bytes(
    img: image::DynamicImage,
    bytes: &[u8],
) -> image::DynamicImage {
    let orientation = read_exif_orientation_from_bytes(bytes);
    apply_orientation(img, orientation)
}
pub fn read_exif_orientation_from_bytes(bytes: &[u8]) -> u16 {
    read_exif_orientation_from_bytes_if_present(bytes).unwrap_or(1)
}
fn orientation_from_rexif_entry(entry: &rexif::ExifEntry) -> Option<u16> {
    entry
        .value
        .to_i64(0)
        .and_then(|v| u16::try_from(v).ok())
        .filter(|v| (1..=8).contains(v))
        .or_else(|| {
            entry
                .value_more_readable
                .trim()
                .parse::<u16>()
                .ok()
                .filter(|v| (1..=8).contains(v))
        })
        .or_else(|| orientation_from_text(&entry.value_more_readable))
}
/// rexif の value_more_readable テキストから Orientation 値を推測する
fn orientation_from_text(text: &str) -> Option<u16> {
    let t = text.to_lowercase();
    if t.contains("straight") || t.contains("normal") {
        return Some(1);
    }
    if t.contains("rotated to left") || t.contains("90 cw") {
        return Some(6);
    }
    if t.contains("upside down") || t.contains("180") {
        return Some(3);
    }
    if t.contains("rotated to right") || t.contains("270 cw") || t.contains("90 ccw") {
        return Some(8);
    }
    if t.contains("mirrored horizontally") {
        return Some(2);
    }
    if t.contains("mirrored vertically") {
        return Some(4);
    }
    None
}
pub(crate) fn apply_orientation(
    img: image::DynamicImage,
    orientation: u16,
) -> image::DynamicImage {
    match orientation {
        1 => img,
        2 => img.fliph(),
        3 => img.rotate180(),
        4 => img.flipv(),
        5 => img.rotate90().fliph(),
        6 => img.rotate90(),
        7 => img.rotate90().flipv(),
        8 => img.rotate270(),
        _ => img,
    }
}
pub(crate) fn read_exif_orientation_from_bytes_if_present(bytes: &[u8]) -> Option<u16> {
    rexif::parse_buffer(bytes)
        .ok()
        .and_then(|exif| {
            exif.entries
                .iter()
                .find(|e| e.ifd.tag == 274)
                .and_then(orientation_from_rexif_entry)
        })
}
