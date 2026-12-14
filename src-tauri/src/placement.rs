pub mod marker;
mod taskbar;

use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::PathBuf,
    sync::{mpsc, Mutex},
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, Monitor, PhysicalPosition, WebviewWindow, WindowEvent};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Position {
    #[default]
    Free,
    Fixed,
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl Position {
    fn anchor(self) -> Option<(f64, f64)> {
        match self {
            Self::Free | Self::Fixed => None,
            Self::TopLeft => Some((0., 0.)),
            Self::TopCenter => Some((0.5, 0.)),
            Self::TopRight => Some((1., 0.)),
            Self::BottomLeft => Some((0., 1.)),
            Self::BottomCenter => Some((0.5, 1.)),
            Self::BottomRight => Some((1., 1.)),
        }
    }
}

// Keep the original fractional coordinates for free and fixed positions, including
// positions directly on the taskbar. Bottom anchors prefer unoccupied taskbar space.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Placement {
    #[serde(default)]
    position: Position,
    monitor: String,
    x: f64,
    y: f64,
}

struct Preferences {
    saved: Mutex<Option<Placement>>,
    recheck: mpsc::SyncSender<()>,
}

fn saved(app: &AppHandle) -> Option<Placement> {
    app.state::<Preferences>().saved.lock().unwrap().clone()
}

fn locked(app: &AppHandle) -> Option<Placement> {
    saved(app).filter(|p| p.position != Position::Free)
}

#[derive(Serialize)]
pub struct PlacementInfo {
    position: Position,
    monitor: String,
    monitors: Vec<Display>,
    fixed: Option<marker::Point>,
}

#[derive(Serialize)]
struct Display {
    id: String,
    label: String,
}

fn path(dock: &WebviewWindow) -> tauri::Result<PathBuf> {
    Ok(dock.path().app_config_dir()?.join("dock-position.json"))
}

fn fraction(position: i32, origin: i32, screen: u32, window: u32) -> f64 {
    let travel = screen.saturating_sub(window).max(1);
    ((position - origin) as f64 / travel as f64).clamp(0., 1.)
}

fn coordinate(fraction: f64, origin: i32, screen: u32, window: u32) -> i32 {
    origin + (fraction.clamp(0., 1.) * screen.saturating_sub(window) as f64).round() as i32
}

fn anchored(edge: f64, origin: i32, screen: u32, window: u32, scale: f64) -> i32 {
    let travel = screen.saturating_sub(window);
    let pad = ((8. * scale).round() as u32).min(travel / 2);
    coordinate(edge, origin + pad as i32, travel - 2 * pad, 0)
}

fn capture(dock: &WebviewWindow, position: Position) -> tauri::Result<Option<Placement>> {
    if dock.is_minimized()? {
        return Ok(None);
    }
    let Some(monitor) = dock.current_monitor()? else {
        return Ok(None);
    };
    let Some(name) = monitor.name() else {
        return Ok(None);
    };
    let pos = dock.outer_position()?;
    if pos.x == -32000 || pos.y == -32000 {
        return Ok(None);
    }
    let size = dock.outer_size()?;
    Ok(Some(Placement {
        position,
        monitor: name.clone(),
        x: fraction(
            pos.x,
            monitor.position().x,
            monitor.size().width,
            size.width,
        ),
        y: fraction(
            pos.y,
            monitor.position().y,
            monitor.size().height,
            size.height,
        ),
    }))
}

fn store(dock: &WebviewWindow, placement: Placement) -> tauri::Result<()> {
    if saved(dock.app_handle()).as_ref() != Some(&placement) {
        fs::create_dir_all(dock.path().app_config_dir()?)?;
        fs::write(path(dock)?, serde_json::to_vec(&placement)?)?;
        *dock.state::<Preferences>().saved.lock().unwrap() = Some(placement);
    }
    Ok(())
}

pub fn save(dock: &WebviewWindow) -> tauri::Result<()> {
    // A move from Windows (including monitor removal) must never replace a lock.
    if locked(dock.app_handle()).is_some() {
        return Ok(());
    }
    if let Some(current) = capture(dock, Position::Free)? {
        store(dock, current)?;
    }
    Ok(())
}

