//! Embedded macOS `NSView` cdylib (`libvenire_skwir_view.dylib`) hosting the
//! full Skwir desktop shell (`skwir-ui::embed`) inside an existing AppKit
//! host application (Flutter / Rossi / Venire / Ptilo) via `gpui_macos`
//! host-shared embedded mode.
//!
//! C ABI (symmetric with `libvenire_nsh_view.dylib`):
//! - `venire_skwir_create(id, params_json, event_cb, out_view) -> handle`
//! - `venire_skwir_command(handle, cmd_json) -> bool`
//! - `venire_skwir_drop(handle)`

#[path = "../../skwir-nsh-host/src/archive_provider.rs"]
mod archive_provider;
mod freya_config;
#[path = "../../skwir-nsh-host/src/rossi_penetration.rs"]
mod rossi_penetration;

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, CString, c_char, c_void};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Once};

use anyhow::Result;
use gpui::{
    App, AppContext as _, ApplicationHandle, Bounds, Context, IntoElement, ParentElement as _,
    Render, Styled as _, Window, WindowBounds, WindowHandle, WindowOptions, div, px, size,
};
use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
use serde_json::{Value as JsonValue, json};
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
    ArchiveAction, OpenDecision, decide_filesystem_open, is_archive_path, is_image_path,
};

pub type EventCallback = extern "C" fn(i64, *const c_char);

const ROSSI_ARCHIVES_WHEN: &str = "selection single kind:archive|kind:application/x-cd-image !place";

static TRACING_INIT: Once = Once::new();

struct EmbeddedRuntime {
    gpui: Rc<ApplicationHandle>,
    skwir_app: Arc<SkwirApp>,
}

thread_local! {
    static RUNTIME: RefCell<Option<EmbeddedRuntime>> = const { RefCell::new(None) };
    static LIVE_WINDOWS: RefCell<Vec<WindowHandle<EmbeddedSkwirRoot>>> = const { RefCell::new(Vec::new()) };
}

fn emit_json(cb: EventCallback, id: i64, payload: &JsonValue) {
    if let Ok(text) = serde_json::to_string(payload)
        && let Ok(cstr) = CString::new(text)
    {
        cb(id, cstr.as_ptr());
    }
}

fn register_rossi_extensions(app: &Arc<SkwirApp>) {
    app.register_provider("rossi-archive", Arc::new(ArchiveLocationProvider));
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
    let _ = AppConfig::default;
    let app = SkwirApp::new(freya_config::embedded_app_config())?;
    app.plugins.take_stock(&app, env!("CARGO_PKG_VERSION"));
    for plugin in skwir::at_start(&app) {
        app.plugins.add(plugin, &app);
    }
    app.plugins.found_all(&app);
    register_rossi_extensions(&app);
    if std::env::var_os("SKWIR_SKIP_SHELL_ENV").is_none() {
        skwir_platform::shell_environment::follow(&app);
    }
    Ok(app)
}

