// Copyright (c) 2026 SANO Taku (Mikage Sawatari), MIT.
// Generated from mImageViewer@src/archive_converter.rs; do not edit.
/// 既に書き込んだ正規化名と衝突したら拡張子の前に " (N)" を挿入して一意化する。
/// normalize_entry_name は `\`→`/`・先頭 `/` 除去を行うため、元が異なる 2 エントリが同名に
/// なり得る。同名で複数 start_file すると read 時 by_name が 1 つしか返せず片方が不可視に
/// なるので、両方を個別に名前解決できるようにする (v1.0.0 データ整合性レビュー DI-5)。
pub fn dedup_entry_name(
    name: String,
    seen: &mut std::collections::HashSet<String>,
) -> String {
    if seen.insert(name.clone()) {
        return name;
    }
    let (stem, ext) = match name.rfind('.') {
        Some(i) => (&name[..i], &name[i..]),
        None => (name.as_str(), ""),
    };
    let mut n = 2;
    loop {
        let candidate = format!("{stem} ({n}){ext}");
        if seen.insert(candidate.clone()) {
            return candidate;
        }
        n += 1;
    }
}
