// Copyright (c) 2026 SANO Taku (Mikage Sawatari), MIT.
// Generated from mImageViewer@src/ai/upscale.rs; do not edit.
/// AI 処理対象サイズの上限 (長辺 / 短辺で指定)。
///
/// 「長辺 < `long_edge_px` かつ 短辺 < `short_edge_px`」の画像のみ AI 処理対象。
/// 旧来の単一しきい値 `N` (`width < N && height < N`) は `N x N` と等価
/// (`max(w,h) < N` と同値) なので、`square(N)` で読み替えられる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AiProcessSizeLimit {
    pub long_edge_px: u32,
    pub short_edge_px: u32,
}
impl AiProcessSizeLimit {
    /// 旧単一しきい値 `N` を `N x N` として読み替える。
    pub fn square(px: u32) -> Self {
        Self {
            long_edge_px: px,
            short_edge_px: px,
        }
    }
    /// UI 表示用の「長辺 x 短辺」ラベル (例: `4096 x 2048`)。
    pub fn label(&self) -> String {
        format!("{} x {}", self.long_edge_px, self.short_edge_px)
    }
}
/// 画像の長辺・短辺がどちらもサイズ上限未満か (上限以上ならスキップ)。
/// 縦横どちら向きでも同じ判定になるよう、画像側も上限側も長辺/短辺へ正規化して比べる。
pub fn should_process_rect(width: u32, height: u32, limit: AiProcessSizeLimit) -> bool {
    let long = width.max(height);
    let short = width.min(height);
    let limit_long = limit.long_edge_px.max(limit.short_edge_px);
    let limit_short = limit.long_edge_px.min(limit.short_edge_px);
    long < limit_long && short < limit_short
}
