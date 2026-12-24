//! Rossi / mImageViewer smart folder penetration, same-name folder/book
//! awareness, media/archive page collection, and Venire NSH Reader session
//! parameter builder.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use skwir_core::CancelToken;
use skwir_platform::archive;
use skwir_platform::inspection::limits::Bounds;

/// Maximum penetration recursion depth (matches Rossi / mImageViewer).
pub const MAX_PENETRATION_DEPTH: usize = 8;

/// Default penetration depth limit when enabled.
pub const DEFAULT_PENETRATION_DEPTH: usize = 8;

/// Archive extensions recognized by Rossi / mImageViewer + Skwir libarchive.
const ARCHIVE_EXTENSIONS: &[&str] = &["zip", "cbz", "rar", "cbr", "7z", "cb7", "lzh", "lha"];

/// Image extensions recognized as reader pages.
const IMAGE_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "gif", "avif", "jxl", "bmp", "heic", "heif", "tif", "tiff",
];

/// Video extensions recognized as media when evaluating penetration rules.
const VIDEO_EXTENSIONS: &[&str] = &["mp4", "mkv", "webm", "mov", "avi"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArchiveAction {
    /// Open archive directly in Rossi NSH Reader.
    OpenInReader,
    /// Browse archive contents virtually inside Skwir via `archive:`.
    BrowseVirtual,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PenetrationResult {
    /// Terminal readable source: either a leaf/mixed media directory or a single archive file.
    Terminal(PathBuf),
    /// Normal directory with multiple branches — enter normally.
    Branch(PathBuf),
    /// Empty directory — enter normally.
    Empty(PathBuf),
    /// Depth limit or symlink cycle hit — stop penetrating and enter normally.
    Blocked(PathBuf),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenDecision {
    /// Open the resolved directory or archive in Rossi Reader (optionally at a specific page).
    OpenInReader {
        source: PathBuf,
        initial_page_name: Option<String>,
        penetrated_from: Option<PathBuf>,
    },
    /// Browse an archive virtually using Skwir's `archive:` LocationProvider.
    BrowseArchive { archive_path: PathBuf },
    /// Navigate Skwir into a directory (e.g., force_enter or non-terminal branch).
    NavigateDir(PathBuf),
    /// Not a Rossi media/archive/penetrable target; let Skwir handle it normally.
    PassThrough,
}

#[derive(Clone, Debug)]
pub struct ReaderPage {
    pub id: String,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct ReaderBook {
    pub session_id: String,
    pub source_id: String,
    #[allow(dead_code)]
    pub source_path: PathBuf,
    pub title: String,
    pub pages: Vec<ReaderPage>,
    pub initial_page: usize,
    pub is_archive: bool,
}

pub fn extension_lower(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
}

pub fn is_archive_path(path: &Path) -> bool {
    extension_lower(path).is_some_and(|ext| ARCHIVE_EXTENSIONS.contains(&ext.as_str()))
}

pub fn is_image_path(path: &Path) -> bool {
    extension_lower(path).is_some_and(|ext| IMAGE_EXTENSIONS.contains(&ext.as_str()))
}

pub fn is_video_path(path: &Path) -> bool {
    extension_lower(path).is_some_and(|ext| VIDEO_EXTENSIONS.contains(&ext.as_str()))
}

pub fn is_media_path(path: &Path) -> bool {
    is_image_path(path) || is_video_path(path)
}

/// Rossi same-name folder/book stem normalization: returns true when a child
/// directory or archive shares the same base name (case-insensitive) as its
/// parent folder.
pub fn is_same_name_folder_book(parent_dir: &Path, child: &Path) -> bool {
    let Some(parent_name) = parent_dir.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    let child_stem = if child.is_dir() {
        child.file_name().and_then(|n| n.to_str())
    } else {
        child.file_stem().and_then(|n| n.to_str())
    };
    let Some(child_stem) = child_stem else {
        return false;
    };
    parent_name.trim().eq_ignore_ascii_case(child_stem.trim())
}

/// Natural filename comparison (e.g. `page2.jpg` < `page10.jpg`).
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let mut ai = a.chars().peekable();
    let mut bi = b.chars().peekable();

    loop {
        match (ai.peek(), bi.peek()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(&ac), Some(&bc)) if ac.is_ascii_digit() && bc.is_ascii_digit() => {
                let mut an = String::new();
                while let Some(&c) = ai.peek() {
                    if c.is_ascii_digit() {
                        an.push(c);
                        ai.next();
                    } else {
                        break;
                    }
                }
                let mut bn = String::new();
                while let Some(&c) = bi.peek() {
                    if c.is_ascii_digit() {
                        bn.push(c);
                        bi.next();
                    } else {
                        break;
                    }
                }
                let at = an.trim_start_matches('0');
                let bt = bn.trim_start_matches('0');
                let ord = at.len().cmp(&bt.len()).then_with(|| at.cmp(bt));
                if ord != Ordering::Equal {
                    return ord;
                }
                let len_ord = an.len().cmp(&bn.len());
                if len_ord != Ordering::Equal {
                    return len_ord;
                }
            }
            (Some(_), Some(_)) => {
                let ac = ai.next().unwrap().to_ascii_lowercase();
                let bc = bi.next().unwrap().to_ascii_lowercase();
                let ord = ac.cmp(&bc);
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

fn is_hidden_name(name: &str) -> bool {
    name.starts_with('.') || name.eq_ignore_ascii_case("thumbs.db") || name == "__MACOSX"
}

/// Evaluate Rossi / mImageViewer folder penetration starting at `dir`.
pub fn resolve_penetration(dir: &Path, max_depth: usize) -> PenetrationResult {
    let mut visited = HashSet::new();
    judge_penetration(dir, 0, max_depth.min(MAX_PENETRATION_DEPTH), &mut visited)
}

fn judge_penetration(
    dir: &Path,
    depth: usize,
    max_depth: usize,
    visited: &mut HashSet<PathBuf>,
) -> PenetrationResult {
    if depth > max_depth || depth >= MAX_PENETRATION_DEPTH {
        return PenetrationResult::Blocked(dir.to_path_buf());
    }
    let canonical = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    if !visited.insert(canonical) {
        return PenetrationResult::Blocked(dir.to_path_buf());
    }

    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return PenetrationResult::Blocked(dir.to_path_buf());
    };

    let mut dirs = Vec::new();
    let mut archives = Vec::new();
    let mut media = Vec::new();
    let mut other_count = 0usize;

    for entry in read_dir.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if is_hidden_name(&name_str) {
            continue;
        }
        let path = entry.path();
        let Ok(meta) = std::fs::metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            dirs.push(path);
        } else if meta.is_file() {
            if is_archive_path(&path) {
                archives.push(path);
            } else if is_media_path(&path) {
                media.push(path);
            } else {
                other_count += 1;
            }
        }
    }

    if dirs.is_empty() && archives.is_empty() && media.is_empty() && other_count == 0 {
        return PenetrationResult::Empty(dir.to_path_buf());
    }

    // Rule 1: Mixed media directory (subfolders + >= 2 media files) -> Terminal(dir)
    if !dirs.is_empty() && media.len() >= 2 {
        return PenetrationResult::Terminal(dir.to_path_buf());
    }

    // Rule 2: Single archive in directory (may coexist with cover image / metadata) -> Terminal(archive)
    if dirs.is_empty() && archives.len() == 1 {
        return PenetrationResult::Terminal(archives.remove(0));
    }

    // Rule 3: Leaf media directory (no subdirs, no archives, >= 1 media) -> Terminal(dir)
    if dirs.is_empty() && archives.is_empty() && !media.is_empty() {
        return PenetrationResult::Terminal(dir.to_path_buf());
    }

    // Rule 4: Single child directory and no archives -> unwrap recursively up to max_depth
    if dirs.len() == 1 && archives.is_empty() {
        if depth >= max_depth {
            return PenetrationResult::Blocked(dir.to_path_buf());
        }
        let child = dirs.remove(0);
        return judge_penetration(&child, depth + 1, max_depth, visited);
    }

    // Rule 5: Same-name folder/book preference when a single archive matches parent folder name
    if dirs.is_empty() && archives.len() > 1 {
        let same_named: Vec<PathBuf> = archives
            .iter()
            .filter(|a| is_same_name_folder_book(dir, a))
            .cloned()
            .collect();
        if same_named.len() == 1 {
            return PenetrationResult::Terminal(same_named.into_iter().next().unwrap());
        }
    }

    PenetrationResult::Branch(dir.to_path_buf())
}

/// Decide what happens when the user activates a filesystem path inside Skwir.
pub fn decide_filesystem_open(
    path: &Path,
    penetration_enabled: bool,
    archive_action: ArchiveAction,
    force_enter: bool,
) -> OpenDecision {
    let Ok(meta) = std::fs::metadata(path) else {
        return OpenDecision::PassThrough;
    };

    if meta.is_dir() {
        if force_enter || !penetration_enabled {
            return OpenDecision::NavigateDir(path.to_path_buf());
        }
        return match resolve_penetration(path, DEFAULT_PENETRATION_DEPTH) {
            PenetrationResult::Terminal(target) => {
                if is_archive_path(&target) && archive_action == ArchiveAction::BrowseVirtual {
                    OpenDecision::BrowseArchive {
                        archive_path: target,
                    }
                } else {
                    OpenDecision::OpenInReader {
                        source: target,
                        initial_page_name: None,
                        penetrated_from: Some(path.to_path_buf()),
                    }
                }
            }
            PenetrationResult::Branch(_)
            | PenetrationResult::Empty(_)
            | PenetrationResult::Blocked(_) => OpenDecision::NavigateDir(path.to_path_buf()),
        };
    }

    if meta.is_file() {
        if is_archive_path(path) {
            if force_enter || archive_action == ArchiveAction::BrowseVirtual {
                return OpenDecision::BrowseArchive {
                    archive_path: path.to_path_buf(),
                };
            }
            return OpenDecision::OpenInReader {
                source: path.to_path_buf(),
                initial_page_name: None,
                penetrated_from: None,
            };
        }
        if is_image_path(path) {
            if let Some(parent) = path.parent() {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned());
                return OpenDecision::OpenInReader {
                    source: parent.to_path_buf(),
                    initial_page_name: name,
                    penetrated_from: None,
                };
            }
        }
    }

    OpenDecision::PassThrough
}

/// Collect readable image pages from a directory or archive file.
pub fn collect_reader_book(
    source_path: &Path,
    initial_page_name: Option<&str>,
) -> Result<ReaderBook> {
    let meta = std::fs::metadata(source_path)
        .with_context(|| format!("cannot stat reader source {}", source_path.display()))?;

    let title = source_path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| source_path.display().to_string());

    let (pages, is_archive) = if meta.is_dir() {
        let mut names = Vec::new();
        for entry in std::fs::read_dir(source_path)
            .with_context(|| format!("cannot read directory {}", source_path.display()))?
            .flatten()
        {
            let p = entry.path();
            if p.is_file() && is_image_path(&p) {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !is_hidden_name(&name) {
                    names.push((name, p));
                }
            }
        }
        names.sort_by(|a, b| natural_cmp(&a.0, &b.0));
        let pages: Vec<ReaderPage> = names
            .into_iter()
            .map(|(name, p)| ReaderPage {
                id: p.display().to_string(),
                label: name,
            })
            .collect();
        (pages, false)
    } else if is_archive_path(source_path) {
        let cancel = CancelToken::new();
        let listing = archive::list_within(source_path, Bounds::WHOLE, &cancel)
            .with_context(|| format!("failed to list archive {}", source_path.display()))?;
        let mut names: Vec<String> = listing
            .members
            .iter()
            .filter(|m| m.regular && !m.directory)
            .filter_map(|m| {
                let trimmed = m.name.trim_start_matches("./").trim_start_matches('/');
                if trimmed.is_empty()
                    || trimmed.split('/').any(is_hidden_name)
                    || !is_image_path(Path::new(trimmed))
                {
                    return None;
                }
                Some(trimmed.to_string())
            })
            .collect();
        names.sort_by(|a, b| natural_cmp(a, b));
        let pages: Vec<ReaderPage> = names
            .into_iter()
            .map(|rel| ReaderPage {
                id: format!("archive:{}!/{}", source_path.display(), rel),
                label: rel,
            })
            .collect();
        (pages, true)
    } else {
        bail!("unsupported reader source: {}", source_path.display());
    };

    if pages.is_empty() {
        bail!("no readable image pages found in {}", source_path.display());
    }

    let initial_page = initial_page_name
        .and_then(|target| {
            let clean = target.trim_start_matches("./").trim_start_matches('/');
            pages.iter().position(|p| {
                p.label == clean
                    || Path::new(&p.label)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n == clean)
            })
        })
        .unwrap_or(0);

    let source_id = source_path.display().to_string();
    let session_id = format!(
        "rossi-skwir-{:x}",
        fnv1a64(source_id.as_bytes()) ^ (pages.len() as u64)
    );

    Ok(ReaderBook {
        session_id,
        source_id,
        source_path: source_path.to_path_buf(),
        title,
        pages,
        initial_page,
        is_archive,
    })
}

