// Copyright (c) 2026 SANO Taku (Mikage Sawatari), MIT.
// Generated from mImageViewer@src/same_name_folder_book.rs; do not edit.
pub const KEY: &str = "same_name_folder_book";
pub const LEGACY_KEY: &str = "skip_zip_if_folder_exists";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SameNameFolderBookPolicy {
    #[default]
    PreferBook,
    PreferFolder,
    ShowBoth,
}
/// The new key wins, including when malformed: never replace a future value
/// with the legacy bool. Missing keys remain missing for partial imports.
pub fn canonicalize(map: &mut Map<String, Value>) -> Result<(), String> {
    if let Some(value) = map.get(KEY) {
        serde_json::from_value::<SameNameFolderBookPolicy>(value.clone())
            .map_err(|error| format!("unknown variant for {KEY}: {error}"))?;
    } else if let Some(value) = map.get(LEGACY_KEY) {
        let old = value
            .as_bool()
            .ok_or_else(|| format!("invalid bool for {LEGACY_KEY}"))?;
        let policy = if old {
            SameNameFolderBookPolicy::PreferBook
        } else {
            SameNameFolderBookPolicy::ShowBoth
        };
        map.insert(
            KEY.into(),
            serde_json::to_value(policy).expect("policy is serializable"),
        );
    }
    map.remove(LEGACY_KEY);
    Ok(())
}
/// Callers supply actual candidate kinds after their existing eligibility
/// checks; extension-shaped directories therefore remain folders.
pub fn keep_mask<'a>(
    policy: SameNameFolderBookPolicy,
    candidates: impl IntoIterator<Item = (&'a Path, bool)>,
) -> Vec<bool> {
    let rows: Vec<_> = candidates
        .into_iter()
        .map(|(path, folder)| {
            let name = if folder { path.file_name() } else { path.file_stem() };
            (name.and_then(|name| name.to_str()).map(str::to_lowercase), folder)
        })
        .collect();
    let folders: HashSet<_> = rows
        .iter()
        .filter(|(_, folder)| *folder)
        .filter_map(|(name, _)| name.as_ref())
        .collect();
    let books: HashSet<_> = rows
        .iter()
        .filter(|(_, folder)| !*folder)
        .filter_map(|(name, _)| name.as_ref())
        .collect();
    rows.iter()
        .map(|(name, folder)| match (policy, name) {
            (SameNameFolderBookPolicy::PreferBook, Some(name)) if *folder => {
                !books.contains(name)
            }
            (SameNameFolderBookPolicy::PreferFolder, Some(name)) if !folder => {
                !folders.contains(name)
            }
            _ => true,
        })
        .collect()
}
