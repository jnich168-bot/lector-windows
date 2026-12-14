use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::{AppHandle, Manager, Wry};
use tauri_plugin_updater::UpdaterExt;
use windows::core::PCWSTR;
use windows::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, IDYES, MB_DEFBUTTON2, MB_ICONINFORMATION, MB_OK, MB_YESNO,
};

static CHECKING: AtomicBool = AtomicBool::new(false);

fn message(text: &str, question: bool) -> bool {
    let title = windows::core::w!("Lector updates");
    let body: Vec<u16> = text.encode_utf16().chain([0]).collect();
    let style = if question {
        MB_YESNO | MB_DEFBUTTON2
    } else {
        MB_OK
    };
    // These strings stay alive until the blocking system dialog returns.
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(body.as_ptr()),
            title,
            style | MB_ICONINFORMATION,
        ) == IDYES
    }
}

fn enabled(app: &AppHandle) -> bool {
    app.path()
        .app_config_dir()
        .is_ok_and(|p| matches!(p.join("disable-updates").try_exists(), Ok(false)))
}

pub fn toggle(app: &AppHandle, item: &CheckMenuItem<Wry>) {
    let result = app
        .path()
        .app_config_dir()
        .map_err(std::io::Error::other)
        .and_then(|dir| {
            std::fs::create_dir_all(&dir)?;
            let marker = dir.join("disable-updates");
            if enabled(app) {
                std::fs::write(marker, [])
            } else {
                std::fs::remove_file(marker)
            }
        });
    let _ = item.set_checked(enabled(app));
    if result.is_err() {
        message("Could not save the update preference.", false);
    }
}

pub fn setup(app: &AppHandle, menu: &Menu<Wry>) -> tauri::Result<CheckMenuItem<Wry>> {
    let auto = CheckMenuItem::with_id(
        app,
        "auto-update",
        "Check automatically",
        true,
        enabled(app),
        None::<&str>,
    )?;
    menu.append(&auto)?;
    menu.append(&MenuItem::with_id(
        app,
        "check-update",
        "Check for updates…",
        true,
        None::<&str>,
    )?)?;
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(30)).await;
        loop {
            if enabled(&handle) {
                check(handle.clone(), false);
            }
            tokio::time::sleep(Duration::from_secs(86400)).await;
        }
    });
    Ok(auto)
}

fn allowed(version: &str, url: &str) -> bool {
    version.split('.').count() == 3
        && version.split('.').all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        && url == format!("https://github.com/jnich168-bot/lector-windows/releases/download/v{version}/Lector-Setup.exe")
}

pub fn check(app: AppHandle, manual: bool) {
    if CHECKING.swap(true, Ordering::AcqRel) {
        return;
    }
    tauri::async_runtime::spawn(async move {
        if run(&app, manual).await.is_err() && manual {
            message(
                "Couldn't verify an update. Check your connection and try again later.",
                false,
            );
        }
        CHECKING.store(false, Ordering::Release);
    });
}

async fn run(
    app: &AppHandle,
    manual: bool,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let updater = app
        .updater_builder()
        .timeout(Duration::from_secs(60))
        .build()?;
    let Some(update) = updater.check().await? else {
        if manual {
            message("Lector is up to date.", false);
        }
        return Ok(());
    };
    if !allowed(&update.version, update.download_url.as_str()) {
        return Err("Unexpected update address".into());
    }
    if !manual && !enabled(app) {
        return Ok(());
    }
    if !message(
        &format!(
            "Lector {} is available. Download it and restart Lector now?",
            update.version
        ),
        true,
    ) {
        return Ok(());
    }
    // Tauri checks the detached signature against the bundled public key before installation.
    let result = update.download(|_, _| {}, || {}).await.and_then(|bytes| {
        if let Some(dock) = app.get_webview_window("main") {
            let _ = crate::placement::save(&dock);
        }
        update.install(bytes)
    });
    if result.is_err() {
        message(
            "The update could not be verified or installed. Try again from the tray.",
            false,
        );
    }
    Ok(())
}

#[test]
fn accepts_only_the_official_versioned_installer() {
    let url =
        "https://github.com/jnich168-bot/lector-windows/releases/download/v3.2.0/Lector-Setup.exe";
    assert!(allowed("3.2.0", url));
    assert!(!allowed("3.2.1", url));
    assert!(!allowed("3.2.0", &url.replace("github.com", "example.org")));
    assert!(!allowed("3.2.0", &format!("{url}?other")));
    assert!(!allowed("3.2.0-rc.1", url));
}
