//! Isolated `.freya` configuration overlay and manual reverse sync for embedded Skwir.
//!
//! Layout under `~/.freya` (or `$FREYA_HOME`):
//! - `~/.freya/projects/skwir/settings.toml` — Venire/embedded override settings (read-write)
//! - `~/.freya/projects/skwir/data.toml`     — Venire/embedded user data overrides (read-write)
//! - `~/.freya/projects/skwir/state.toml`    — Embedded window state (isolated, never synced)
//! - `~/.freya/cache/skwir/`                 — Embedded cache root
//!
//! Native Skwir files (`~/Library/Application Support/skwir/{settings,data}.toml` on macOS)
//! are mounted as a **read-only base layer** behind the `.freya` overlay so shared preferences
//! are inherited automatically while edits made inside Venire stay isolated in `.freya`.
//! Reverse synchronization into the native Skwir directory happens ONLY when explicitly
//! triggered by the user via [`sync_to_native`].

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::{Value as JsonValue, json};
use skwir_core::app::AppConfig;
use skwir_core::settings::Settings;

pub struct SkwirConfigPaths {
    pub freya_dir: PathBuf,
    pub freya_settings: PathBuf,
    pub freya_data: PathBuf,
    pub freya_state: PathBuf,
    pub freya_cache: PathBuf,
    pub native_dir: PathBuf,
    pub native_settings: PathBuf,
    pub native_data: Option<PathBuf>,
}

fn freya_root() -> PathBuf {
    if let Some(custom) = std::env::var_os("FREYA_HOME")
        && !custom.is_empty()
    {
        return PathBuf::from(custom);
    }
    std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join(".freya"))
        .unwrap_or_else(|| std::env::temp_dir().join(".freya"))
}

pub fn resolve_paths() -> SkwirConfigPaths {
    let root = freya_root();
    let freya_dir = root.join("projects").join("skwir");
    let freya_cache = root.join("cache").join("skwir");

    let native_settings = Settings::default_path();
    let native_dir = native_settings
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| std::env::temp_dir().join("skwir"));
    let native_data = Settings::default_data_path();

    SkwirConfigPaths {
        freya_settings: freya_dir.join("settings.toml"),
        freya_data: freya_dir.join("data.toml"),
        freya_state: freya_dir.join("state.toml"),
        freya_dir,
        freya_cache,
        native_dir,
        native_settings,
        native_data,
    }
}

/// Build an [`AppConfig`] that reads native Skwir config/data as a read-only base
/// layer and persists all embedded edits strictly into `~/.freya/projects/skwir/`.
pub fn embedded_app_config() -> AppConfig {
    let paths = resolve_paths();
    let _ = fs::create_dir_all(&paths.freya_dir);
    let _ = fs::create_dir_all(&paths.freya_cache);

    AppConfig {
        cache_root: paths.freya_cache,
        settings_path: Some(paths.freya_settings),
        state_path: Some(paths.freya_state),
        data_path: Some(paths.freya_data),
        base_settings_path: Some(paths.native_settings),
        base_data_path: paths.native_data,
        ..AppConfig::default()
    }
}

fn read_toml_table(path: &Path) -> Result<toml::Table> {
    match fs::read_to_string(path) {
        Ok(text) => text
            .parse::<toml::Table>()
            .with_context(|| format!("invalid TOML in {}", path.display())),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(toml::Table::new()),
        Err(err) => Err(err).with_context(|| format!("failed reading {}", path.display())),
    }
}

fn collect_leaf_keys(prefix: &str, table: &toml::Table, out: &mut Vec<String>) {
    for (k, v) in table {
        let key = if prefix.is_empty() {
            k.clone()
        } else {
            format!("{prefix}.{k}")
        };
        if let Some(sub) = v.as_table() {
            collect_leaf_keys(&key, sub, out);
        } else {
            out.push(key);
        }
    }
}

fn deep_merge_tables(target: &mut toml::Table, overlay: toml::Table) -> usize {
    let mut merged = 0;
    for (k, v) in overlay {
        match (target.get_mut(&k), v) {
            (Some(toml::Value::Table(existing)), toml::Value::Table(incoming)) => {
                merged += deep_merge_tables(existing, incoming);
            }
            (_, incoming) => {
                let count = match &incoming {
                    toml::Value::Table(sub) => {
                        let mut keys = Vec::new();
                        collect_leaf_keys("", sub, &mut keys);
                        keys.len().max(1)
                    }
                    _ => 1,
                };
                target.insert(k, incoming);
                merged += count;
            }
        }
    }
    merged
}

fn write_toml_atomic(path: &Path, table: &toml::Table) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed creating {}", parent.display()))?;
    }
    let rendered = toml::to_string_pretty(table)
        .with_context(|| format!("failed serializing TOML for {}", path.display()))?;
    let tmp = path.with_extension("toml.freya-tmp");
    fs::write(&tmp, rendered.as_bytes())
        .with_context(|| format!("failed writing {}", tmp.display()))?;
    fs::rename(&tmp, path)
        .with_context(|| format!("failed replacing {}", path.display()))?;
    Ok(())
}

