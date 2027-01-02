//! Co-window host proving full desktop Skwir (`skwir-ui::embed`) and NSH
//! (`nsh-platform-gpui`) running together inside a single `gpui::Window` on
//! the exact same vendored `gpui` crate, with Rossi / mImageViewer folder
//! penetration, virtual `archive:` browsing, and direct Rossi NSH Reader
//! handoff.
//!
//! Usage:
//!   skwir-nsh-host [--bundle <path/to/bundle.nshc|bundle.js>] [--path <dir>] [--mode inline|split|skwir|reader]

mod archive_provider;
mod rossi_penetration;

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use anyhow::{Context as _, Result};
use gpui::{
    AnyElement, App, AppContext as _, Bounds, Context, Entity, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, WindowBounds, WindowOptions, div, px, rgb, size,
};
use nsh_platform_gpui::{
    App as NshApp, AppOptions, AppView, AssetBase, Bundle, ComponentContext, Components,
    NativeComponent,
};
use serde_json::{Map as JsonMap, Value as JsonValue, json};
use skwir_core::app::AppConfig;
use skwir_core::command::Invocation;
use skwir_core::registry::MenuItem;
use skwir_core::words::Words;
use skwir_core::{App as SkwirApp, Location};
use skwir_ui::embed::{
    EmbeddedHandle, EmbeddedOptions, OpenEntryKind, OpenEntryOutcome, mount_embedded_shell,
};

use crate::archive_provider::{
    ArchiveLocationProvider, location_for_archive, parse_archive_location,
};
use crate::rossi_penetration::{
    ArchiveAction, OpenDecision, ReaderBook, build_venire_reader_params, collect_reader_book,
    decide_filesystem_open, is_archive_path, is_image_path,
};

const DEFAULT_VENIRE_BUNDLE: &str =
    "/Users/glow/Base/Code/Freya/Venire/build/nsh/assets/nsh/bundle.nshc";

/// Minimal NSH JS host that mounts the live embedded Skwir shell directly inside
/// NSH's own layout tree via the registered `"skwir.workspace"` NativeComponent,
/// acting as the drop-in Rossi Picker replacement.
const INLINE_SKWIR_PICKER_JS: &str = r##"
import { append, element, prop, text } from "nsh:rt";
import { mount } from "nsh";

mount(() => {
  const root = element("view");
  prop(root, "style", {
    flex: 1,
    flexDirection: "column",
    backgroundColor: "#141417",
    padding: 8,
    gap: 6,
  });

  const bar = element("view");
  prop(bar, "style", {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
    backgroundColor: "#232329",
    borderRadius: 8,
    paddingHorizontal: 12,
    paddingVertical: 6,
  });

  const label = element("text");
  prop(label, "style", { color: "#f4f4f5", fontSize: 12 });
  append(
    label,
    text("Rossi Picker (NSH)  ->  <Native component=\"skwir.workspace\" />  ·  Option+双击强制进入")
  );
  append(bar, label);

  const nativeHost = element("native");
  prop(nativeHost, "component", "skwir.workspace");
  prop(nativeHost, "style", {
    flex: 1,
    borderRadius: 8,
    overflow: "hidden",
  });

  append(root, bar);
  append(root, nativeHost);
  return root;
});
"##;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HostMode {
    InlineNative,
    Reader,
    Split,
    SkwirOnly,
}

impl HostMode {
    fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "inline" | "native" | "embedded" | "picker" => Some(Self::InlineNative),
            "reader" | "nsh" | "nsh-only" => Some(Self::Reader),
            "split" => Some(Self::Split),
            "skwir" | "skwir-only" => Some(Self::SkwirOnly),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::InlineNative => "Rossi Picker (Skwir)",
            Self::Reader => "Rossi Reader",
            Self::Split => "Split (NSH + Skwir)",
            Self::SkwirOnly => "Skwir Full",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CliArgs {
    bundle: Option<PathBuf>,
    path: Option<PathBuf>,
    mode: HostMode,
    smoke_headless: bool,
}

fn parse_cli_args<I, S>(args: I) -> CliArgs
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut bundle = None;
    let mut path = None;
    let mut mode = HostMode::InlineNative;
    let mut smoke_headless = false;
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_ref() {
            "--bundle" | "-b" => {
                if let Some(v) = iter.next() {
                    bundle = Some(PathBuf::from(v.as_ref()));
                }
            }
            "--path" | "-p" => {
                if let Some(v) = iter.next() {
                    path = Some(PathBuf::from(v.as_ref()));
                }
            }
            "--mode" | "-m" => {
                if let Some(v) = iter.next()
                    && let Some(parsed) = HostMode::parse(v.as_ref())
                {
                    mode = parsed;
                }
            }
            "--smoke-headless" => {
                smoke_headless = true;
            }
            other if !other.starts_with('-') && path.is_none() => {
                path = Some(PathBuf::from(other));
            }
            _ => {}
        }
    }
    CliArgs {
        bundle,
        path,
        mode,
        smoke_headless,
    }
}

