// Copyright (c) 2026 SANO Taku (Mikage Sawatari), MIT.
// Generated from mImageViewer@src/canonical_image_loader.rs; do not edit.
fn read_byte(reader: &mut dyn Read) -> Option<u8> {
    let mut byte = [0_u8; 1];
    reader.read_exact(&mut byte).ok()?;
    Some(byte[0])
}
fn skip_bytes(reader: &mut dyn Read, mut len: usize) -> bool {
    let mut scratch = [0_u8; 4096];
    while len > 0 {
        let chunk = len.min(scratch.len());
        if reader.read_exact(&mut scratch[..chunk]).is_err() {
            return false;
        }
        len -= chunk;
    }
    true
}
fn skip_gif_sub_blocks(reader: &mut dyn Read) -> bool {
    loop {
        let Some(len) = read_byte(reader) else {
            return false;
        };
        if len == 0 {
            return true;
        }
        if !skip_bytes(reader, usize::from(len)) {
            return false;
        }
    }
}
fn gif_has_multiple_frames(reader: &mut dyn Read) -> bool {
    let mut header = [0_u8; 13];
    if reader.read_exact(&mut header).is_err()
        || !matches!(& header[..6], b"GIF87a" | b"GIF89a")
    {
        return false;
    }
    if header[10] & 0x80 != 0 {
        let color_table_len = 3_usize << (usize::from(header[10] & 0x07) + 1);
        if !skip_bytes(reader, color_table_len) {
            return false;
        }
    }
    let mut frames = 0_u8;
    loop {
        match read_byte(reader) {
            Some(0x2c) => {
                frames += 1;
                if frames > 1 {
                    return true;
                }
                let mut descriptor = [0_u8; 9];
                if reader.read_exact(&mut descriptor).is_err() {
                    return false;
                }
                if descriptor[8] & 0x80 != 0 {
                    let color_table_len = 3_usize
                        << (usize::from(descriptor[8] & 0x07) + 1);
                    if !skip_bytes(reader, color_table_len) {
                        return false;
                    }
                }
                if read_byte(reader).is_none() || !skip_gif_sub_blocks(reader) {
                    return false;
                }
            }
            Some(0x21) => {
                if read_byte(reader).is_none() || !skip_gif_sub_blocks(reader) {
                    return false;
                }
            }
            Some(0x3b) | None => return false,
            Some(0x00) => {}
            Some(_) => return false,
        }
    }
}
fn apng_has_multiple_frames(reader: &mut dyn Read) -> bool {
    let mut signature = [0_u8; 8];
    if reader.read_exact(&mut signature).is_err() || signature != *b"\x89PNG\r\n\x1a\n" {
        return false;
    }
    loop {
        let mut header = [0_u8; 8];
        if reader.read_exact(&mut header).is_err() {
            return false;
        }
        let len = u32::from_be_bytes(header[..4].try_into().unwrap()) as usize;
        let kind = &header[4..8];
        if kind == b"acTL" {
            let mut control = [0_u8; 8];
            return len == control.len() && reader.read_exact(&mut control).is_ok()
                && u32::from_be_bytes(control[..4].try_into().unwrap()) > 1;
        }
        if kind == b"IDAT" || kind == b"IEND"
            || !skip_bytes(reader, len.saturating_add(4))
        {
            return false;
        }
    }
}
fn webp_has_animation(reader: &mut dyn Read) -> bool {
    let mut header = [0_u8; 12];
    if reader.read_exact(&mut header).is_err() || &header[..4] != b"RIFF"
        || &header[8..] != b"WEBP"
    {
        return false;
    }
    let mut remaining = (u32::from_le_bytes(header[4..8].try_into().unwrap()) as usize)
        .saturating_sub(4);
    while remaining >= 8 {
        let mut chunk = [0_u8; 8];
        if reader.read_exact(&mut chunk).is_err() {
            return false;
        }
        let len = u32::from_le_bytes(chunk[4..8].try_into().unwrap()) as usize;
        let padded = len.saturating_add(len & 1);
        if &chunk[..4] == b"ANIM" || &chunk[..4] == b"ANMF" {
            return true;
        }
        if padded > remaining.saturating_sub(8) || !skip_bytes(reader, padded) {
            return false;
        }
        remaining -= 8 + padded;
    }
    false
}
