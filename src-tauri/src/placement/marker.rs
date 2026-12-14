use super::{capture, main_window, restore, Placement, Position};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

// Settings keeps a list of named points. The active one is a normal fixed lock.
#[derive(Clone, Serialize, Deserialize)]
pub struct Point {
    monitor: String,
    x: f64,
    y: f64,
}

impl From<Placement> for Point {
    fn from(p: Placement) -> Self {
        Self {
            monitor: p.monitor,
            x: p.x,
            y: p.y,
        }
    }
}

impl Point {
    pub(super) fn fixed(self) -> Result<Placement, String> {
        if self.monitor.is_empty()
            || self.monitor.len() > 256
            || !(0.0..=1.0).contains(&self.x)
            || !(0.0..=1.0).contains(&self.y)
        {
            return Err("Invalid snap point".into());
        }
        Ok(Placement {
            position: Position::Fixed,
            monitor: self.monitor,
            x: self.x,
            y: self.y,
        })
    }
}

#[tauri::command]
pub async fn show_marker(app: AppHandle, point: Option<Point>) -> Result<(), String> {
    if app.get_webview_window("marker").is_some() {
        return Err("A marker is already open".into());
    }
    let dock = main_window(&app)?;
    let start = match point {
        Some(p) => p.fixed()?,
        None => capture(&dock, Position::Fixed)
            .map_err(|e| e.to_string())?
            .ok_or("Dock position unavailable")?,
    };
    let size = dock
        .outer_size()
        .map_err(|e| e.to_string())?
        .to_logical::<f64>(dock.scale_factor().map_err(|e| e.to_string())?);
    let marker = WebviewWindowBuilder::new(&app, "marker", WebviewUrl::App("index.html".into()))
        .title("Lector · Snap point")
        .inner_size(size.width, size.height)
        .decorations(false)
        .visible(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(false)
        .transparent(true)
        .build()
        .map_err(|e| e.to_string())?;
    let result = restore(&marker, &start, None)
        .and_then(|_| marker.show())
        .and_then(|_| marker.set_focus());
    if result.is_err() || app.get_webview_window("settings").is_none() {
        let _ = marker.destroy();
        return Err("Could not position the marker".into());
    }
    Ok(())
}

#[tauri::command]
pub fn finish_marker(window: WebviewWindow, accept: bool) -> Result<(), String> {
    let point = if accept {
        Some(Point::from(
            capture(&window, Position::Fixed)
                .map_err(|e| e.to_string())?
                .ok_or("Could not capture marker")?,
        ))
    } else {
        None
    };
    let settings = window.app_handle().get_webview_window("settings");
    window.destroy().map_err(|e| e.to_string())?;
    if let Some(settings) = settings {
        settings
            .emit_to("settings", "marker-finished", point)
            .map_err(|e| e.to_string())?;
        let _ = settings.set_focus();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saved_point_is_an_exact_lock_and_rejects_invalid_coordinates() {
        let p = Point {
            monitor: "B".to_owned(),
            x: 0.375,
            y: 1.0,
        };
        let saved = p.clone().fixed().unwrap();
        assert_eq!(saved.position, Position::Fixed);
        assert_eq!(saved.monitor, "B");
        assert_eq!(saved.x, 0.375);
        assert!(Point {
            y: -1.,
            ..p.clone()
        }
        .fixed()
        .is_err());
        assert!(Point { x: f64::NAN, ..p }.fixed().is_err());
    }
}