fn resolve_skwir_location(app: &SkwirApp, raw: &str) -> Location {
    let parsed = Location::parse(raw);
    if !parsed.is_path() && app.provider(&parsed.scheme).is_some() {
        return parsed;
    }
    let path = PathBuf::from(raw);
    let abs = std::path::absolute(&path).unwrap_or(path);
    Location::from_path(abs)
}

fn load_nsh_bundle(path: &Path) -> Result<(Bundle, Option<AssetBase>)> {
    let asset_base = path
        .parent()
        .map(|dir| AssetBase::Directory(dir.to_path_buf()));
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if ext == "nshc" {
        let bytes = std::fs::read(path)
            .with_context(|| format!("failed to read NSH bytecode bundle {}", path.display()))?;
        // SAFETY: `.nshc` bytecode is produced by the local NSH bundler for this host.
        let mut bundle = unsafe { Bundle::bytecode(bytes) };
        if let Some(cap_path) = path.parent().map(|d| d.join("capabilities.json"))
            && cap_path.exists()
        {
            let cap_json = std::fs::read_to_string(&cap_path).with_context(|| {
                format!("failed to read NSH capabilities {}", cap_path.display())
            })?;
            bundle = bundle
                .with_capabilities_json(Some(&cap_json))
                .map_err(|e| anyhow::anyhow!("invalid capabilities.json: {e}"))?;
        }
        Ok((bundle, asset_base))
    } else {
        let bundle = Bundle::read(path)
            .with_context(|| format!("failed to read NSH bundle {}", path.display()))?;
        Ok((bundle, asset_base))
    }
}

fn format_bytes(len: u64) -> String {
    if len >= 1024 * 1024 {
        format!("{:.1} MB", len as f64 / (1024.0 * 1024.0))
    } else if len >= 1024 {
        format!("{:.1} KB", len as f64 / 1024.0)
    } else {
        format!("{len} B")
    }
}

/// Build valid protocolVersion=1 `host.params` for Venire's Rossi NSH panel
/// (`bundle.nshc`) in split mode.
fn build_venire_panel_params(dir: &Path) -> JsonMap<String, JsonValue> {
    let folder_name = dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Workspace")
        .to_string();

    let mut items = Vec::new();
    if let Ok(read_dir) = std::fs::read_dir(dir) {
        let mut entries: Vec<_> = read_dir.filter_map(std::result::Result::ok).collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries.into_iter().take(64) {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let meta = entry.metadata().ok();
            let size_label = match meta {
                Some(m) if m.is_dir() => "Folder".to_string(),
                Some(m) => format_bytes(m.len()),
                None => String::new(),
            };
            items.push(json!({
                "id": path.to_string_lossy(),
                "name": name,
                "location": folder_name,
                "sizeLabel": size_label,
            }));
        }
    }
    if items.is_empty() {
        items.push(json!({
            "id": dir.to_string_lossy(),
            "name": folder_name,
            "location": "Workspace",
            "sizeLabel": "Folder",
        }));
    }

    let val = json!({
        "protocolVersion": 1,
        "ticket": "co-window",
        "capabilities": ["image.single"],
        "theme": {
            "revision": 1,
            "surface": "#18181b",
            "container": "#27272a",
            "ink": "#f4f4f5",
            "accent": "#3b82f6",
            "radius": 8,
            "scale": 1.0,
            "rtl": false,
            "title": format!("NSH · {}", folder_name),
            "cancel": "Hide"
        },
        "images": items,
    });
    val.as_object().cloned().unwrap_or_default()
}

/// Native component registered as `"skwir.workspace"` inside `nsh-platform-gpui`,
/// allowing NSH JS views to mount the live embedded Skwir [`skwir_ui::shell::Shell`]
/// directly inside an NSH layout box and control it via props & commands.
struct SkwirNativeComponent {
    handle: EmbeddedHandle,
    ctx: ComponentContext,
}