fn target(
    dock: &WebviewWindow,
    saved: &Placement,
    monitor: &Monitor,
    bar: Option<&taskbar::Layout>,
) -> tauri::Result<PhysicalPosition<i32>> {
    let scale = monitor.scale_factor();
    let size = dock
        .outer_size()?
        .to_logical::<f64>(dock.scale_factor()?)
        .to_physical::<u32>(scale);
    let (x, y) = if let Some((x, y)) = saved.position.anchor() {
        if y == 1. {
            if let Some(point) = bar.and_then(|b| b.target(monitor, size, x)) {
                return Ok(point);
            }
        }
        let work = monitor.work_area();
        (
            anchored(x, work.position.x, work.size.width, size.width, scale),
            anchored(y, work.position.y, work.size.height, size.height, scale),
        )
    } else {
        (
            coordinate(
                saved.x,
                monitor.position().x,
                monitor.size().width,
                size.width,
            ),
            coordinate(
                saved.y,
                monitor.position().y,
                monitor.size().height,
                size.height,
            ),
        )
    };
    Ok(PhysicalPosition::new(x, y))
}

fn display<'a>(monitors: &'a [Monitor], saved: &Placement) -> Option<&'a Monitor> {
    monitors
        .iter()
        .find(|m| m.name() == Some(&saved.monitor))
        .or(monitors.first())
}

fn inspect_taskbar(app: &AppHandle, saved: &Placement) -> Option<taskbar::Layout> {
    if saved.position.anchor()?.1 != 1. {
        return None;
    }
    let monitors = app.available_monitors().ok()?;
    taskbar::Layout::inspect(display(&monitors, saved)?)
}

fn restore(
    dock: &WebviewWindow,
    saved: &Placement,
    bar: Option<&taskbar::Layout>,
) -> tauri::Result<()> {
    if dock.is_minimized()? {
        return Ok(());
    }
    let monitors = dock.available_monitors()?;
    // The fallback is temporary. Reconnecting the preferred monitor puts the
    // dock back without another trip to Settings.
    if let Some(monitor) = display(&monitors, saved) {
        let desired = target(dock, saved, monitor, bar)?;
        if dock.outer_position()? != desired {
            dock.set_position(desired)?;
        }
    }
    Ok(())
}

fn main_window(app: &AppHandle) -> Result<WebviewWindow, String> {
    app.get_webview_window("main")
        .ok_or_else(|| "Dock unavailable".to_owned())
}

#[tauri::command]
pub fn placement_info(app: AppHandle) -> Result<PlacementInfo, String> {
    let dock = main_window(&app)?;
    let mut monitors: Vec<_> = dock
        .available_monitors()
        .map_err(|e| e.to_string())?
        .iter()
        .enumerate()
        .filter_map(|(index, m)| {
            let id = m.name()?;
            let number = id
                .strip_prefix(r"\\.\DISPLAY")
                .and_then(|n| n.parse::<usize>().ok())
                .unwrap_or(index + 1);
            Some(Display {
                id: id.clone(),
                label: format!(
                    "Display {number} · {} × {}",
                    m.size().width,
                    m.size().height
                ),
            })
        })
        .collect();
    let (position, monitor) = if let Some(lock) = locked(&app) {
        if !monitors.iter().any(|m| m.id == lock.monitor) {
            monitors.push(Display {
                id: lock.monitor.clone(),
                label: "Disconnected display".into(),
            });
        }
        (lock.position, lock.monitor)
    } else {
        let current = dock.current_monitor().map_err(|e| e.to_string())?;
        (
            Position::Free,
            current.and_then(|m| m.name().cloned()).unwrap_or_default(),
        )
    };
    Ok(PlacementInfo {
        position,
        monitor,
        monitors,
        fixed: locked(&app)
            .filter(|p| p.position == Position::Fixed)
            .map(Into::into),
    })
}

fn change(dock: &WebviewWindow, position: Position, monitor: String) -> tauri::Result<()> {
    let placement = if let Some((x, y)) = position.anchor() {
        if !dock
            .available_monitors()?
            .iter()
            .any(|m| m.name() == Some(&monitor))
            && locked(dock.app_handle()).is_none_or(|p| p.monitor != monitor)
        {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Display unavailable").into());
        }
        Placement {
            position,
            monitor,
            x,
            y,
        }
    } else {
        capture(dock, position)?
            .ok_or_else(|| io::Error::other("Show the dock to save its current position"))?
    };
    store(dock, placement.clone())?;
    if let Some((_, y)) = position.anchor() {
        if y == 1. {
            let _ = dock.state::<Preferences>().recheck.try_send(());
        } else {
            restore(dock, &placement, None)?;
        }
    }
    dock.emit_to("main", "placement-changed", position)
}

#[tauri::command]
pub fn set_placement(
    app: AppHandle,
    position: Position,
    monitor: String,
    point: Option<marker::Point>,
) -> Result<(), String> {
    let dock = main_window(&app)?;
    if let Some(point) = point {
        if position != Position::Fixed {
            return Err("Choose a fixed position".into());
        }
        let placement = point.fixed()?;
        restore(&dock, &placement, None).map_err(|e| e.to_string())?;
        store(&dock, placement).map_err(|e| e.to_string())?;
        return dock
            .emit_to("main", "placement-changed", position)
            .map_err(|e| e.to_string());
    }
    change(&dock, position, monitor).map_err(|e| e.to_string())
}

