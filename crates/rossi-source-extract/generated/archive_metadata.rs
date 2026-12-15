// Copyright (c) 2026 SANO Taku (Mikage Sawatari), MIT.
// Generated from mImageViewer@src/archive_converter.rs; do not edit.
/// 変換対応アーカイブ形式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveFormat {
    Rar,
    SevenZ,
    Lzh,
    /// ZIP/CBZ。通常はそのまま開くので `from_extension` には含めない (クリックで
    /// 変換ダイアログに誘導しない)。**入れ子に非 ZIP アーカイブを含む ZIP** を列挙時に
    /// 検出したときだけ、この形式で変換経路に乗せる (v1.3.0)。
    Zip,
}
impl ArchiveFormat {
    /// 通常フォルダで変換対象として扱う非 ZIP アーカイブ形式。
    ///
    /// UI で対応形式名を列挙するときもこの一覧を使い、形式追加時に表示だけが古くなるのを防ぐ。
    pub const CONVERTIBLE: [Self; 3] = [Self::Rar, Self::SevenZ, Self::Lzh];
    /// 拡張子から「クリック時に変換ダイアログへ誘導する」形式を判定する。
    /// 大文字小文字無視。対応外なら None。**ZIP/CBZ は含めない** (通常はネイティブの
    /// ZIP 閲覧経路で開くため。`GridItem::ConvertibleArchive` の分類にも使われるので、
    /// ここに zip を足すと ZIP がすべて変換扱いになってしまう)。
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_ascii_lowercase().as_str() {
            "rar" | "cbr" => Some(Self::Rar),
            "7z" | "cb7" => Some(Self::SevenZ),
            "lzh" | "lha" => Some(Self::Lzh),
            _ => None,
        }
    }
    /// 拡張子から「入れ子アーカイブとして再帰展開する」形式を判定する (ZIP/CBZ を含む)。
    pub fn nested_from_extension(ext: &str) -> Option<Self> {
        match ext.to_ascii_lowercase().as_str() {
            "zip" | "cbz" => Some(Self::Zip),
            other => Self::from_extension(other),
        }
    }
    /// 形式のラベル (バッジ / ダイアログ表示用)。
    pub fn label(self) -> &'static str {
        match self {
            Self::Rar => "RAR",
            Self::SevenZ => "7z",
            Self::Lzh => "LZH",
            Self::Zip => "ZIP",
        }
    }
    /// 変換対象形式の表示名を、設定画面と同じ区切りで返す。
    pub fn convertible_labels() -> String {
        Self::CONVERTIBLE
            .iter()
            .map(|format| format.label())
            .collect::<Vec<_>>()
            .join(" / ")
    }
}
/// `path` が分割 RAR の先頭パート以外に見えるかを、ファイル名規則だけで判定する。
///
/// `unrar` の命名規則は通常の `Vol.2.rar` などにも一致するため、この結果を一覧除外や
/// 読込先変更の確定判定に使ってはならない。worker で RAR header の `volume_info()` を
/// 確認すべき候補を絞る用途にだけ使う。`.cbr` は単体 RAR として扱う。
pub fn looks_like_non_first_rar_part(path: &Path) -> bool {
    if !path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("rar"))
    {
        return false;
    }
    let archive = unrar::Archive::new(path);
    archive.is_multipart() && !path_eq(path, &archive.first_part())
}