#[cfg(target_os = "macos")]
fn ensure_runtime() -> Result<(Rc<ApplicationHandle>, Arc<SkwirApp>)> {
    TRACING_INIT.call_once(|| {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(
                tracing_subscriber::EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
            )
            .try_init();
    });

    RUNTIME.with(|slot| {
        let mut borrow = slot.borrow_mut();
        if let Some(rt) = borrow.as_ref() {
            return Ok((Rc::clone(&rt.gpui), Arc::clone(&rt.skwir_app)));
        }
        let skwir_app = init_skwir_app()?;
        let gpui = Rc::new(
            gpui_platform::embedded_macos()
                .with_assets(skwir_ui::icons::FsAssets)
                .run_embedded(|_cx| {}),
        );
        let out = (Rc::clone(&gpui), Arc::clone(&skwir_app));
        *borrow = Some(EmbeddedRuntime { gpui, skwir_app });
        Ok(out)
    })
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

fn parse_archive_action(raw: Option<&str>) -> ArchiveAction {
    match raw.map(|s| s.to_ascii_lowercase()).as_deref() {
        Some("browse_virtual") | Some("browse") | Some("virtual") => ArchiveAction::BrowseVirtual,
        _ => ArchiveAction::OpenInReader,
    }
}

struct EmbeddedSkwirRoot {
    skwir: EmbeddedHandle,
    view_id: i64,
    event_cb: EventCallback,
    penetration_enabled: Rc<Cell<bool>>,
    archive_action: Rc<Cell<ArchiveAction>>,
    last_location: String,
}

impl EmbeddedSkwirRoot {
    fn new(
        skwir_app: Arc<SkwirApp>,
        view_id: i64,
        params: &JsonValue,
        event_cb: EventCallback,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let initial_raw = params
            .get("path")
            .or_else(|| params.get("location"))
            .and_then(JsonValue::as_str)
            .filter(|s| !s.trim().is_empty());

        let initial_loc = match initial_raw {
            Some(raw) => resolve_skwir_location(&skwir_app, raw),
            None => {
                let fallback = dirs_home_or_current();
                Location::from_path(fallback)
            }
        };

        let penetration_enabled = Rc::new(Cell::new(
            params
                .get("penetrationEnabled")
                .and_then(JsonValue::as_bool)
                .unwrap_or(true),
        ));
        let archive_action = Rc::new(Cell::new(parse_archive_action(
            params.get("archiveAction").and_then(JsonValue::as_str),
        )));

        let width = params
            .get("width")
            .and_then(JsonValue::as_f64)
            .unwrap_or(960.0) as f32;
        let height = params
            .get("height")
            .and_then(JsonValue::as_f64)
            .unwrap_or(720.0) as f32;

        let weak_close = cx.weak_entity();
        let on_close: skwir_ui::embed::CloseCallback = Rc::new(move |_window, cx| {
            let _ = weak_close.update(cx, |this, _cx| {
                emit_json(this.event_cb, this.view_id, &json!({ "type": "close" }));
            });
        });

        let weak_open = cx.weak_entity();
        let pen_flag = Rc::clone(&penetration_enabled);
        let arch_flag = Rc::clone(&archive_action);
        let on_open_entry: skwir_ui::embed::OpenEntryCallback =
            Rc::new(move |location, kind, _listing, _window, cx| {
                let mut outcome = OpenEntryOutcome::PassThrough;
                let _ = weak_open.update(cx, |this, _cx| {
                    outcome = this.handle_open_entry(
                        location,
                        kind,
                        pen_flag.get(),
                        arch_flag.get(),
                    );
                });
                outcome
            });

        let initial_str = initial_loc.to_string();
        let skwir = mount_embedded_shell(
            skwir_app,
            EmbeddedOptions {
                initial: Some(initial_loc),
                on_close: Some(on_close),
                on_open_entry: Some(on_open_entry),
                install_keymap: true,
                initial_size: (width.max(320.0), height.max(240.0)),
            },
            window,
            cx,
        );

        emit_json(
            event_cb,
            view_id,
            &json!({
                "type": "ready",
                "location": initial_str,
            }),
        );

        Self {
            skwir,
            view_id,
            event_cb,
            penetration_enabled,
            archive_action,
            last_location: initial_str,
        }
    }

    fn emit_open(
        &self,
        source: &Path,
        initial_page_name: Option<&str>,
        penetrated_from: Option<&Path>,
    ) {
        let mut payload = json!({
            "type": "open",
            "source": source.to_string_lossy(),
            "isArchive": is_archive_path(source),
        });
        if let Some(page_name) = initial_page_name {
            payload["initialPageName"] = JsonValue::String(page_name.to_string());
        }
        if let Some(from) = penetrated_from
            && from != source
        {
            payload["penetratedFrom"] = JsonValue::String(from.to_string_lossy().into_owned());
        }
        emit_json(self.event_cb, self.view_id, &payload);
    }

    fn emit_status(&self, message: impl AsRef<str>) {
        emit_json(
            self.event_cb,
            self.view_id,
            &json!({
                "type": "status",
                "message": message.as_ref(),
            }),
        );
    }

    fn handle_open_entry(
        &mut self,
        location: &Location,
        kind: &OpenEntryKind,
        penetration_enabled: bool,
        archive_action: ArchiveAction,
    ) -> OpenEntryOutcome {
        // 1. Virtual `archive:` location.
        if let Some((archive_path, inner)) = parse_archive_location(location) {
            if !inner.is_empty() && is_image_path(Path::new(&inner)) {
                self.emit_open(&archive_path, Some(&inner), None);
                return OpenEntryOutcome::Consumed;
            }
            self.emit_status(format!(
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
            return OpenEntryOutcome::Navigate(location.clone());
        }

        // 2. Filesystem path location (`path:`).
        let Some(path) = location.path() else {
            return OpenEntryOutcome::PassThrough;
        };

        match kind {
            OpenEntryKind::Custom(command) if command == "rossi.browse_archive" => {
                if is_archive_path(&path) {
                    let loc = location_for_archive(&path, "");
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.display().to_string());
                    self.emit_status(format!("虚拟进包: {name}"));
                    return OpenEntryOutcome::Navigate(loc);
                }
                OpenEntryOutcome::PassThrough
            }
            OpenEntryKind::Custom(command) if command == "rossi.force_enter_dir" => {
                if path.is_dir() {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    self.emit_status(format!("强制进入目录: {name}"));
                    return OpenEntryOutcome::Navigate(Location::from_path(path));
                }
                OpenEntryOutcome::PassThrough
            }
            OpenEntryKind::Custom(command) if command == "rossi.open_in_reader" => {
                if path.is_file() && is_image_path(&path) {
                    if let Some(parent) = path.parent() {
                        let name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned());
                        self.emit_open(parent, name.as_deref(), None);
                        return OpenEntryOutcome::Consumed;
                    }
                }
                self.emit_open(&path, None, None);
                OpenEntryOutcome::Consumed
            }
            OpenEntryKind::Custom(_) => OpenEntryOutcome::PassThrough,
            OpenEntryKind::Default { force_enter, .. } => {
                let force_enter = *force_enter;
                match decide_filesystem_open(&path, penetration_enabled, archive_action, force_enter)
                {
                    OpenDecision::OpenInReader {
                        source,
                        initial_page_name,
                        penetrated_from,
                    } => {
                        self.emit_open(
                            &source,
                            initial_page_name.as_deref(),
                            penetrated_from.as_deref(),
                        );
                        OpenEntryOutcome::Consumed
                    }
                    OpenDecision::BrowseArchive { archive_path } => {
                        let loc = location_for_archive(&archive_path, "");
                        let name = archive_path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| archive_path.display().to_string());
                        self.emit_status(format!("虚拟进包: {name}"));
                        OpenEntryOutcome::Navigate(loc)
                    }
                    OpenDecision::NavigateDir(_) | OpenDecision::PassThrough => {
                        OpenEntryOutcome::PassThrough
                    }
                }
            }
        }
    }

    fn apply_command(&mut self, cmd: &JsonValue, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(name) = cmd.get("cmd").and_then(JsonValue::as_str) else {
            return false;
        };
        match name {
            "navigate" => {
                if let Some(raw) = cmd
                    .get("path")
                    .or_else(|| cmd.get("location"))
                    .and_then(JsonValue::as_str)
                {
                    let loc = resolve_skwir_location(&self.skwir.app, raw);
                    let loc_str = loc.to_string();
                    self.skwir.navigate(loc, window, cx);
                    self.last_location = loc_str.clone();
                    emit_json(
                        self.event_cb,
                        self.view_id,
                        &json!({ "type": "location", "location": loc_str }),
                    );
                    cx.notify();
                    return true;
                }
                false
            }
            "setOptions" => {
                if let Some(pen) = cmd.get("penetrationEnabled").and_then(JsonValue::as_bool) {
                    self.penetration_enabled.set(pen);
                }
                if let Some(arch) = cmd.get("archiveAction").and_then(JsonValue::as_str) {
                    self.archive_action.set(parse_archive_action(Some(arch)));
                }
                true
            }
            "invoke" => {
                if let Some(command) = cmd.get("command").and_then(JsonValue::as_str) {
                    let args = cmd.get("args").cloned().unwrap_or_else(|| json!({}));
                    self.skwir.invoke(command, args);
                    return true;
                }
                false
            }
            "state" => {
                let loc = self
                    .skwir
                    .current_location(cx)
                    .map(|l| l.to_string())
                    .unwrap_or_default();
                emit_json(
                    self.event_cb,
                    self.view_id,
                    &json!({ "type": "location", "location": loc }),
                );
                true
            }
            _ => false,
        }
    }
}

