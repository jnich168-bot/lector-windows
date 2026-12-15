//! An independent flyout can use the space outside the dock's 40-pixel WebView.
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{
    Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent,
};
use tokio::sync::oneshot;

#[derive(Deserialize, Serialize, Clone)]
pub struct Choice {
    id: String,
    label: String,
}

#[derive(Clone, Serialize)]
pub struct Items {
    choices: Vec<Choice>,
    selected: String,
}

struct Request {
    data: Items,
    reply: oneshot::Sender<Option<String>>,
}
static CURRENT: Mutex<Option<Request>> = Mutex::new(None);

fn finish(id: Option<String>) {
    if let Ok(mut pending) = CURRENT.lock() {
        if let Some(request) = pending.take() {
            let value = id.filter(|id| request.data.choices.iter().any(|item| item.id == *id));
            let _ = request.reply.send(value);
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

fn place(dock: Rect, work: Rect, scale: f64, fraction: f64, count: usize) -> Rect {
    let px = |value: f64| (value * scale).round() as i32;
    let margin = px(6.);
    let left = work.x + margin;
    let right = work.x + work.w - margin;
    let top = work.y + margin;
    let bottom = work.y + work.h - margin;
    let above = (dock.y - margin).min(bottom);
    let below = (dock.y + dock.h + margin).max(top);
    let up = above - top >= bottom - below;
    let capacity = if up { above - top } else { bottom - below };
    let h = px(16. + 36. * count as f64).min(capacity).max(1);
    let w = px(316.).min(right - left).max(1);
    let button = dock.x + (dock.w as f64 * fraction.clamp(0., 1.)).round() as i32;
    let x = (button - w + px(28.)).clamp(left, (right - w).max(left));
    let y = if up { above - h } else { below };
    Rect { x, y, w, h }
}

fn bounds(window: &WebviewWindow, fraction: f64, count: usize) -> Result<Rect, &'static str> {
    let monitor = window.current_monitor().ok().flatten().ok_or("monitor")?;
    let area = monitor.work_area();
    let pos = window.outer_position().map_err(|_| "dock")?;
    let size = window.outer_size().map_err(|_| "dock")?;
    Ok(place(
        Rect {
            x: pos.x,
            y: pos.y,
            w: size.width as i32,
            h: size.height as i32,
        },
        Rect {
            x: area.position.x,
            y: area.position.y,
            w: area.size.width as i32,
            h: area.size.height as i32,
        },
        monitor.scale_factor(),
        fraction,
        count,
    ))
}

fn show(dock: &WebviewWindow, area: Rect) -> tauri::Result<()> {
    let app = dock.app_handle();
    let menu = if let Some(menu) = app.get_webview_window("picker") {
        menu
    } else {
        let menu = WebviewWindowBuilder::new(app, "picker", WebviewUrl::App("index.html".into()))
            .title("Lector · Choose player")
            .visible(false)
            .focused(false)
            .skip_taskbar(true)
            .always_on_top(true)
            .resizable(false)
            .decorations(false)
            .shadow(false)
            .transparent(true)
            .build()?;
        menu.on_window_event(|event| {
            if matches!(
                event,
                WindowEvent::Focused(false)
                    | WindowEvent::CloseRequested { .. }
                    | WindowEvent::Destroyed
            ) {
                finish(None);
            }
        });
        menu
    };
    menu.set_position(PhysicalPosition::new(area.x, area.y))?;
    menu.set_size(PhysicalSize::new(area.w as u32, area.h as u32))?;
    menu.emit_to("picker", "refresh-picker", ())?;
    menu.show()?;
    menu.set_focus()
}

#[tauri::command]
pub async fn choose_source(
    window: WebviewWindow,
    choices: Vec<Choice>,
    selected: String,
    fraction: f64,
) -> Result<Option<String>, &'static str> {
    if window.label() != "main"
        || !fraction.is_finite()
        || choices.is_empty()
        || choices.len() > 256
    {
        return Err("invalid menu");
    }
    let area = bounds(&window, fraction, choices.len())?;
    let (reply, rx) = oneshot::channel();
    {
        let mut current = CURRENT.lock().map_err(|_| "busy")?;
        if current.is_some() {
            return Ok(None);
        }
        *current = Some(Request {
            data: Items { choices, selected },
            reply,
        });
    }
    let opened = show(&window, area);
    if opened.is_err() {
        finish(None)
    }
    let result = rx.await;
    if let Some(menu) = window.app_handle().get_webview_window("picker") {
        let _ = menu.hide();
    }
    opened.map_err(|_| "open")?;
    result.map_err(|_| "closed")
}

#[tauri::command]
pub fn picker_data(window: WebviewWindow) -> Option<Items> {
    if window.label() != "picker" {
        return None;
    }
    CURRENT.lock().ok()?.as_ref().map(|r| r.data.clone())
}

#[tauri::command]
pub fn picker_done(window: WebviewWindow, id: Option<String>) {
    if window.label() == "picker" {
        finish(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opens_above_taskbar_and_below_top_dock_on_offset_screen() {
        let work = Rect {
            x: -2560,
            y: -360,
            w: 2560,
            h: 1380,
        };
        let dock = Rect {
            x: -1050,
            y: 1020,
            w: 630,
            h: 60,
        };
        let menu = place(dock, work, 1.5, 0.8, 4);
        assert_eq!((menu.x, menu.y + menu.h, menu.h), (-978, 1011, 240));
        let upper = place(Rect { y: -360, ..dock }, work, 1.5, 0.8, 4);
        assert_eq!(upper.y, -291);
    }
    #[test]
    fn long_menus_are_scrollable_and_inside_work_area() {
        let work = Rect {
            x: 0,
            y: 0,
            w: 1280,
            h: 680,
        };
        for x in [-30, 0, 860, 910] {
            for y in [0, 320, 680] {
                let r = place(
                    Rect {
                        x,
                        y,
                        w: 420,
                        h: 40,
                    },
                    work,
                    1.25,
                    0.85,
                    80,
                );
                assert!(r.x >= 0 && r.x + r.w <= 1280 && r.y >= 0 && r.y + r.h <= 680);
                assert!(r.y + r.h <= y || r.y >= y + 40);
            }
        }
    }
}
