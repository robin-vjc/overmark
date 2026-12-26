//! One transparent, always-on-top overlay window per monitor.

use serde::Serialize;
use tauri::{AppHandle, Manager, Monitor, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::desktop::{self, Bounds, Insets};

const LABEL_PREFIX: &str = "overlay-";

/// Label of the overlay on the primary monitor, which shows the toolbar by default.
pub const PRIMARY_LABEL: &str = "overlay-0";

pub fn create_all(app: &AppHandle) -> tauri::Result<()> {
    for (index, monitor) in monitors_primary_first(app)?.iter().enumerate() {
        let window = WebviewWindowBuilder::new(app, label(index), WebviewUrl::default())
            .title("Overmark")
            .transparent(true)
            .decorations(false)
            .shadow(false)
            .always_on_top(true)
            .visible_on_all_workspaces(true)
            .skip_taskbar(true)
            .resizable(false)
            // Without this, macOS uses the first click on an unfocused overlay only to focus it.
            .accept_first_mouse(true)
            .visible(false)
            .build()?;

        let (position, size) = desktop::covering(monitor);
        window.set_position(position)?;
        window.set_size(size)?;
        window.set_ignore_cursor_events(true)?;
        window.show()?;
    }
    Ok(())
}

pub fn all(app: &AppHandle) -> Vec<WebviewWindow> {
    app.webview_windows()
        .into_iter()
        .filter(|(label, _)| label.starts_with(LABEL_PREFIX))
        .map(|(_, window)| window)
        .collect()
}

pub fn labels(app: &AppHandle) -> Vec<String> {
    all(app).iter().map(|w| w.label().to_owned()).collect()
}

fn label(index: usize) -> String {
    format!("{LABEL_PREFIX}{index}")
}

/// Labels of all overlays, including any still being created while the first ones load.
#[tauri::command]
pub fn overlay_labels(app: AppHandle) -> Vec<String> {
    let count = app.available_monitors().map_or(1, |m| m.len());
    (0..count).map(label).collect()
}

#[derive(Serialize)]
pub struct OverlayBounds {
    label: String,
    #[serde(flatten)]
    bounds: Bounds,
}

/// Where each overlay is on the desktop, for dragging the toolbar from one to another.
#[tauri::command]
pub fn overlay_bounds(app: AppHandle) -> Vec<OverlayBounds> {
    all(&app)
        .iter()
        .filter_map(|window| {
            Some(OverlayBounds {
                label: window.label().to_owned(),
                bounds: Bounds::of(window).ok()?,
            })
        })
        .collect()
}

/// Edges where system UI covers the overlay, so the toolbar can stay clear of it. macOS draws its
/// menu bar and Dock above the overlay, and Linux desktops may do the same with their panels.
#[tauri::command]
pub fn overlay_insets(window: WebviewWindow) -> Insets {
    // The overlay covers the Windows taskbar.
    if cfg!(windows) {
        return Insets::default();
    }
    match (Bounds::of(&window), window.current_monitor()) {
        (Ok(bounds), Ok(Some(monitor))) => bounds.insets_to(&Bounds::work_area(&monitor)),
        _ => Insets::default(),
    }
}

fn monitors_primary_first(app: &AppHandle) -> tauri::Result<Vec<Monitor>> {
    let mut monitors = app.available_monitors()?;
    if let Some(primary) = app.primary_monitor()?
        && let Some(index) = monitors
            .iter()
            .position(|m| m.position() == primary.position())
    {
        let primary = monitors.remove(index);
        monitors.insert(0, primary);
    }
    Ok(monitors)
}