impl Render for EmbeddedSkwirRoot {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(loc) = self.skwir.current_location(cx) {
            let loc_str = loc.to_string();
            if loc_str != self.last_location {
                self.last_location = loc_str.clone();
                emit_json(
                    self.event_cb,
                    self.view_id,
                    &json!({ "type": "location", "location": loc_str }),
                );
            }
        }
        div()
            .size_full()
            .overflow_hidden()
            .child(self.skwir.shell.clone())
    }
}

fn dirs_home_or_current() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(std::env::temp_dir)
}

struct SkwirViewHandle {
    window: WindowHandle<EmbeddedSkwirRoot>,
}

/// Create an embedded Skwir `NSView` inside the host AppKit application.
///
/// # Safety
/// Must be called on the macOS main thread. `params_json` must be a valid
/// NUL-terminated UTF-8 JSON string (or null for defaults). `out_view` must
/// be a valid writable pointer to receive the unretained `NSView*`.
#[cfg(target_os = "macos")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venire_skwir_create(
    id: i64,
    params_json: *const c_char,
    event_cb: EventCallback,
    out_view: *mut *mut c_void,
) -> *mut c_void {
    if out_view.is_null() {
        return std::ptr::null_mut();
    }
    unsafe {
        *out_view = std::ptr::null_mut();
    }

    let params: JsonValue = if params_json.is_null() {
        json!({})
    } else {
        match unsafe { CStr::from_ptr(params_json) }.to_str() {
            Ok(s) => serde_json::from_str(s).unwrap_or_else(|_| json!({})),
            Err(_) => json!({}),
        }
    };

    let (gpui, skwir_app) = match ensure_runtime() {
        Ok(rt) => rt,
        Err(err) => {
            tracing::error!("venire_skwir_create runtime init failed: {err:#}");
            return std::ptr::null_mut();
        }
    };

    let width = params
        .get("width")
        .and_then(JsonValue::as_f64)
        .unwrap_or(960.0) as f32;
    let height = params
        .get("height")
        .and_then(JsonValue::as_f64)
        .unwrap_or(720.0) as f32;

    let ns_view_cell = Rc::new(Cell::new(std::ptr::null_mut::<c_void>()));
    let ns_view_capture = Rc::clone(&ns_view_cell);

    let window_result = gpui.update(move |cx: &mut App| {
        let bounds = Bounds::new(
            gpui::point(px(0.0), px(0.0)),
            size(px(width.max(320.0)), px(height.max(240.0))),
        );
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            focus: false,
            show: false,
            ..WindowOptions::default()
        };
        cx.open_window(options, move |window, cx| {
            if let Ok(wh) = window.window_handle()
                && let RawWindowHandle::AppKit(appkit) = wh.as_raw()
            {
                ns_view_capture.set(appkit.ns_view.as_ptr());
            }
            cx.new(|cx| EmbeddedSkwirRoot::new(skwir_app, id, &params, event_cb, window, cx))
        })
    });

    match window_result {
        Ok(window) => {
            let ns_view = ns_view_cell.get();
            if ns_view.is_null() {
                let _ = gpui.update(|cx| {
                    let _ = window.update(cx, |root, window, cx| {
                        root.skwir.detach(window, cx);
                        window.remove_window();
                    });
                });
                return std::ptr::null_mut();
            }
            LIVE_WINDOWS.with(|list| list.borrow_mut().push(window));
            unsafe {
                *out_view = ns_view;
            }
            Box::into_raw(Box::new(SkwirViewHandle { window })) as *mut c_void
        }
        Err(err) => {
            tracing::error!("venire_skwir_create open_window failed: {err:#}");
            std::ptr::null_mut()
        }
    }
}