/// Build the Venire NSH `bundle.nshc` input payload that satisfies
/// `compatibleReader()` (`capabilities: ["reader.canvas"]`).
pub fn build_venire_reader_params(book: &ReaderBook) -> Value {
    let pages: Vec<Value> = book
        .pages
        .iter()
        .map(|p| {
            json!({
                "id": p.id,
                "label": p.label,
            })
        })
        .collect();

    json!({
        "protocolVersion": 1,
        "capabilities": ["reader.canvas"],
        "theme": {
            "pack": "material_3_expressive",
            "surface": "#121316",
            "ink": "#ECEFF4",
            "container": "#1E2025",
            "accent": "#4C8DF6",
            "radius": 14,
            "scale": 1.0,
            "locale": "zh-CN",
            "rtl": false,
            "title": book.title,
            "cancel": "Back",
            "revision": 1
        },
        "reader": {
            "sessionId": book.session_id,
            "sourceId": book.source_id,
            "title": book.title,
            "pages": pages,
            "initialPage": book.initial_page,
            "preferences": {
                "mode": "ltr",
                "fit": "contain",
                "doublePageCoverSingle": true,
                "showPageNumber": true,
                "keepScreenOn": false
            }
        }
    })
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("rossi_penetration_{tag}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn penetrates_single_subfolder_chain_to_leaf_media() {
        let root = make_temp_dir("chain");
        let leaf = root.join("artist").join("vol1");
        fs::create_dir_all(&leaf).unwrap();
        fs::write(leaf.join("001.jpg"), b"fake").unwrap();
        fs::write(leaf.join("002.jpg"), b"fake").unwrap();

        assert_eq!(
            resolve_penetration(&root, DEFAULT_PENETRATION_DEPTH),
            PenetrationResult::Terminal(leaf.clone())
        );

        let decision = decide_filesystem_open(&root, true, ArchiveAction::OpenInReader, false);
        assert_eq!(
            decision,
            OpenDecision::OpenInReader {
                source: leaf,
                initial_page_name: None,
                penetrated_from: Some(root.clone()),
            }
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn penetrates_single_archive_with_cover_image() {
        let root = make_temp_dir("single_zip");
        let book_zip = root.join("chapter.cbz");
        fs::write(&book_zip, b"not-a-real-zip").unwrap();
        fs::write(root.join("cover.jpg"), b"cover").unwrap();

        assert_eq!(
            resolve_penetration(&root, DEFAULT_PENETRATION_DEPTH),
            PenetrationResult::Terminal(book_zip.clone())
        );

        let browse = decide_filesystem_open(&root, true, ArchiveAction::BrowseVirtual, false);
        assert_eq!(browse, OpenDecision::BrowseArchive { archive_path: book_zip });

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn mixed_media_dir_with_two_images_is_terminal() {
        let root = make_temp_dir("mixed");
        fs::create_dir_all(root.join("extras")).unwrap();
        fs::write(root.join("p1.png"), b"1").unwrap();
        fs::write(root.join("p2.png"), b"2").unwrap();

        assert_eq!(
            resolve_penetration(&root, DEFAULT_PENETRATION_DEPTH),
            PenetrationResult::Terminal(root.clone())
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn force_enter_bypasses_penetration_and_enters_archive() {
        let root = make_temp_dir("force");
        let leaf = root.join("only");
        fs::create_dir_all(&leaf).unwrap();
        fs::write(leaf.join("01.webp"), b"1").unwrap();

        assert_eq!(
            decide_filesystem_open(&root, true, ArchiveAction::OpenInReader, true),
            OpenDecision::NavigateDir(root.clone())
        );

        let zip = root.join("book.zip");
        fs::write(&zip, b"zip").unwrap();
        assert_eq!(
            decide_filesystem_open(&zip, true, ArchiveAction::OpenInReader, true),
            OpenDecision::BrowseArchive { archive_path: zip }
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn natural_sort_and_compatible_reader_payload() {
        let root = make_temp_dir("book");
        fs::write(root.join("page10.jpg"), b"a").unwrap();
        fs::write(root.join("page2.jpg"), b"b").unwrap();
        fs::write(root.join("page1.jpg"), b"c").unwrap();

        let book = collect_reader_book(&root, Some("page2.jpg")).unwrap();
        assert_eq!(book.pages.len(), 3);
        assert_eq!(book.pages[0].label, "page1.jpg");
        assert_eq!(book.pages[1].label, "page2.jpg");
        assert_eq!(book.pages[2].label, "page10.jpg");
        assert_eq!(book.initial_page, 1);

        let params = build_venire_reader_params(&book);
        assert_eq!(params["protocolVersion"], 1);
        assert_eq!(params["capabilities"][0], "reader.canvas");
        assert_eq!(params["reader"]["initialPage"], 1);
        assert_eq!(params["reader"]["pages"].as_array().unwrap().len(), 3);

        let _ = fs::remove_dir_all(&root);
    }
}