impl NativeComponent for SkwirNativeComponent {
    fn render(&mut self, _window: &mut Window, _cx: &mut App) -> Option<AnyElement> {
        Some(self.handle.shell.clone().into_any_element())
    }

    fn set_prop(
        &mut self,
        name: &str,
        value: Option<&JsonValue>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if matches!(name, "path" | "location")
            && let Some(raw) = value.and_then(JsonValue::as_str)
            && !raw.is_empty()
        {
            let loc = resolve_skwir_location(&self.handle.app, raw);
            self.handle.navigate(loc, window, cx);
            self.emit_state(cx);
        }
    }

    fn command(&mut self, name: &str, args: &JsonValue, window: &mut Window, cx: &mut App) {
        match name {
            "navigate" => {
                if let Some(raw) = args
                    .get("path")
                    .or_else(|| args.get("location"))
                    .and_then(JsonValue::as_str)
                {
                    let loc = resolve_skwir_location(&self.handle.app, raw);
                    self.handle.navigate(loc, window, cx);
                    self.emit_state(cx);
                }
            }
            "invoke" => {
                if let Some(cmd) = args.get("command").and_then(JsonValue::as_str) {
                    let cmd_args = args.get("args").cloned().unwrap_or_else(|| json!({}));
                    self.handle.invoke(cmd, cmd_args);
                }
            }
            "state" => {
                self.emit_state(cx);
            }
            _ => {}
        }
    }
}

impl SkwirNativeComponent {
    fn emit_state(&self, cx: &App) {
        let loc = self
            .handle
            .current_location(cx)
            .map(|l| l.to_string())
            .unwrap_or_default();
        self.ctx.emit("state", json!({ "location": loc }));
    }
}

struct CoWindowHost {
    skwir: EmbeddedHandle,
    nsh_panel: Entity<AppView>,
    nsh_inline: Entity<AppView>,
    nsh_reader: Option<Entity<AppView>>,
    reader_bundle_path: Option<PathBuf>,
    components: Components,
    mode: HostMode,
    previous_picker_mode: HostMode,
    penetration_enabled: Rc<Cell<bool>>,
    archive_action: Rc<Cell<ArchiveAction>>,
    active_book: Option<ReaderBook>,
    status_badge: SharedString,
    bundle_label: SharedString,
    event_tx: flume::Sender<JsonValue>,
}

