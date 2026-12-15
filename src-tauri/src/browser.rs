//! Browser chrome only. No scripts, credentials, page text, or saved tab history.
use serde::Deserialize;
use std::{
    path::PathBuf,
    process::Command,
    sync::Mutex,
    time::{Duration, Instant},
};
use windows::{
    core::{w, BOOL, PWSTR},
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM},
        System::{
            Com::{
                CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
                COINIT_MULTITHREADED,
            },
            Threading::{
                OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
                PROCESS_QUERY_LIMITED_INFORMATION,
            },
            Variant::VARIANT,
        },
        UI::{
            Accessibility::{
                CUIAutomation, IUIAutomation, IUIAutomationElement, IUIAutomationInvokePattern,
                IUIAutomationSelectionItemPattern, TreeScope_Descendants,
                UIA_AutomationIdPropertyId, UIA_InvokePatternId, UIA_SelectionItemPatternId,
                UIA_TabItemControlTypeId,
            },
            Shell::ShellExecuteW,
            WindowsAndMessaging::{
                EnumWindows, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
                IsWindowVisible, SetForegroundWindow, ShowWindowAsync, SW_MINIMIZE, SW_RESTORE,
                SW_SHOWNORMAL,
            },
        },
    },
};
use winreg::{
    enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE},
    RegKey,
};

fn chrome_path() -> Option<PathBuf> {
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
        .into_iter()
        .find_map(|hive| {
            let key = RegKey::predef(hive)
                .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\App Paths\chrome.exe")
                .ok()?;
            let value: String = key.get_value("").ok()?;
            let path = PathBuf::from(value.trim_matches('"'));
            (path.is_absolute()
                && path.file_name()?.eq_ignore_ascii_case("chrome.exe")
                && path.is_file())
            .then_some(path)
        })
}

fn launch_library() -> Result<(), &'static str> {
    if let Some(path) = chrome_path() {
        if Command::new(path)
            .arg("https://www.audible.com.au/library")
            .spawn()
            .is_ok()
        {
            return Ok(());
        }
    }
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            w!("https://www.audible.com.au/library"),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize > 32 {
        Ok(())
    } else {
        Err("open")
    }
}

#[derive(Clone, Copy)]
struct BrowserWindow {
    hwnd: HWND,
    pid: u32,
    chrome: bool,
}

fn browser_process(pid: u32) -> Option<bool> {
    // Exclude Electron applications and Lector's own WebView2 windows.
    let mut buffer = [0u16; 1024];
    let mut length = buffer.len() as u32;
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let read = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(handle);
        read.ok()?;
    }
    let path = String::from_utf16_lossy(&buffer[..length as usize]);
    match path.rsplit('\\').next()?.to_ascii_lowercase().as_str() {
        "chrome.exe" => Some(true),
        "msedge.exe" | "firefox.exe" | "zen.exe" | "brave.exe" | "vivaldi.exe" | "opera.exe" => {
            Some(false)
        }
        _ => None,
    }
}

fn inspect(hwnd: HWND) -> Option<BrowserWindow> {
    let mut pid = 0;
    if unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) } == 0
        || pid == 0
        || pid == std::process::id()
        || !unsafe { IsWindowVisible(hwnd) }.as_bool()
    {
        return None;
    }
    let mut class = [0u16; 64];
    let len = unsafe { GetClassNameW(hwnd, &mut class) } as usize;
    let name = String::from_utf16_lossy(&class[..len]);
    if !matches!(name.as_str(), "Chrome_WidgetWin_1" | "MozillaWindowClass") {
        return None;
    }
    Some(BrowserWindow {
        hwnd,
        pid,
        chrome: browser_process(pid)?,
    })
}

fn windows() -> Result<Vec<BrowserWindow>, &'static str> {
    unsafe extern "system" fn collect(hwnd: HWND, data: LPARAM) -> BOOL {
        if let Some(found) = inspect(hwnd) {
            // EnumWindows is synchronous and receives this one private Vec.
            unsafe { &mut *(data.0 as *mut Vec<BrowserWindow>) }.push(found);
        }
        BOOL(1)
    }
    let mut windows = Vec::new();
    unsafe {
        EnumWindows(
            Some(collect),
            LPARAM(std::ptr::addr_of_mut!(windows) as isize),
        )
    }
    .map_err(|_| "windows")?;
    Ok(windows)
}

fn caption(hwnd: HWND) -> String {
    let mut buffer = [0u16; 512];
    let len = unsafe { GetWindowTextW(hwnd, &mut buffer) } as usize;
    String::from_utf16_lossy(&buffer[..len])
}

fn is_library(name: &str) -> bool {
    matches!(
        name.trim(),
        "My Library | Audible.com.au" | "Library | Audible.com.au"
    )
}

fn page_name(caption: &str) -> &str {
    for suffix in [
        " - Google Chrome",
        " - Microsoft Edge",
        " — Mozilla Firefox",
        " — Zen Browser",
        " - Brave",
        " - Vivaldi",
        " - Opera",
    ] {
        if let Some(name) = caption.strip_suffix(suffix) {
            return name;
        }
    }
    caption
}

fn is_player(name: &str) -> bool {
    page_name(name) == "Audible Cloud Player"
}

fn reveal(target: BrowserWindow) -> Result<(), &'static str> {
    if inspect(target.hwnd).is_none_or(|w| w.pid != target.pid) {
        return Err("closed");
    }
    unsafe {
        if IsIconic(target.hwnd).as_bool() && !ShowWindowAsync(target.hwnd, SW_RESTORE).as_bool() {
            return Err("focus");
        }
        if !SetForegroundWindow(target.hwnd).as_bool() {
            return Err("focus");
        }
    }
    Ok(())
}