/// Send a JSON command to an embedded Skwir view.
///
/// # Safety
/// Must be called on the macOS main thread with a live `handle` returned by
/// `venire_skwir_create` and a valid UTF-8 NUL-terminated `cmd_json`.
#[cfg(target_os = "macos")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venire_skwir_command(
    handle: *mut c_void,
    cmd_json: *const c_char,
) -> bool {
    if handle.is_null() || cmd_json.is_null() {
        return false;
    }
    let Ok(raw) = unsafe { CStr::from_ptr(cmd_json) }.to_str() else {
        return false;
    };
    let Ok(cmd) = serde_json::from_str::<JsonValue>(raw) else {
        return false;
    };
    let view = unsafe { &*(handle as *const SkwirViewHandle) };
    let window = view.window;
    RUNTIME.with(|slot| {
        let borrow = slot.borrow();
        let Some(rt) = borrow.as_ref() else {
            return false;
        };
        rt.gpui
            .update(|cx| {
                window
                    .update(cx, |root, window, cx| root.apply_command(&cmd, window, cx))
                    .unwrap_or(false)
            })
    })
}

/// Tear down an embedded Skwir view and detach its GPUI window without closing
/// the host `NSWindow`.
///
/// # Safety
/// Must be called on the macOS main thread at most once per `handle`.
#[cfg(target_os = "macos")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venire_skwir_drop(handle: *mut c_void) {
    if handle.is_null() {
        return;
    }
    let boxed = unsafe { Box::from_raw(handle as *mut SkwirViewHandle) };
    LIVE_WINDOWS.with(|list| list.borrow_mut().retain(|w| *w != boxed.window));
    let window = boxed.window;
    RUNTIME.with(|slot| {
        let borrow = slot.borrow();
        if let Some(rt) = borrow.as_ref() {
            rt.gpui.update(|cx| {
                let _ = window.update(cx, |root, window, cx| {
                    root.skwir.detach(window, cx);
                    window.remove_window();
                });
            });
        }
    });
}