impl CoWindowHost {
    fn new(
        skwir_app: Arc<SkwirApp>,
        cli: &CliArgs,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let initial_dir = cli
            .path
            .clone()
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(std::env::temp_dir);
        let initial_abs = std::path::absolute(&initial_dir).unwrap_or(initial_dir);
        let initial = Some(Location::from_path(initial_abs.clone()));

        let penetration_enabled = Rc::new(Cell::new(true));
        let archive_action = Rc::new(Cell::new(ArchiveAction::OpenInReader));

        let weak_host_close = cx.weak_entity();
        let on_close: skwir_ui::embed::CloseCallback = Rc::new(move |_window, cx| {
            let _ = weak_host_close.update(cx, |host, cx| {
                if host.nsh_reader.is_some() {
                    host.mode = HostMode::Reader;
                } else {
                    host.mode = HostMode::Split;
                }
                cx.notify();
            });
        });

        let weak_host_open = cx.weak_entity();
        let pen_flag = Rc::clone(&penetration_enabled);
        let arch_flag = Rc::clone(&archive_action);
        let on_open_entry: skwir_ui::embed::OpenEntryCallback =
            Rc::new(move |location, kind, _listing, window, cx| {
                let mut outcome = OpenEntryOutcome::PassThrough;
                let _ = weak_host_open.update(cx, |host, cx| {
                    outcome = host.handle_embedded_open(
                        location,
                        kind,
                        pen_flag.get(),
                        arch_flag.get(),
                        window,
                        cx,
                    );
                });
                outcome
            });

        let skwir = mount_embedded_shell(
            skwir_app,
            EmbeddedOptions {
                initial,
                on_close: Some(on_close),
                on_open_entry: Some(on_open_entry),
                install_keymap: true,
                initial_size: (960.0, 820.0),
            },
            window,
            cx,
        );

        let components = Components::default();
        let skwir_for_native = skwir.clone();
        components.register(
            "skwir.workspace",
            Rc::new(move |ctx| {
                Box::new(SkwirNativeComponent {
                    handle: skwir_for_native.clone(),
                    ctx,
                })
            }),
        );

        let candidate_bundle = cli.bundle.clone().or_else(|| {
            let p = PathBuf::from(DEFAULT_VENIRE_BUNDLE);
            p.exists().then_some(p)
        });

        let (loaded_bundle, asset_base, bundle_label, reader_bundle_path) = match candidate_bundle {
            Some(ref path) => match load_nsh_bundle(path) {
                Ok((bundle, base)) => (
                    Some(bundle),
                    base,
                    SharedString::from(format!(
                        "bundle: {}",
                        path.file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("bundle")
                    )),
                    Some(path.clone()),
                ),
                Err(err) => {
                    tracing::warn!("failed to load NSH bundle {}: {err:#}", path.display());
                    (None, None, SharedString::from("bundle: inline demo"), None)
                }
            },
            None => (None, None, SharedString::from("bundle: inline demo"), None),
        };

        // Shared event channel for both Split panel and Rossi Reader `panel.event` callbacks.
        let (event_tx, event_rx) = flume::unbounded::<JsonValue>();
        let panel_components = components.clone();
        let params = build_venire_panel_params(&initial_abs);
        let nsh_panel = cx.new(|cx| {
            let options = AppOptions {
                inline_root: true,
                asset_base,
                app_id: "com.venire.skwir-nsh-host".to_string(),
                title: "Venire Co-Window (NSH + Skwir)".to_string(),
                components: panel_components,
                ..AppOptions::default()
            };
            options.host.set_params(params);
            let tx = event_tx.clone();
            options.host.handle("panel.event", move |req| {
                let _ = tx.send(req.data().clone());
                req.resolve(json!({ "ok": true }));
            });
            let view = AppView::new(options, window, cx);
            match loaded_bundle {
                Some(bundle) => view.load(NshApp::Js(bundle)),
                None => view.load(NshApp::Js(Bundle::source(
                    INLINE_SKWIR_PICKER_JS.to_string(),
                ))),
            }
            view
        });

        // Rossi Picker NSH view wrapping `<Native component="skwir.workspace" />`.
        let inline_components = components.clone();
        let nsh_inline = cx.new(|cx| {
            let options = AppOptions {
                inline_root: true,
                app_id: "com.venire.skwir-nsh-inline".to_string(),
                title: "Rossi Picker (Skwir)".to_string(),
                components: inline_components,
                ..AppOptions::default()
            };
            let view = AppView::new(options, window, cx);
            view.load(NshApp::Js(Bundle::source(
                INLINE_SKWIR_PICKER_JS.to_string(),
            )));
            view
        });

        // Drain NSH `panel.event` messages onto the window thread.
        cx.spawn_in(window, async move |this, cx| {
            while let Ok(payload) = event_rx.recv_async().await {
                let ok = this
                    .update_in(cx, |host, window, cx| {
                        let kind = payload.get("kind").and_then(JsonValue::as_str);
                        match kind {
                            Some("select") => {
                                if let Some(raw) = payload.get("id").and_then(JsonValue::as_str) {
                                    let p = PathBuf::from(raw);
                                    let target = if p.is_dir() {
                                        p
                                    } else {
                                        p.parent().map(Path::to_path_buf).unwrap_or(p)
                                    };
                                    let loc = Location::from_path(target);
                                    host.skwir.navigate(loc, window, cx);
                                    cx.notify();
                                }
                            }
                            Some("back") => {
                                host.mode = host.previous_picker_mode;
                                host.status_badge = SharedString::from("已返回 Rossi Picker");
                                cx.notify();
                            }
                            Some("progress") => {
                                if let Some(page) = payload.get("page").and_then(JsonValue::as_u64)
                                    && let Some(book) = &host.active_book
                                {
                                    host.status_badge = SharedString::from(format!(
                                        "阅读中: {} ({}/{})",
                                        book.title,
                                        page + 1,
                                        book.pages.len()
                                    ));
                                    cx.notify();
                                }
                            }
                            _ => {}
                        }
                    })
                    .is_ok();
                if !ok {
                    break;
                }
            }
        })
        .detach();

        Self {
            skwir,
            nsh_panel,
            nsh_inline,
            nsh_reader: None,
            reader_bundle_path,
            components,
            mode: cli.mode,
            previous_picker_mode: match cli.mode {
                HostMode::Reader => HostMode::InlineNative,
                other => other,
            },
            penetration_enabled,
            archive_action,
            active_book: None,
            status_badge: SharedString::from("就绪 · 双击漫画目录/压缩包自动穿透阅读"),
            bundle_label,
            event_tx,
        }
    }

