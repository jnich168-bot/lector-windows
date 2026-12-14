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

const DOWNLOAD: &str = "https://github.com/jnich168-bot/lector-windows/releases/download";

fn numeric_version(version: &str) -> Option<[u16; 3]> {
    let mut parts = version.split('.');
    let numbers = [
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ];
    let [major, minor, patch] = numbers;
    (format!("{major}.{minor}.{patch}") == version).then_some(numbers)
}

fn allowed(version: &str, url: &str, tag: &str) -> bool {
    numeric_version(version).is_some()
        && (tag == format!("v{version}")
            || (cfg!(feature = "beta") && tag == format!("v{version}-beta")))
        && url == format!("{DOWNLOAD}/{tag}/Lector-Setup.exe")
}

// GitHub's "latest" endpoint excludes prereleases. Only beta installations
// consult the public list. Construct URLs locally and pin the chosen version.
#[cfg(feature = "beta")]
#[derive(serde::Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
}

#[cfg(feature = "beta")]
fn newest(releases: &[Release]) -> Option<&str> {
    releases
        .iter()
        .filter_map(|release| {
            if release.draft {
                return None;
            }
            let tag = release.tag_name.as_str();
            let suffix = if release.prerelease { "-beta" } else { "" };
            let version = numeric_version(tag.strip_prefix('v')?.strip_suffix(suffix)?)?;
            Some((version, !release.prerelease, tag))
        })
        .max()
        .map(|(_, _, tag)| tag)
}

#[cfg(feature = "beta")]
async fn beta_target() -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let bytes = reqwest::Client::builder()
        .user_agent("Lector-Windows")
        .timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .build()?
        .get("https://api.github.com/repos/jnich168-bot/lector-windows/releases?per_page=100")
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;
    let releases: Vec<Release> = serde_json::from_slice(&bytes)?;
    Ok(newest(&releases).ok_or("No public release")?.to_owned())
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
    let builder = app.updater_builder().timeout(Duration::from_secs(60));
    #[cfg(feature = "beta")]
    let tag = beta_target().await?;
    #[cfg(feature = "beta")]
    let builder = builder.endpoints(vec![format!("{DOWNLOAD}/{tag}/latest.json").parse()?])?;
    let updater = builder.build()?;
    let Some(update) = updater.check().await? else {
        if manual {
            message("Lector is up to date.", false);
        }
        return Ok(());
    };
    #[cfg(not(feature = "beta"))]
    let tag = format!("v{}", update.version);
    if !allowed(&update.version, update.download_url.as_str(), &tag) {
        return Err("Unexpected update address".into());
    }
    if !manual && !enabled(app) {
        return Ok(());
    }
    let label = if tag.ends_with("-beta") {
        " beta is available. Windows cannot verify its publisher. Lector will check the update signature."
    } else {
        " is available."
    };
    if !message(
        &format!(
            "Lector {}{label} Download it and restart Lector now?",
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
    let tag = "v3.2.0";
    assert!(allowed("3.2.0", url, tag));
    assert!(!allowed("3.2.1", url, tag));
    assert!(!allowed(
        "3.2.0",
        &url.replace("github.com", "example.org"),
        tag
    ));
    assert!(!allowed("3.2.0", &format!("{url}?other"), tag));
    assert!(!allowed("3.2.0-rc.1", url, tag));
    let beta = url.replace(tag, "v3.2.0-beta");
    assert!(!allowed("3.2.0", &beta, tag));
    assert!(!allowed("3.2.0", url, "v3.2.0-beta"));
    assert_eq!(
        allowed("3.2.0", &beta, "v3.2.0-beta"),
        cfg!(feature = "beta")
    );
}

#[cfg(all(test, feature = "beta"))]
#[test]
fn beta_uses_only_published_versioned_tags_and_can_move_to_stable() {
    let release = |tag: &str, draft, prerelease| Release {
        tag_name: tag.into(),
        draft,
        prerelease,
    };
    let mut list = vec![
        release("v9.0.0-beta", true, true),
        release("v8.0.0-rc", false, true),
        release("v7.0.0-beta", false, false),
        release("v6.0.0", false, true),
        release("v5.0.0/other", false, false),
    ];
    assert_eq!(newest(&list), None);
    list.push(release("v3.10.0-beta", false, true));
    list.push(release("v3.9.0", false, false));
    assert_eq!(newest(&list), Some("v3.10.0-beta"));
    list.push(release("v3.10.1", false, false));
    assert_eq!(newest(&list), Some("v3.10.1"));
}