fn parse_rgb_hsla(v: Option<&JsonValue>) -> Option<gpui::Hsla> {
    let val = v?;
    let rgb24: u32 = if let Some(n) = val.as_u64() {
        (n & 0x00FF_FFFF) as u32
    } else if let Some(s) = val.as_str() {
        let hex = s.trim().trim_start_matches('#');
        let parsed = u32::from_str_radix(hex, 16).ok()?;
        parsed & 0x00FF_FFFF
    } else {
        return None;
    };
    Some(gpui::rgb(rgb24).into())
}

fn into_c_json(value: &JsonValue) -> *mut c_char {
    let text = serde_json::to_string(value).unwrap_or_else(|_| "{}".to_owned());
    CString::new(text)
        .map(CString::into_raw)
        .unwrap_or(std::ptr::null_mut())
}

/// Apply an explicit host theme palette (e.g. Venire EnergyUI / MD3E) to all
/// embedded Skwir shells and immediately refresh live windows.
///
/// # Safety
/// Must be called on the macOS main thread. `theme_json` may be null to clear
/// the host override and revert to system appearance.
#[cfg(target_os = "macos")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venire_skwir_set_theme(theme_json: *const c_char) {
    let palette = if theme_json.is_null() {
        None
    } else {
        let Ok(raw) = unsafe { CStr::from_ptr(theme_json) }.to_str() else {
            return;
        };
        let Ok(obj) = serde_json::from_str::<JsonValue>(raw) else {
            return;
        };
        let dark = obj.get("dark").and_then(JsonValue::as_bool).unwrap_or(false);
        let selection_bg = parse_rgb_hsla(obj.get("selection"));
        let selection_fg = parse_rgb_hsla(obj.get("selectionText"));
        let selection = selection_bg.zip(selection_fg);
        Some(skwir_ui::theme::HostPalette {
            dark,
            bg: parse_rgb_hsla(obj.get("bg")),
            surface: parse_rgb_hsla(obj.get("surface")),
            sidebar: parse_rgb_hsla(obj.get("sidebar")),
            text: parse_rgb_hsla(obj.get("text")),
            text_muted: parse_rgb_hsla(obj.get("textMuted")),
            border: parse_rgb_hsla(obj.get("border")),
            outline: parse_rgb_hsla(obj.get("outline")),
            accent: parse_rgb_hsla(obj.get("accent")),
            accent_ink: parse_rgb_hsla(obj.get("accentInk")),
            selection,
            error: parse_rgb_hsla(obj.get("error")),
        })
    };

    skwir_ui::desktop_style::set_host_palette(palette);

    let windows: Vec<WindowHandle<EmbeddedSkwirRoot>> =
        LIVE_WINDOWS.with(|list| list.borrow().clone());
    if windows.is_empty() {
        return;
    }
    RUNTIME.with(|slot| {
        let borrow = slot.borrow();
        if let Some(rt) = borrow.as_ref() {
            rt.gpui.update(|cx| {
                for window in &windows {
                    let _ = window.update(cx, |root, window, cx| {
                        root.skwir.refresh_theme(window, cx);
                    });
                }
            });
        }
    });
}