    fn handle_embedded_open(
        &mut self,
        location: &Location,
        kind: &OpenEntryKind,
        penetration_enabled: bool,
        archive_action: ArchiveAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> OpenEntryOutcome {
        // 1. Virtual archive location (`archive:<path>!/<inner>`).
        if let Some((archive_path, inner)) = parse_archive_location(location) {
            if !inner.is_empty() && is_image_path(Path::new(&inner)) {
                return self.open_in_reader(&archive_path, Some(&inner), None, window, cx);
            }
            self.status_badge = SharedString::from(format!(
                "包内浏览: {}",
                if inner.is_empty() {
                    archive_path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default()
                } else {
                    inner
                }
            ));
            cx.notify();
            return OpenEntryOutcome::Navigate(location.clone());
        }

        // 2. Filesystem path location (`path:`).
        let Some(path) = location.path() else {
            return OpenEntryOutcome::PassThrough;
        };

        // 3. Explicit right-click context menu actions (zero keyboard dependency).
        match kind {
            OpenEntryKind::Custom(command) if command == "rossi.browse_archive" => {
                if is_archive_path(&path) {
                    let loc = location_for_archive(&path, "");
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.display().to_string());
                    self.status_badge = SharedString::from(format!("虚拟进包: {name}"));
                    cx.notify();
                    return OpenEntryOutcome::Navigate(loc);
                }
                return OpenEntryOutcome::PassThrough;
            }
            OpenEntryKind::Custom(command) if command == "rossi.force_enter_dir" => {
                if path.is_dir() {
                    self.status_badge = SharedString::from(format!(
                        "强制进入目录: {}",
                        path.file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default()
                    ));
                    cx.notify();
                    return OpenEntryOutcome::Navigate(Location::from_path(path));
                }
                return OpenEntryOutcome::PassThrough;
            }
            OpenEntryKind::Custom(command) if command == "rossi.open_in_reader" => {
                if path.is_file() && is_image_path(&path) {
                    if let Some(parent) = path.parent() {
                        let name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned());
                        return self.open_in_reader(parent, name.as_deref(), None, window, cx);
                    }
                }
                return self.open_in_reader(&path, None, None, window, cx);
            }
            OpenEntryKind::Custom(_) => OpenEntryOutcome::PassThrough,
            OpenEntryKind::Default { force_enter, .. } => {
                let force_enter = *force_enter;
                match decide_filesystem_open(&path, penetration_enabled, archive_action, force_enter) {
                    OpenDecision::OpenInReader {
                        source,
                        initial_page_name,
                        penetrated_from,
                    } => self.open_in_reader(
                        &source,
                        initial_page_name.as_deref(),
                        penetrated_from.as_deref(),
                        window,
                        cx,
                    ),
                    OpenDecision::BrowseArchive { archive_path } => {
                        let loc = location_for_archive(&archive_path, "");
                        let name = archive_path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| archive_path.display().to_string());
                        self.status_badge = SharedString::from(format!("虚拟进包: {name}"));
                        cx.notify();
                        OpenEntryOutcome::Navigate(loc)
                    }
                    OpenDecision::NavigateDir(_) | OpenDecision::PassThrough => {
                        OpenEntryOutcome::PassThrough
                    }
                }
            }
        }
    }

    fn open_in_reader(
        &mut self,
        source: &Path,
        initial_page_name: Option<&str>,
        penetrated_from: Option<&Path>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> OpenEntryOutcome {
        let book = match collect_reader_book(source, initial_page_name) {
            Ok(book) => book,
            Err(err) => {
                tracing::warn!("open_in_reader fallback for {}: {err:#}", source.display());
                self.status_badge = SharedString::from(format!("回退浏览: {err}"));
                cx.notify();
                if is_archive_path(source) {
                    return OpenEntryOutcome::Navigate(location_for_archive(source, ""));
                }
                return OpenEntryOutcome::PassThrough;
            }
        };

        let Some(bundle_path) = self.reader_bundle_path.clone() else {
            self.status_badge = SharedString::from(format!(
                "已解析 {} ({}页)，未找到 bundle.nshc",
                book.title,
                book.pages.len()
            ));
            self.active_book = Some(book);
            cx.notify();
            return OpenEntryOutcome::Consumed;
        };

        let (bundle, asset_base) = match load_nsh_bundle(&bundle_path) {
            Ok(loaded) => loaded,
            Err(err) => {
                self.status_badge = SharedString::from(format!("加载 Reader bundle 失败: {err}"));
                cx.notify();
                return OpenEntryOutcome::Consumed;
            }
        };

        let params_val = build_venire_reader_params(&book);
        let params = params_val.as_object().cloned().unwrap_or_default();
        let reader_components = self.components.clone();
        let tx = self.event_tx.clone();
        let title = format!("Rossi Reader · {}", book.title);

        let reader_view = cx.new(|cx| {
            let options = AppOptions {
                inline_root: true,
                asset_base,
                app_id: "com.venire.rossi-reader".to_string(),
                title,
                components: reader_components,
                ..AppOptions::default()
            };
            options.host.set_params(params);
            options.host.handle("panel.event", move |req| {
                let _ = tx.send(req.data().clone());
                req.resolve(json!({ "ok": true }));
            });
            let view = AppView::new(options, window, cx);
            view.load(NshApp::Js(bundle));
            view
        });

        let prefix = match penetrated_from {
            Some(from) if from != source => format!(
                "穿透 {} → ",
                from.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            ),
            _ => String::new(),
        };
        let kind_tag = if book.is_archive { "压缩包" } else { "目录" };
        self.status_badge = SharedString::from(format!(
            "{prefix}[{kind_tag}] {} ({}/{}页)",
            book.title,
            book.initial_page + 1,
            book.pages.len()
        ));

        if self.mode != HostMode::Reader {
            self.previous_picker_mode = self.mode;
        }
        self.active_book = Some(book);
        self.nsh_reader = Some(reader_view);
        self.mode = HostMode::Reader;
        cx.notify();
        OpenEntryOutcome::Consumed
    }

    fn mode_button(
        &self,
        id: &'static str,
        target: HostMode,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.mode == target;
        div()
            .id(id)
            .px(px(10.0))
            .py(px(3.0))
            .rounded(px(5.0))
            .text_xs()
            .cursor_pointer()
            .bg(if active { rgb(0x3b82f6) } else { rgb(0x27272a) })
            .text_color(if active { rgb(0xffffff) } else { rgb(0xd4d4d8) })
            .on_click(cx.listener(move |this, _, _, cx| {
                if target != HostMode::Reader {
                    this.previous_picker_mode = target;
                }
                this.mode = target;
                cx.notify();
            }))
            .child(target.label())
    }

    fn toggle_penetration_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let on = self.penetration_enabled.get();
        div()
            .id("toggle-penetration")
            .px(px(9.0))
            .py(px(3.0))
            .rounded(px(5.0))
            .text_xs()
            .cursor_pointer()
            .bg(if on { rgb(0x166534) } else { rgb(0x27272a) })
            .text_color(if on { rgb(0xdcfce7) } else { rgb(0xa1a1aa) })
            .on_click(cx.listener(|this, _, _, cx| {
                let next = !this.penetration_enabled.get();
                this.penetration_enabled.set(next);
                this.status_badge = SharedString::from(if next {
                    "文件夹穿透: 已开启 (Option+双击强制进入)"
                } else {
                    "文件夹穿透: 已关闭"
                });
                cx.notify();
            }))
            .child(if on { "穿透: 开" } else { "穿透: 关" })
    }

    fn toggle_archive_action_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mode = self.archive_action.get();
        let is_reader = mode == ArchiveAction::OpenInReader;
        div()
            .id("toggle-archive-action")
            .px(px(9.0))
            .py(px(3.0))
            .rounded(px(5.0))
            .text_xs()
            .cursor_pointer()
            .bg(if is_reader { rgb(0x1d4ed8) } else { rgb(0x7c2d12) })
            .text_color(rgb(0xf4f4f5))
            .on_click(cx.listener(|this, _, _, cx| {
                let next = match this.archive_action.get() {
                    ArchiveAction::OpenInReader => ArchiveAction::BrowseVirtual,
                    ArchiveAction::BrowseVirtual => ArchiveAction::OpenInReader,
                };
                this.archive_action.set(next);
                this.status_badge = SharedString::from(match next {
                    ArchiveAction::OpenInReader => "压缩包行为: 直接进 Rossi 阅读器",
                    ArchiveAction::BrowseVirtual => "压缩包行为: archive: 虚拟进包浏览",
                });
                cx.notify();
            }))
            .child(if is_reader {
                "压缩包: 阅读器"
            } else {
                "压缩包: 虚拟进包"
            })
    }
}

