use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    WindowEvent,
};

mod browser;
pub mod media;
mod placement;
mod source_menu;
#[cfg(all(windows, not(feature = "store")))]
mod startup;
#[cfg(all(windows, feature = "direct-update", not(feature = "store")))]
mod updates;
#[cfg(windows)]
mod visibility;
#[cfg(windows)]
mod webview_frame;

#[tauri::command]
async fn open_settings(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("settings") {
        return show_window(&window);
    }
    let window = WebviewWindowBuilder::new(&app, "settings", WebviewUrl::App("index.html".into()))
        .title("Lector · Dock settings")
        .inner_size(516., 456.)
        .center()
        .decorations(false)
        .resizable(false)
        .transparent(true)
        .theme(Some(tauri::Theme::Dark))
        .effects(
            tauri::window::EffectsBuilder::new()
                .effect(tauri::window::Effect::Acrylic)
                .color(tauri::window::Color(18, 20, 26, 155))
                .build(),
        )
        .build()
        .map_err(|e| e.to_string())?;
    show_window(&window)
}

#[tauri::command]
fn set_mode(app: AppHandle, keep_visible: bool, reveal: bool) -> Result<(), String> {
    let dock = app.get_webview_window("main").ok_or("Missing dock")?;
    dock.set_always_on_top(keep_visible)
        .map_err(|e| e.to_string())?;
    // Closing settings from the tray should leave a deliberately hidden dock alone.
    if reveal {
        dock.show().map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn show_window(window: &WebviewWindow) -> Result<(), String> {
    window
        .unminimize()
        .and_then(|_| window.show())
        .and_then(|_| window.set_focus())
        .map_err(|e| e.to_string())
}

fn anchor(window: &WebviewWindow) -> tauri::Result<()> {
    if let Some(monitor) = window.current_monitor()? {
        let work = monitor.work_area();
        let bottom = work.position.y + work.size.height as i32;
        let band = monitor.position().y + monitor.size().height as i32 - bottom;
        let height = window.outer_size()?.height as i32;
        let pad = (4.0 * monitor.scale_factor()).round() as i32;
        let y = if band >= height {
            bottom + (band - height) / 2
        } else {
            bottom - height - pad
        };
        window.set_position(PhysicalPosition::new(work.position.x + pad, y))?;
    }
    Ok(())
}

pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(all(windows, feature = "direct-update", not(feature = "store")))]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    #[cfg(windows)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| {
        // A pinned shortcut should reveal the hidden dock or its open setup window.
        if let Some(window) = app
            .get_webview_window("settings")
            .or_else(|| app.get_webview_window("main"))
        {
            let _ = show_window(&window);
        }
    }));
    #[cfg(windows)]
    let builder = builder.on_page_load(|webview, page| {
        if page.event() == tauri::webview::PageLoadEvent::Finished {
            webview_frame::refresh(&webview.window());
        }
    });
    builder
        .manage(media::MediaState::default())
        .invoke_handler(tauri::generate_handler![
            browser::browser_library,
            browser::browser_window,
            source_menu::choose_source,
            source_menu::picker_data,
            source_menu::picker_done,
            open_settings,
            set_mode,
            placement::placement_info,
            placement::set_placement,
            placement::marker::show_marker,
            placement::marker::finish_marker,
            media::media_sessions,
            media::media_control,
        ])
        .on_window_event(|window, event| {
            #[cfg(windows)]
            if matches!(
                event,
                WindowEvent::Resized(_)
                    | WindowEvent::ScaleFactorChanged { .. }
                    | WindowEvent::Focused(true)
            ) {
                webview_frame::refresh(window);
            }
            if window.label() == "marker" {
                if matches!(event, WindowEvent::CloseRequested { .. }) {
                    let _ = window.emit_to("settings", "marker-finished", ());
                }
                return;
            }
            if window.label() == "settings" {
                if matches!(event, WindowEvent::Destroyed) {
                    if let Some(marker) = window.app_handle().get_webview_window("marker") {
                        let _ = marker.destroy();
                    }
                    let _ = window.emit_to("main", "settings-closed", ());
                }
                return;
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .setup(|app| {
            let dock = app.get_webview_window("main").expect("missing dock window");
            placement::init(&dock)?;
            #[cfg(windows)]
            visibility::watch(&dock);

            let toggle = MenuItem::with_id(app, "toggle", "Play / Pause", true, None::<&str>)?;
            let settings =
                MenuItem::with_id(app, "settings", "Dock settings…", true, None::<&str>)?;
            let show = MenuItem::with_id(app, "show", "Show dock", true, None::<&str>)?;
            let reset = MenuItem::with_id(app, "reset", "Return to taskbar", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit Lector", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle, &settings, &show, &reset])?;
            #[cfg(all(windows, not(feature = "store")))]
            let startup_item = tauri::menu::CheckMenuItem::with_id(
                app,
                "startup",
                "Start with Windows",
                true,
                startup::enabled(),
                None::<&str>,
            )?;
            #[cfg(all(windows, not(feature = "store")))]
            menu.append(&startup_item)?;
            #[cfg(all(windows, feature = "direct-update", not(feature = "store")))]
            let update_item = updates::setup(app.handle(), &menu)?;
            menu.append(&quit)?;

            TrayIconBuilder::with_id("lector-windows")
                .icon(
                    app.default_window_icon()
                        .cloned()
                        .expect("missing tray icon"),
                )
                .menu(&menu)
                .show_menu_on_left_click(false)
                .tooltip("Lector")
                .on_menu_event(move |app, event| {
                    if let Some(dock) = app.get_webview_window("main") {
                        match event.id.as_ref() {
                            "settings" => {
                                let _ = dock.emit_to("main", "tray-settings", ());
                            }
                            "quit" => {
                                let _ = placement::save(&dock);
                                app.exit(0);
                            }
                            #[cfg(all(windows, feature = "direct-update", not(feature = "store")))]
                            "check-update" => updates::check(app.clone(), true),
                            #[cfg(all(windows, feature = "direct-update", not(feature = "store")))]
                            "auto-update" => updates::toggle(app, &update_item),
                            #[cfg(all(windows, not(feature = "store")))]
                            "startup" => {
                                if let Err(error) = startup::set(!startup::enabled()) {
                                    eprintln!("Could not change Windows startup: {error}");
                                    let _ = show_window(&dock);
                                    let _ = dock.emit_to("main", "startup-error", ());
                                }
                                let _ = startup_item.set_checked(startup::enabled());
                            }
                            "show" => {
                                let _ = show_window(&dock);
                            }
                            "reset" => {
                                let _ = placement::reset(&dock);
                                let _ = show_window(&dock);
                            }
                            "toggle" => {
                                let _ = dock.emit_to("main", "tray-play-pause", ());
                            }
                            _ => {}
                        }
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        if let Some(dock) = tray.app_handle().get_webview_window("main") {
                            if dock.is_visible().unwrap_or(false) {
                                let _ = dock.hide();
                            } else {
                                let _ = show_window(&dock);
                            }
                        }
                    }
                })
                .build(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Lector");
}