pub fn reset(dock: &WebviewWindow) -> tauri::Result<()> {
    dock.unminimize()?;
    super::anchor(dock)?;
    change(dock, Position::Free, String::new())
}

pub fn init(dock: &WebviewWindow) -> tauri::Result<()> {
    let initial: Option<Placement> = fs::read(path(dock)?)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok());
    let (tx, rx) = mpsc::sync_channel(1);
    dock.manage(Preferences {
        saved: Mutex::new(initial.clone()),
        recheck: tx.clone(),
    });
    if initial
        .as_ref()
        .is_none_or(|p| restore(dock, p, None).is_err())
    {
        super::anchor(dock)?;
    }

    // Coalesce motion and DPI events. A taskbar resize or display reconnect may
    // generate no event on this window, so recheck active locks while idle.
    if initial
        .as_ref()
        .is_some_and(|p| matches!(p.position.anchor(), Some((_, 1.))))
    {
        let _ = tx.try_send(());
    }
    let app = dock.app_handle().clone();
    std::thread::spawn(move || loop {
        match rx.recv_timeout(Duration::from_secs(3)) {
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if locked(&app).is_none() {
                    continue;
                }
            }
            Ok(()) => while rx.recv_timeout(Duration::from_millis(180)).is_ok() {},
        }
        let before = locked(&app);
        let bar = before
            .as_ref()
            .and_then(|placement| inspect_taskbar(&app, placement));
        let handle = app.clone();
        if app
            .run_on_main_thread(move || {
                if let Some(window) = handle.get_webview_window("main") {
                    // A slow Explorer query must not override a newer setting.
                    if locked(&handle) != before {
                        return;
                    }
                    let result = match before {
                        Some(p) => restore(&window, &p, bar.as_ref()),
                        None => save(&window),
                    };
                    if let Err(error) = result {
                        eprintln!("Could not update dock position: {error}");
                    }
                }
            })
            .is_err()
        {
            break;
        }
    });
    dock.on_window_event(move |event| {
        if matches!(
            event,
            WindowEvent::Moved(_)
                | WindowEvent::Resized(_)
                | WindowEvent::ScaleFactorChanged { .. }
        ) {
            let _ = tx.try_send(());
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_placements_restore_as_free() {
        let old: Placement = serde_json::from_str(r#"{"monitor":"A","x":0.25,"y":1}"#).unwrap();
        assert_eq!(old.position, Position::Free);
        assert_eq!(old.x, 0.25);
    }

    #[test]
    fn all_lock_modes_round_trip_and_unknown_modes_are_rejected() {
        for name in [
            "free",
            "fixed",
            "top-left",
            "top-center",
            "top-right",
            "bottom-left",
            "bottom-center",
            "bottom-right",
        ] {
            let json = serde_json::json!({"monitor": "A", "position": name, "x": 0.25, "y": 1.0});
            let placement: Placement = serde_json::from_value(json.clone()).unwrap();
            assert_eq!(serde_json::to_value(placement).unwrap(), json);
        }
        assert!(serde_json::from_str::<Position>(r#""right""#).is_err());
    }

    #[test]
    fn exact_position_on_a_monitor_left_of_primary() {
        let x = fraction(-824, -3840, 3840, 630);
        assert_eq!(coordinate(x, -3840, 3840, 630), -824);
        assert_eq!(coordinate(x, 0, 3840, 630), 3016);
    }

    #[test]
    fn edges_follow_resolution_and_dpi_without_falling_off_screen() {
        let bottom = fraction(2100, 0, 2160, 60);
        assert_eq!(coordinate(bottom, 0, 1080, 40), 1040);
        assert_eq!(coordinate(-0.2, -1920, 1920, 420), -1920);
        assert_eq!(coordinate(2., 0, 1920, 420), 1500);
        assert_eq!(coordinate(0.5, 20, 400, 420), 20);
    }

    #[test]
    fn corner_respects_work_area_and_scaled_inset() {
        let (x, y) = Position::BottomRight.anchor().unwrap();
        assert_eq!(anchored(x, -2560, 2560, 630, 1.5), -642);
        assert_eq!(anchored(y, -100, 1380, 60, 1.5), 1208);
        assert_eq!(anchored(y, 0, 1040, 40, 1.), 992);
        assert_eq!(anchored(0., 48, 1872, 420, 1.), 56);
        assert_eq!(anchored(0.5, -1920, 1920, 420, 1.), -1170);
        assert_eq!(anchored(1., -500, 400, 420, 1.), -500);
    }
}