impl Render for CoWindowHost {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let loc_label = self
            .skwir
            .current_location(cx)
            .map(|l| l.to_string())
            .unwrap_or_else(|| "(no location)".to_string());

        let header = div()
            .w_full()
            .h(px(36.0))
            .px(px(12.0))
            .bg(rgb(0x18181b))
            .border_b_1()
            .border_color(rgb(0x2e2e33))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(self.mode_button("mode-inline", HostMode::InlineNative, cx))
                    .child(self.mode_button("mode-reader", HostMode::Reader, cx))
                    .child(self.mode_button("mode-split", HostMode::Split, cx))
                    .child(self.mode_button("mode-skwir", HostMode::SkwirOnly, cx))
                    .child(div().w(px(8.0)))
                    .child(self.toggle_penetration_button(cx))
                    .child(self.toggle_archive_action_button(cx)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .text_xs()
                    .text_color(rgb(0xa1a1aa))
                    .child(
                        div()
                            .text_color(rgb(0x93c5fd))
                            .child(self.status_badge.clone()),
                    )
                    .child(self.bundle_label.clone())
                    .child(SharedString::from(loc_label)),
            );

        let body = match self.mode {
            HostMode::InlineNative => div()
                .flex_1()
                .w_full()
                .min_h(px(0.0))
                .overflow_hidden()
                .child(self.nsh_inline.clone()),
            HostMode::Reader => {
                if let Some(reader) = &self.nsh_reader {
                    div()
                        .flex_1()
                        .w_full()
                        .min_h(px(0.0))
                        .overflow_hidden()
                        .child(reader.clone())
                } else {
                    div()
                        .flex_1()
                        .w_full()
                        .min_h(px(0.0))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(10.0))
                        .text_color(rgb(0xd4d4d8))
                        .child("尚未打开书籍：切回 Rossi Picker (Skwir) 双击漫画文件夹、压缩包或图片即可直达阅读器。")
                        .child(self.mode_button("empty-back-picker", HostMode::InlineNative, cx))
                }
            }
            HostMode::Split => div()
                .flex_1()
                .w_full()
                .min_h(px(0.0))
                .flex()
                .flex_row()
                .child(
                    div()
                        .w(px(360.0))
                        .h_full()
                        .border_r_1()
                        .border_color(rgb(0x2e2e33))
                        .overflow_hidden()
                        .child(self.nsh_panel.clone()),
                )
                .child(
                    div()
                        .flex_1()
                        .h_full()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .child(self.skwir.shell.clone()),
                ),
            HostMode::SkwirOnly => div()
                .flex_1()
                .w_full()
                .min_h(px(0.0))
                .overflow_hidden()
                .child(self.skwir.shell.clone()),
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x111113))
            .child(header)
            .child(body)
    }
}

