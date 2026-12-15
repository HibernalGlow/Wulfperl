//! AST-based extraction of Rossi's selected, framework-free upstream Rust items.
//! The selection manifest keeps Rossi-specific visibility and omission adapters
//! separate from the unchanged upstream function bodies.

use quote::ToTokens;
use serde_json::Value;
use std::path::{Path, PathBuf};
use syn::visit_mut::VisitMut;
use syn::{Item, Visibility};

struct CrateVisibility;
impl VisitMut for CrateVisibility {
    fn visit_visibility_mut(&mut self, visibility: &mut Visibility) {
        if matches!(visibility, Visibility::Restricted(r) if r.path.is_ident("crate")) {
            *visibility = Visibility::Public(Default::default());
        }
    }
}

fn key(item: &Item) -> Option<String> {
    Some(match item {
        Item::Fn(i) => format!("fn {}", i.sig.ident),
        Item::Enum(i) => format!("enum {}", i.ident),
        Item::Struct(i) => format!("struct {}", i.ident),
        Item::Const(i) => format!("const {}", i.ident),
        Item::Impl(i) => match &i.trait_ {
            Some((_, path, _)) => format!(
                "impl {} for {}",
                path.to_token_stream(),
                i.self_ty.to_token_stream()
            ),
            None => format!("impl {}", i.self_ty.to_token_stream()),
        },
        _ => return None,
    })
}