// Chrome exposes its tab strip as view_21 and individual tab headers as
// view_20. Restrict selection to these browser UI elements. Never activate a
// page link or use tab-cycling shortcuts that can land on the wrong tab.
fn library_tab(automation: &IUIAutomation, hwnd: HWND) -> Option<IUIAutomationElement> {
    unsafe {
        let window = automation.ElementFromHandle(hwnd).ok()?;
        let strip_id = automation
            .CreatePropertyCondition(UIA_AutomationIdPropertyId, &VARIANT::from("view_21"))
            .ok()?;
        let strip = window.FindFirst(TreeScope_Descendants, &strip_id).ok()?;
        let tab_id = automation
            .CreatePropertyCondition(UIA_AutomationIdPropertyId, &VARIANT::from("view_20"))
            .ok()?;
        let headers = strip.FindAll(TreeScope_Descendants, &tab_id).ok()?;
        for i in 0..headers.Length().ok()? {
            let Ok(header) = headers.GetElement(i) else {
                continue;
            };
            if header.CurrentControlType().ok() == Some(UIA_TabItemControlTypeId)
                && header
                    .CurrentName()
                    .is_ok_and(|name| is_library(&name.to_string()))
            {
                return Some(header);
            }
        }
        None
    }
}

fn select_library(windows: &[BrowserWindow]) -> Result<bool, &'static str> {
    if !windows.iter().any(|window| window.chrome) {
        return Ok(false);
    }
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { CoUninitialize() };
        }
    }
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED)
            .ok()
            .map_err(|_| "access")?;
        let _apartment = Apartment;
        let automation: IUIAutomation =
            CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).map_err(|_| "access")?;
        for &window in windows.iter().filter(|w| w.chrome) {
            if is_player(&caption(window.hwnd)) {
                continue;
            }
            let Some(tab) = library_tab(&automation, window.hwnd) else {
                continue;
            };
            reveal(window)?;
            let selected = tab
                .GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(
                    UIA_SelectionItemPatternId,
                )
                .and_then(|pattern| pattern.Select())
                .or_else(|_| {
                    tab.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
                        .and_then(|pattern| pattern.Invoke())
                });
            selected.map_err(|_| "focus")?;
            return Ok(true);
        }
    }
    Ok(false)
}

static LAST_OPEN: Mutex<Option<Instant>> = Mutex::new(None);

#[tauri::command]
pub async fn browser_library() -> Result<(), &'static str> {
    tauri::async_runtime::spawn_blocking(|| {
        let mut last = LAST_OPEN.try_lock().map_err(|_| "busy")?;
        let browsers = windows()?;
        for &window in &browsers {
            if is_library(page_name(&caption(window.hwnd))) {
                return reveal(window);
            }
        }
        if select_library(&browsers)? {
            return Ok(());
        }
        // An explicit double-click can arrive before Chrome has a tab title.
        if last.is_some_and(|time| time.elapsed() < Duration::from_secs(4)) {
            return Ok(());
        }
        launch_library()?;
        *last = Some(Instant::now());
        Ok(())
    })
    .await
    .map_err(|_| "open")?
}

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Toggle,
    Minimize,
}

fn action_for(action: Action, minimized: bool) -> Option<bool> {
    match (action, minimized) {
        (Action::Toggle, true) => Some(false),
        (Action::Minimize, true) => None,
        (_, false) => Some(true),
    }
}

#[tauri::command]
pub fn browser_window(action: Action) -> Result<(), &'static str> {
    // Re-evaluate the live window on every user action. Never minimize an
    // unrelated browser just because it happened to be in the foreground.
    let browsers = windows()?;
    let mut candidates = browsers.iter().filter(|w| is_player(&caption(w.hwnd)));
    let target = candidates.next().ok_or("closed")?;
    if candidates.next().is_some() {
        return Err("multiple");
    }
    let hwnd = target.hwnd;
    if inspect(hwnd).is_none_or(|w| w.pid != target.pid) || !is_player(&caption(hwnd)) {
        return Err("closed");
    }
    match action_for(action, unsafe { IsIconic(hwnd) }.as_bool()) {
        Some(true) => {
            if !unsafe { ShowWindowAsync(hwnd, SW_MINIMIZE) }.as_bool() {
                return Err("minimize");
            }
        }
        Some(false) => reveal(*target)?,
        None => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn browser_titles_are_specific() {
        assert!(is_library("My Library | Audible.com.au"));
        assert!(is_library(page_name(
            "My Library | Audible.com.au - Google Chrome"
        )));
        assert!(!is_library("My Library | Audible.com"));
        assert!(!is_library("My Library | Audible.com.au - other"));
        assert!(is_player("Audible Cloud Player - Google Chrome"));
        assert!(is_player("Audible Cloud Player — Mozilla Firefox"));
        assert!(!is_player("Audible Cloud Player help - Google Chrome"));
        assert!(!is_player("My Library | Audible.com.au - Google Chrome"));
        assert!(!is_player("Lector Private · Audible player"));
        assert!(browser_process(std::process::id()).is_none());
    }
    #[test]
    fn each_press_uses_real_window_state() {
        assert_eq!(action_for(Action::Toggle, false), Some(true));
        assert_eq!(action_for(Action::Toggle, true), Some(false));
        assert_eq!(action_for(Action::Minimize, true), None);
        assert_eq!(action_for(Action::Minimize, false), Some(true));
    }
}