const ROSSI_ARCHIVES_WHEN: &str = "selection single kind:archive|kind:application/x-cd-image !place";

fn register_rossi_extensions(app: &Arc<SkwirApp>) {
    app.register_provider("rossi-archive", Arc::new(ArchiveLocationProvider));
    // Right-click context menu entries (zero keyboard dependency).
    app.registry.menus.add(
        "rossi-archive",
        MenuItem::new(
            "context",
            Words::as_written("在 Rossi 阅读器中打开"),
            "image",
            105,
            Invocation::new("rossi.open_in_reader"),
        )
        .when("selection single !place"),
    );
    app.registry.menus.add(
        "rossi-archive",
        MenuItem::new(
            "context",
            Words::as_written("虚拟进包浏览"),
            "archive",
            106,
            Invocation::new("rossi.browse_archive"),
        )
        .when(ROSSI_ARCHIVES_WHEN),
    );
    app.registry.menus.add(
        "rossi-archive",
        MenuItem::new(
            "context",
            Words::as_written("强制进入目录 (跳过穿透)"),
            "folder",
            107,
            Invocation::new("rossi.force_enter_dir"),
        )
        .when("selection single dir !place"),
    );
}

fn init_skwir_app() -> Result<Arc<SkwirApp>> {
    let app = SkwirApp::new(AppConfig::default())?;
    app.plugins.take_stock(&app, env!("CARGO_PKG_VERSION"));
    for plugin in skwir::at_start(&app) {
        app.plugins.add(plugin, &app);
    }
    app.plugins.found_all(&app);
    register_rossi_extensions(&app);
    skwir_platform::shell_environment::follow(&app);
    Ok(app)
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cli = parse_cli_args(std::env::args().skip(1));
    let skwir_app = init_skwir_app()?;

    if cli.smoke_headless {
        let verified = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let verified_check = Arc::clone(&verified);
        gpui_platform::headless()
            .with_assets(skwir_ui::icons::FsAssets)
            .run(move |cx: &mut App| {
                let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
                let options = WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..WindowOptions::default()
                };
                let app_for_win = Arc::clone(&skwir_app);
                let cli_for_win = cli.clone();
                let opening = cx.open_window(options, move |window, cx| {
                    cx.new(|cx| CoWindowHost::new(app_for_win, &cli_for_win, window, cx))
                });
                cx.spawn(async move |cx| {
                    let win = opening.await.expect("open headless co-window");
                    cx.update(|cx| {
                        win.update(cx, |host, window, cx| {
                            let initial_loc = host
                                .skwir
                                .current_location(cx)
                                .expect("skwir embedded location");
                            let target = Location::from_path(std::env::temp_dir());
                            host.skwir.navigate(target, window, cx);
                            let after_loc = host
                                .skwir
                                .current_location(cx)
                                .expect("skwir navigated location");
                            println!(
                                "smoke-headless OK: mode={:?} bundle={} initial={} navigated={}",
                                host.mode, host.bundle_label, initial_loc, after_loc
                            );
                            host.skwir.detach(window, cx);
                            verified_check.store(true, std::sync::atomic::Ordering::SeqCst);
                        })
                        .expect("update headless co-window");
                        cx.quit();
                    });
                })
                .detach();
            });
        anyhow::ensure!(
            verified.load(std::sync::atomic::Ordering::SeqCst),
            "headless co-window smoke verification did not complete"
        );
        return Ok(());
    }

    let application = gpui_platform::application().with_assets(skwir_ui::icons::FsAssets);
    application.run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1440.0), px(900.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..WindowOptions::default()
        };
        let app_for_win = Arc::clone(&skwir_app);
        let cli_for_win = cli.clone();
        let opening = cx.open_window(options, move |window, cx| {
            cx.new(|cx| CoWindowHost::new(app_for_win, &cli_for_win, window, cx))
        });
        cx.spawn(async move |cx| {
            if let Err(err) = opening.await {
                tracing::error!("failed to open co-window host: {err:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cli_flags_and_modes() {
        let cli = parse_cli_args([
            "--bundle",
            "/tmp/app.nshc",
            "--path",
            "/tmp",
            "--mode",
            "reader",
        ]);
        assert_eq!(cli.bundle, Some(PathBuf::from("/tmp/app.nshc")));
        assert_eq!(cli.path, Some(PathBuf::from("/tmp")));
        assert_eq!(cli.mode, HostMode::Reader);

        let default_cli = parse_cli_args(std::iter::empty::<&str>());
        assert_eq!(default_cli.mode, HostMode::InlineNative);
        assert!(default_cli.bundle.is_none());
    }

    #[test]
    fn parses_smoke_headless_flag() {
        let cli = parse_cli_args(["--smoke-headless", "--mode", "skwir"]);
        assert!(cli.smoke_headless);
        assert_eq!(cli.mode, HostMode::SkwirOnly);
    }

    #[test]
    fn builds_non_empty_venire_panel_params() {
        let params = build_venire_panel_params(&std::env::temp_dir());
        assert_eq!(params.get("protocolVersion"), Some(&json!(1)));
        assert!(
            params
                .get("images")
                .and_then(JsonValue::as_array)
                .is_some_and(|a| !a.is_empty())
        );
    }

    #[test]
    fn resolves_local_path_location() {
        let app = SkwirApp::new(AppConfig::default()).expect("skwir app");
        let loc = resolve_skwir_location(&app, "/tmp");
        assert!(loc.is_path());
    }

    #[test]
    fn registers_archive_location_provider() {
        let app = SkwirApp::new(AppConfig::default()).expect("skwir app");
        app.register_provider("rossi-archive", Arc::new(ArchiveLocationProvider));
        assert!(app.provider("archive").is_some());
    }

    #[test]
    fn loads_venire_nshc_bundle_if_present() {
        let path = Path::new(DEFAULT_VENIRE_BUNDLE);
        if path.exists() {
            let (bundle, base) = load_nsh_bundle(path).expect("load bundle.nshc");
            assert!(base.is_some());
            let _ = bundle;
        }
    }
}