fn compact(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

fn listed(spec: &Value, field: &str, marker: &str) -> bool {
    spec[field]
        .as_array()
        .is_some_and(|items| items.iter().any(|v| v.as_str() == Some(marker)))
}

/// Select source items according to a Rossi source-map entry.
pub fn extract(source: &str, spec: &Value) -> Result<String, String> {
    let upstream = spec["upstream"].as_str().ok_or("缺少 upstream")?;
    let parsed = syn::parse_file(source).map_err(|e| format!("上游语法无法解析：{e}"))?;
    let mut selected = Vec::new();
    if spec["whole_file"].as_bool() == Some(true) {
        selected = parsed.items.clone();
        if let Some(omitted) = spec["omit_items"].as_array() {
            for marker in omitted {
                let marker = marker.as_str().ok_or("omit_items 必须为符号字符串")?;
                let before = selected.len();
                selected.retain(|i| !key(i).is_some_and(|k| compact(&k) == compact(marker)));
                if before != selected.len() + 1 {
                    return Err(format!("排除符号 {marker} 必须唯一"));
                }
            }
        }
        for item in &mut selected {
            CrateVisibility.visit_item_mut(item);
        }
    } else {
        for marker in spec["items"].as_array().ok_or("缺少 items")? {
            let marker = marker.as_str().ok_or("items 必须为字符串")?;
            let candidates: Vec<_> = parsed
                .items
                .iter()
                .filter(|i| key(i).is_some_and(|k| compact(&k) == compact(marker)))
                .collect();
            if candidates.len() != 1 {
                return Err(format!(
                    "{marker} 必须唯一，实际 {} 项；请复核上游接口变化",
                    candidates.len()
                ));
            }
            let mut item = candidates[0].clone();
            if listed(spec, "public", marker) {
                let vis = match &mut item {
                    Item::Fn(i) => &mut i.vis,
                    Item::Struct(i) => &mut i.vis,
                    Item::Enum(i) => &mut i.vis,
                    _ => return Err(format!("{marker} 不支持公开适配")),
                };
                *vis = Visibility::Public(Default::default());
            }
            if listed(spec, "fields_public", marker) {
                let Item::Struct(i) = &mut item else {
                    return Err("fields_public 只能用于 struct".into());
                };
                for field in &mut i.fields {
                    field.vis = Visibility::Public(Default::default());
                }
            }
            if let Some(omitted) = spec["omit_methods"][marker].as_array() {
                let Item::Impl(i) = &mut item else {
                    return Err("omit_methods 只能用于 impl".into());
                };
                for name in omitted {
                    let name = name.as_str().ok_or("方法名必须为字符串")?;
                    let before = i.items.len();
                    i.items
                        .retain(|m| !matches!(m, syn::ImplItem::Fn(f) if f.sig.ident == name));
                    if before == i.items.len() {
                        return Err(format!("未找到排除方法 {marker}::{name}"));
                    }
                }
            }
            selected.push(item);
        }
    }
    let file = syn::File {
        shebang: None,
        attrs: vec![],
        items: selected,
    };
    Ok(format!(
        "// Copyright (c) 2026 SANO Taku (Mikage Sawatari), MIT.\n// Generated from mImageViewer@{}; do not edit.\n{}",
        upstream,
        prettyplease::unparse(&file)
    ))
}

/// Extract every entry in a manifest from a checked-out upstream source tree.
pub fn extract_manifest(
    source_root: &Path,
    manifest: &[Value],
    output_dir: &Path,
) -> Result<Vec<PathBuf>, String> {
    std::fs::create_dir_all(output_dir).map_err(|e| e.to_string())?;
    let mut ids = std::collections::HashSet::new();
    let mut outputs = Vec::new();
    for spec in manifest {
        let id = spec["id"].as_str().ok_or("源码选择清单缺少 id")?;
        if !ids.insert(id.to_owned()) {
            return Err(format!("重复源码选择 id: {id}"));
        }
        let relative = spec["upstream"].as_str().ok_or("缺少 upstream")?;
        let path = source_root.join(relative);
        let source =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let generated = extract(&source, spec).map_err(|e| format!("{relative}: {e}"))?;
        let target = output_dir.join(format!("{id}.rs"));
        if std::fs::read_to_string(&target).ok().as_deref() != Some(&generated) {
            std::fs::write(&target, generated).map_err(|e| e.to_string())?;
        }
        outputs.push(target);
    }
    Ok(outputs)
}

/// Copy reviewed baseline snapshots into a consumer build's generated source directory.
pub fn copy_baseline_sources(output_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest: Vec<Value> =
        serde_json::from_str(include_str!("../manifest/rossi-upstream-sources.json"))
            .map_err(|e| e.to_string())?;
    let direct: Vec<Value> =
        serde_json::from_str(include_str!("../manifest/rossi-direct-sources.json"))
            .map_err(|e| e.to_string())?;
    std::fs::create_dir_all(output_dir).map_err(|e| e.to_string())?;
    let mut outputs = Vec::new();
    for entry in manifest {
        let id = entry["id"].as_str().ok_or("缺少选择项 id")?;
        outputs.push(copy_snapshot(
            &root.join("generated").join(format!("{id}.rs")),
            &output_dir.join(format!("{id}.rs")),
        )?);
    }
    for entry in direct {
        let id = entry["id"].as_str().ok_or("缺少直接源码 id")?;
        outputs.push(copy_snapshot(
            &root.join("direct").join(format!("{id}.rs")),
            &output_dir.join(format!("{id}.rs")),
        )?);
    }
    Ok(outputs)
}

fn copy_snapshot(source: &Path, destination: &Path) -> Result<PathBuf, String> {
    let bytes = std::fs::read(source).map_err(|e| format!("{}: {e}", source.display()))?;
    if bytes.is_empty() {
        return Err(format!("empty source snapshot: {}", source.display()));
    }
    std::fs::write(destination, bytes).map_err(|e| e.to_string())?;
    Ok(destination.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn selects_items_and_applies_only_declared_visibility_adapter() {
        let source = "pub(crate) fn helper() -> u8 { 7 }\nfn unused() {}";
        let spec =
            json!({"upstream":"src/sample.rs", "items":["fn helper"], "public":["fn helper"]});
        let generated = extract(source, &spec).unwrap();
        assert!(generated.contains("pub fn helper()"));
        assert!(!generated.contains("unused"));
    }

    #[test]
    fn ambiguous_and_missing_symbols_fail_closed() {
        let source = "fn chosen() {} fn chosen() {}";
        let spec = json!({"upstream":"src/sample.rs", "items":["fn chosen"]});
        assert!(extract(source, &spec).unwrap_err().contains("实际 2 项"));
    }

    #[test]
    fn omitted_methods_must_exist() {
        let source = "struct Sample; impl Sample { fn present(&self) {} }";
        let spec = json!({"upstream":"src/sample.rs", "items":["impl Sample"], "omit_methods":{"impl Sample":["missing"]}});
        assert!(
            extract(source, &spec)
                .unwrap_err()
                .contains("未找到排除方法")
        );
    }

    #[test]
    fn checked_in_manifest_matches_generated_baseline_sources() {
        let manifest: Vec<Value> =
            serde_json::from_str(include_str!("../manifest/rossi-upstream-sources.json")).unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut ids = std::collections::HashSet::new();
        assert_eq!(manifest.len(), 15);
        for spec in manifest {
            let id = spec["id"].as_str().unwrap().to_owned();
            assert!(ids.insert(id.clone()), "duplicate manifest id {id}");
            let generated =
                std::fs::read_to_string(root.join("generated").join(format!("{id}.rs")))
                    .unwrap_or_else(|e| panic!("missing baseline output for {id}: {e}"));
            assert!(generated.contains(spec["upstream"].as_str().unwrap()));
            syn::parse_file(&generated)
                .unwrap_or_else(|e| panic!("generated output {id} is invalid Rust: {e}"));
        }
    }

    #[test]
    fn baseline_snapshot_export_is_complete_and_independent() {
        let output = tempfile::tempdir().unwrap();
        let copied = copy_baseline_sources(output.path()).unwrap();
        assert_eq!(copied.len(), 17);
        for path in copied {
            assert!(path.is_file());
            assert!(!std::fs::read(path).unwrap().is_empty());
        }
    }
}
