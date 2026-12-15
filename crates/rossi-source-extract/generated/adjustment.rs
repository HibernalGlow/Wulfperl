// Copyright (c) 2026 SANO Taku (Mikage Sawatari), MIT.
// Generated from mImageViewer@src/adjustment.rs; do not edit.
/// ヒストグラムサンプリングの最大ピクセル数。
const HISTOGRAM_SAMPLE_LIMIT: usize = 1_000_000;
/// 自動補正モード。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AutoMode {
    /// ヒストグラム 0.5%/99.5% パーセンタイルで黒点・白点を自動設定
    Auto,
    /// グレースケール + 紙色→白 + 黒強化 + S 字カーブ
    MangaCleanup,
}
/// ログ用の色調サマリ。`{:?}` は AI / カラー化 / ポストフィルタまで含んで長いので、
/// スコープ間の値の食い違いを追うのに要る色調 8 項目だけを 1 行に畳む。
pub fn color_log_summary(p: &AdjustParams) -> String {
    format!(
        "b={:.1} c={:.1} g={:.2} s={:.1} t={:.1} lv={}..{}/{:.2}", p.brightness, p
        .contrast, p.gamma, p.saturation, p.temperature, p.black_point, p.white_point, p
        .midtone
    )
}
/// levels + gamma + brightness/contrast を統合した u8 LUT を生成する。
pub fn build_u8_lut(params: &AdjustParams) -> [u8; 256] {
    let bp = params.black_point as f32;
    let range = (params.white_point as f32 - bp).max(1.0);
    let inv_midtone = 1.0 / params.midtone;
    let inv_gamma = 1.0 / params.gamma;
    let bc_factor = (259.0 * (params.contrast + 255.0))
        / (255.0 * (259.0 - params.contrast));
    let bright_add = params.brightness * 2.55;
    let needs_levels = params.black_point != 0 || params.white_point != 255
        || params.midtone != 1.0;
    let needs_gamma = (params.gamma - 1.0).abs() >= 0.001;
    let needs_bc = params.brightness != 0.0 || params.contrast != 0.0;
    let mut lut = [0u8; 256];
    for i in 0..256 {
        let mut v = i as f32;
        if needs_levels {
            v = ((v - bp) / range).clamp(0.0, 1.0).powf(inv_midtone) * 255.0;
        }
        if needs_gamma {
            v = (v / 255.0).clamp(0.0, 1.0).powf(inv_gamma) * 255.0;
        }
        if needs_bc {
            v = bc_factor * (v - 128.0) + 128.0 + bright_add;
        }
        lut[i] = v.clamp(0.0, 255.0) as u8;
    }
    lut
}
fn apply_brightness_contrast(buf: &mut [[f32; 3]], brightness: f32, contrast: f32) {
    if brightness == 0.0 && contrast == 0.0 {
        return;
    }
    let factor = (259.0 * (contrast + 255.0)) / (255.0 * (259.0 - contrast));
    let bright_add = brightness * 2.55;
    for px in buf.iter_mut() {
        for ch in px.iter_mut() {
            *ch = factor * (*ch - 128.0) + 128.0 + bright_add;
        }
    }
}
fn apply_saturation(buf: &mut [[f32; 3]], saturation: f32) {
    if saturation == 0.0 {
        return;
    }
    let factor = 1.0 + saturation / 100.0;
    for px in buf.iter_mut() {
        let [r, g, b] = *px;
        let (r01, g01, b01) = (r / 255.0, g / 255.0, b / 255.0);
        let max = r01.max(g01).max(b01);
        let min = r01.min(g01).min(b01);
        if (max - min).abs() < 1e-6 {
            continue;
        }
        let lum = (max + min) * 0.5;
        px[0] = (lum + (r01 - lum) * factor) * 255.0;
        px[1] = (lum + (g01 - lum) * factor) * 255.0;
        px[2] = (lum + (b01 - lum) * factor) * 255.0;
    }
}
fn apply_temperature(buf: &mut [[f32; 3]], temperature: f32) {
    if temperature == 0.0 {
        return;
    }
    let shift = temperature * 0.5;
    for px in buf.iter_mut() {
        px[0] += shift;
        px[2] -= shift;
    }
}
/// f32 パイプライン (色温度ありの場合に使用)。
pub fn apply_color_pipeline(buf: &mut Vec<[f32; 3]>, params: &AdjustParams) {
    let needs_levels = params.black_point != 0 || params.white_point != 255
        || params.midtone != 1.0;
    let needs_gamma = (params.gamma - 1.0).abs() >= 0.001;
    if needs_levels || needs_gamma {
        let bp = params.black_point as f32;
        let range = (params.white_point as f32 - bp).max(1.0);
        let inv_midtone = 1.0 / params.midtone;
        let inv_gamma = 1.0 / params.gamma;
        let mut lut = [0.0_f32; 256];
        for i in 0..256 {
            let mut v = i as f32;
            if needs_levels {
                v = ((v - bp) / range).clamp(0.0, 1.0).powf(inv_midtone) * 255.0;
            }
            if needs_gamma {
                v = (v / 255.0).clamp(0.0, 1.0).powf(inv_gamma) * 255.0;
            }
            lut[i] = v;
        }
        for px in buf.iter_mut() {
            for ch in px.iter_mut() {
                *ch = lut[(*ch).clamp(0.0, 255.0) as u8 as usize];
            }
        }
    }
    apply_brightness_contrast(buf, params.brightness, params.contrast);
    if params.saturation == -100.0 {
        for px in buf.iter_mut() {
            let lum = px[0] * 0.299 + px[1] * 0.587 + px[2] * 0.114;
            *px = [lum, lum, lum];
        }
    } else if params.saturation != 0.0 {
        apply_saturation(buf, params.saturation);
    }
    apply_temperature(buf, params.temperature);
}