/// Return a heap-allocated UTF-8 JSON string describing the `.freya` overlay
/// config vs. native Skwir directory status. Caller must free via
/// `venire_skwir_free_string`.
#[cfg(target_os = "macos")]
#[unsafe(no_mangle)]
pub extern "C" fn venire_skwir_config_status() -> *mut c_char {
    into_c_json(&freya_config::config_status_json())
}

/// Manually reverse-sync selected `.freya/projects/skwir/` overlay files into
/// native Skwir's directory. Caller must free the returned JSON string via
/// `venire_skwir_free_string`.
///
/// # Safety
/// `options_json` may be null (syncs both settings & data) or a valid UTF-8
/// NUL-terminated JSON object `{ "includeSettings": bool, "includeData": bool }`.
#[cfg(target_os = "macos")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venire_skwir_sync_to_native(options_json: *const c_char) -> *mut c_char {
    let opts: JsonValue = if options_json.is_null() {
        json!({})
    } else {
        match unsafe { CStr::from_ptr(options_json) }.to_str() {
            Ok(s) => serde_json::from_str(s).unwrap_or_else(|_| json!({})),
            Err(_) => json!({}),
        }
    };
    let include_settings = opts
        .get("includeSettings")
        .and_then(JsonValue::as_bool)
        .unwrap_or(true);
    let include_data = opts
        .get("includeData")
        .and_then(JsonValue::as_bool)
        .unwrap_or(true);
    let payload = match freya_config::sync_to_native(include_settings, include_data) {
        Ok(val) => val,
        Err(err) => json!({ "ok": false, "error": format!("{err:#}") }),
    };
    into_c_json(&payload)
}

/// Free a C string returned by `venire_skwir_config_status` or
/// `venire_skwir_sync_to_native`.
///
/// # Safety
/// `ptr` must be null or a pointer previously returned by this library.
#[cfg(target_os = "macos")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn venire_skwir_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(unsafe { CString::from_raw(ptr) });
    }
}
