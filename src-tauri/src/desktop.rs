//! Desktop coordinates that can be compared between monitors with different scale factors.
//!
//! Windows and Linux arrange monitors in physical pixels. macOS arranges them in points, but Tauri
//! multiplies those by a scale factor: a window's or monitor's by its own, the cursor's by the
//! primary monitor's. This module undoes that, so everything here is in the unit the OS uses.

use serde::Serialize;
use tauri::{AppHandle, Monitor, PhysicalPosition, PhysicalSize, Position, Size, WebviewWindow};

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// A window's or monitor's area on the desktop.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Bounds {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    /// Desktop units per CSS pixel.
    scale: f64,
}

/// Distance from each edge of an overlay, in CSS pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Insets {
    top: f64,
    right: f64,
    bottom: f64,
    left: f64,
}

impl Bounds {
    pub fn of(window: &WebviewWindow) -> tauri::Result<Self> {
        let scale_factor = window.scale_factor()?;
        Ok(Self::new(
            window.outer_position()?,
            window.outer_size()?,
            scale_factor,
            unit(scale_factor),
        ))
    }

    /// The part of a monitor not taken up by system UI such as the macOS menu bar and Dock.
    pub fn work_area(monitor: &Monitor) -> Self {
        let area = monitor.work_area();
        let scale_factor = monitor.scale_factor();
        Self::new(area.position, area.size, scale_factor, unit(scale_factor))
    }

    fn new(
        position: PhysicalPosition<i32>,
        size: PhysicalSize<u32>,
        scale_factor: f64,
        unit: f64,
    ) -> Self {
        Self {
            x: f64::from(position.x) / unit,
            y: f64::from(position.y) / unit,
            width: f64::from(size.width) / unit,
            height: f64::from(size.height) / unit,
            scale: scale_factor / unit,
        }
    }

    pub fn contains(&self, point: Point) -> bool {
        point.x >= self.x
            && point.y >= self.y
            && point.x < self.x + self.width
            && point.y < self.y + self.height
    }

    /// Converts a desktop point to CSS pixels from the top-left corner.
    pub fn to_css(self, point: Point) -> Point {
        Point {
            x: (point.x - self.x) / self.scale,
            y: (point.y - self.y) / self.scale,
        }
    }

    pub fn insets_to(&self, inner: &Self) -> Insets {
        let css = |distance: f64| distance.max(0.0) / self.scale;
        Insets {
            top: css(inner.y - self.y),
            right: css(self.x + self.width - inner.x - inner.width),
            bottom: css(self.y + self.height - inner.y - inner.height),
            left: css(inner.x - self.x),
        }
    }
}

/// Converts a position from `AppHandle::cursor_position` to desktop units.
pub fn from_cursor(app: &AppHandle, cursor: PhysicalPosition<f64>) -> tauri::Result<Point> {
    let unit = if cfg!(target_os = "macos") {
        app.primary_monitor()?.map_or(1.0, |m| m.scale_factor())
    } else {
        1.0
    };
    Ok(Point {
        x: cursor.x / unit,
        y: cursor.y / unit,
    })
}

/// Position and size for a window that should cover a monitor.
pub fn covering(monitor: &Monitor) -> (Position, Size) {
    let (position, size) = (*monitor.position(), *monitor.size());
    if cfg!(target_os = "macos") {
        // Tauri would convert physical pixels using the monitor the window is on before the move.
        let scale_factor = monitor.scale_factor();
        (
            position.to_logical::<f64>(scale_factor).into(),
            size.to_logical::<f64>(scale_factor).into(),
        )
    } else {
        // Physical pixels avoid offsets on mixed-DPI setups.
        (position.into(), size.into())
    }
}

/// Physical pixels, as reported by Tauri, per desktop unit.
fn unit(scale_factor: f64) -> f64 {
    if cfg!(target_os = "macos") {
        scale_factor
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 1512x982 Retina MacBook, as Tauri reports it on macOS.
    fn retina_macbook() -> Bounds {
        Bounds::new((0, 0).into(), (3024, 1964).into(), 2.0, 2.0)
    }

    #[test]
    fn finds_the_cursor_on_a_mac_screen_with_another_scale_factor() {
        let external = Bounds::new((1512, 0).into(), (1920, 1080).into(), 1.0, 1.0);
        let cursor = Point {
            x: 2000.0,
            y: 500.0,
        };
        assert!(!retina_macbook().contains(cursor));
        assert!(external.contains(cursor));
        assert_eq!(external.to_css(cursor), Point { x: 488.0, y: 500.0 });
    }

    #[test]
    fn finds_the_cursor_on_a_windows_screen_with_another_scale_factor() {
        let external = Bounds::new((2560, -360).into(), (3840, 2160).into(), 1.5, 1.0);
        let cursor = Point { x: 2860.0, y: 0.0 };
        assert!(external.contains(cursor));
        assert_eq!(external.to_css(cursor), Point { x: 200.0, y: 240.0 });
    }

    #[test]
    fn insets_leave_out_the_menu_bar_and_dock() {
        let work_area = Bounds::new((0, 66).into(), (3024, 1758).into(), 2.0, 2.0);
        let insets = retina_macbook().insets_to(&work_area);
        assert_eq!(
            insets,
            Insets {
                top: 33.0,
                right: 0.0,
                bottom: 70.0,
                left: 0.0,
            }
        );
    }
}
