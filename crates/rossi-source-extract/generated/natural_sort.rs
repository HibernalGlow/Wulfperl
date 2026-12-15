// Copyright (c) 2026 SANO Taku (Mikage Sawatari), MIT.
// Generated from mImageViewer@src/ui_helpers.rs; do not edit.
/// 自然順ソート用のキーを返す。
/// ファイル名を「テキスト部分」と「数字部分」に分割し、
/// 数字部分は数値として比較するので 1 < 2 < 9 < 10 < 11 となる。
///
/// テキスト部分は記号・空白・句読点を除去して英数字 (ASCII letter / CJK 等を含む
/// `char::is_alphanumeric`) のみを残してから比較する。これにより
/// `foo#1.jpg` と `foo# 2.jpg` のように区切り記号や空白の有無が混在しても
/// 番号本体で比較される (空白の有無で `# 2` が `#10` の後ろに回るのを防ぐ)。
///
/// 全文字が記号で構成された区間は空文字列になるため、そのチャンクは破棄する
/// (`#1.jpg` と `1.jpg` の natural key を一致させ、最終順序は呼び出し側の
/// tiebreak (`SortOrder::compare`) に委ねる)。
pub fn natural_sort_key(name: &str) -> Vec<NaturalChunk> {
    let name_lower = name.to_lowercase();
    let mut chunks = Vec::new();
    let mut chars = name_lower.chars().peekable();
    while let Some(&c) = chars.peek() {
        if natural_digit_value(c).is_some() {
            let mut n = 0_u64;
            while let Some(digit) = chars.peek().and_then(|ch| natural_digit_value(*ch))
            {
                chars.next();
                n = n.saturating_mul(10).saturating_add(digit as u64);
            }
            chunks.push(NaturalChunk::Num(n));
        } else {
            let mut text = String::new();
            while let Some(&ch) = chars.peek() {
                if natural_digit_value(ch).is_some() {
                    break;
                }
                chars.next();
                if ch.is_alphanumeric() {
                    text.push(ch);
                }
            }
            if !text.is_empty() {
                chunks.push(NaturalChunk::Text(text));
            }
        }
    }
    chunks
}
fn natural_digit_value(ch: char) -> Option<u32> {
    if ch.is_ascii_digit() {
        return Some(ch as u32 - '0' as u32);
    }
    if ('\u{ff10}'..='\u{ff19}').contains(&ch) {
        return Some(ch as u32 - '\u{ff10}' as u32);
    }
    None
}