/// Inspect the current `.freya` overlay vs. native Skwir directories for UI display.
pub fn config_status_json() -> JsonValue {
    let paths = resolve_paths();
    let mut settings_keys = Vec::new();
    if let Ok(table) = read_toml_table(&paths.freya_settings) {
        collect_leaf_keys("", &table, &mut settings_keys);
    }
    let mut data_keys = Vec::new();
    if let Ok(table) = read_toml_table(&paths.freya_data) {
        collect_leaf_keys("", &table, &mut data_keys);
    }
    let native_settings_exists = paths.native_settings.exists();
    let native_data_exists = paths.native_data.as_ref().is_some_and(|p| p.exists());

    json!({
        "freyaDir": paths.freya_dir.to_string_lossy(),
        "nativeDir": paths.native_dir.to_string_lossy(),
        "settingsOverrideCount": settings_keys.len(),
        "dataOverrideCount": data_keys.len(),
        "settingsOverrides": settings_keys,
        "dataOverrides": data_keys,
        "nativeSettingsExists": native_settings_exists,
        "nativeDataExists": native_data_exists,
    })
}

/// Manually merge selected `.freya/projects/skwir/` overlay files into native Skwir's
/// configuration directory without touching unrequested keys.
pub fn sync_to_native(include_settings: bool, include_data: bool) -> Result<JsonValue> {
    let paths = resolve_paths();
    let mut synced_settings_keys = 0usize;
    let mut synced_data_keys = 0usize;

    if include_settings {
        let overlay = read_toml_table(&paths.freya_settings)?;
        if !overlay.is_empty() {
            let mut native = read_toml_table(&paths.native_settings)?;
            synced_settings_keys = deep_merge_tables(&mut native, overlay);
            write_toml_atomic(&paths.native_settings, &native)?;
        }
    }

    if include_data && let Some(native_data_path) = &paths.native_data {
        let overlay = read_toml_table(&paths.freya_data)?;
        if !overlay.is_empty() {
            let mut native = read_toml_table(native_data_path)?;
            synced_data_keys = deep_merge_tables(&mut native, overlay);
            write_toml_atomic(native_data_path, &native)?;
        }
    }

    Ok(json!({
        "ok": true,
        "syncedSettingsKeys": synced_settings_keys,
        "syncedDataKeys": synced_data_keys,
        "freyaDir": paths.freya_dir.to_string_lossy(),
        "nativeDir": paths.native_dir.to_string_lossy(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("freya-skwir-test-{tag}-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn layered_settings_reads_native_base_and_isolates_freya_writes() {
        let dir = unique_temp_dir("layered");
        let native_settings = dir.join("native/settings.toml");
        let native_data = dir.join("native/data.toml");
        let freya_settings = dir.join("freya/settings.toml");
        let freya_data = dir.join("freya/data.toml");

        fs::create_dir_all(native_settings.parent().unwrap()).unwrap();
        fs::create_dir_all(freya_settings.parent().unwrap()).unwrap();

        fs::write(
            &native_settings,
            "[ui]\ntheme = \"dark\"\nfont_size = 14\n[behavior]\nshow_hidden = true\n",
        )
        .unwrap();
        fs::write(&native_data, "[bookmarks]\nhome = \"/Users/test\"\n").unwrap();

        let settings = Settings::load(freya_settings.clone())
            .with_data(freya_data.clone())
            .with_base(Some(native_settings.clone()), Some(native_data.clone()));

        // Base values are readable even when .freya overlay is empty.
        assert_eq!(settings.get::<String>("ui.theme").as_deref(), Some("dark"));
        assert_eq!(settings.get::<i64>("ui.font_size"), Some(14));
        assert_eq!(settings.get::<bool>("behavior.show_hidden"), Some(true));
        assert_eq!(
            settings.get::<String>("bookmarks.home").as_deref(),
            Some("/Users/test")
        );

        // Editing in Venire writes ONLY to .freya overlay; native remains untouched.
        settings.set("ui.font_size", toml::Value::Integer(18));
        settings.save().unwrap();

        assert_eq!(settings.get::<i64>("ui.font_size"), Some(18));
        assert_eq!(settings.get::<String>("ui.theme").as_deref(), Some("dark"));

        let native_after = fs::read_to_string(&native_settings).unwrap();
        assert!(native_after.contains("font_size = 14"));
        assert!(!native_after.contains("18"));

        let freya_after = read_toml_table(&freya_settings).unwrap();
        let mut freya_keys = Vec::new();
        collect_leaf_keys("", &freya_after, &mut freya_keys);
        assert_eq!(freya_keys, vec!["ui.font_size".to_string()]);

        // Deep-merging .freya overlay back into native preserves untouched native keys.
        let mut native_tbl = read_toml_table(&native_settings).unwrap();
        let merged = deep_merge_tables(&mut native_tbl, freya_after);
        assert_eq!(merged, 1);
        write_toml_atomic(&native_settings, &native_tbl).unwrap();

        let merged_tbl = read_toml_table(&native_settings).unwrap();
        let ui = merged_tbl.get("ui").unwrap().as_table().unwrap();
        assert_eq!(ui.get("font_size").unwrap().as_integer(), Some(18));
        assert_eq!(ui.get("theme").unwrap().as_str(), Some("dark"));
        assert_eq!(
            merged_tbl
                .get("behavior")
                .unwrap()
                .as_table()
                .unwrap()
                .get("show_hidden")
                .unwrap()
                .as_bool(),
            Some(true)
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
