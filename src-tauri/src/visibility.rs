//! Keep the dock within reach when Windows changes the order of topmost
//! windows, particularly the secondary taskbar during a fullscreen switch.
use std::time::Duration;
use tauri::WebviewWindow;
use windows::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONEAREST},
    UI::WindowsAndMessaging::{
        GetAncestor, GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowRect,
        GetWindowThreadProcessId, IsIconic, IsWindowVisible, SetWindowPos, ShowWindow,
        WindowFromPoint, GA_ROOT, GWL_EXSTYLE, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOOWNERZORDER, SWP_NOSIZE, SW_SHOWNOACTIVATE, WS_EX_TOPMOST,
    },
};

pub fn watch(dock: &WebviewWindow) {
    // A fullscreen transition can reorder Explorer well after focus changes.
    // One check for the lifetime of the main window, independent of placement.
    let dock = dock.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(500)).await;
            let window = dock.clone();
            if dock
                .run_on_main_thread(move || {
                    // Tao tracks the requested preference separately from the
                    // current native style. Check it on the UI thread with hide/show.
                    if window.is_always_on_top().unwrap_or(false) {
                        if let Ok(hwnd) = window.hwnd() {
                            refresh(hwnd);
                        }
                    }
                })
                .is_err()
            {
                break;
            }
        }
    });
}

fn ours(hwnd: HWND) -> bool {
    let mut pid = 0;
    // SAFETY: the only output is a local process ID.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    pid == std::process::id()
}

fn covered(dock: HWND, other_display: bool) -> bool {
    let mut rect = RECT::default();
    // SAFETY: read the top-level window at the centre of this dock. Never
    // inspect other apps' content or change their windows.
    unsafe {
        if GetWindowRect(dock, &mut rect).is_err() {
            return false;
        }
        let point = POINT {
            x: rect.left + (rect.right - rect.left) / 2,
            y: rect.top + (rect.bottom - rect.top) / 2,
        };
        let above = GetAncestor(WindowFromPoint(point), GA_ROOT);
        if above.is_invalid() || above == dock || ours(above) {
            return false;
        }
        // Leave foreground fullscreen apps on the dock's own screen alone.
        if other_display {
            return true;
        }
        let mut class = [0u16; 64];
        let len = GetClassNameW(above, &mut class) as usize;
        matches!(
            String::from_utf16_lossy(&class[..len]).as_str(),
            "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        )
    }
}

fn refresh(dock: HWND) {
    // SAFETY: dock is resolved on its owning UI thread on each check. No
    // activation, input simulation, window movement or changes to other apps.
    unsafe {
        if !IsWindowVisible(dock).as_bool() {
            return; // Explicit hide to tray, or setup is still open.
        }
        let active = GetForegroundWindow();
        if active.is_invalid() || active == dock || ours(active) {
            return;
        }
        let other_display = MonitorFromWindow(active, MONITOR_DEFAULTTONEAREST)
            != MonitorFromWindow(dock, MONITOR_DEFAULTTONEAREST);
        if IsIconic(dock).as_bool() {
            if !other_display {
                return;
            }
            let _ = ShowWindow(dock, SW_SHOWNOACTIVATE);
        }
        let topmost = GetWindowLongW(dock, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0;
        if !topmost || covered(dock, other_display) {
            let _ = SetWindowPos(
                dock,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOOWNERZORDER,
            );
        }
    }
}
