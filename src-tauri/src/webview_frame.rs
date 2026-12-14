//! WebView2 can paint the intersection of its native scrollbars as a white
//! square over transparent content. CSS only controls the page's scrollbars.
use std::time::Duration;
use tauri::{Manager, Window};
use windows::{
    core::BOOL,
    Win32::{
        Foundation::{HWND, LPARAM},
        Graphics::Gdi::{RedrawWindow, RDW_ALLCHILDREN, RDW_ERASE, RDW_FRAME, RDW_INVALIDATE},
        UI::{
            Controls::ShowScrollBar,
            WindowsAndMessaging::{
                EnumChildWindows, GetClassNameW, GetWindowLongW, IsChild, GWL_STYLE, SB_BOTH,
                WS_HSCROLL, WS_VSCROLL,
            },
        },
    },
};

fn is_overlay(label: &str) -> bool {
    matches!(label, "main" | "settings" | "marker")
}

pub fn refresh(window: &Window) {
    if !is_overlay(window.label()) {
        return;
    }
    let app = window.app_handle().clone();
    let label = window.label().to_owned();
    tauri::async_runtime::spawn(async move {
        // Chromium restores these styles in WM_SIZE. Let the child finish
        // resizing, then resolve the live window instead of keeping an HWND.
        tokio::time::sleep(Duration::from_millis(80)).await;
        let Some(parent) = app.get_webview_window(&label).and_then(|w| w.hwnd().ok()) else {
            return;
        };
        // SAFETY: enumeration is synchronous. The callback receives only the
        // parent handle and never saves it or changes any other window tree.
        unsafe {
            let _ = EnumChildWindows(Some(parent), Some(hide_corner), LPARAM(parent.0 as isize));
        }
    });
}

unsafe extern "system" fn hide_corner(child: HWND, data: LPARAM) -> BOOL {
    let parent = HWND(data.0 as _);
    let mut name = [0u16; 64];
    // SAFETY: the buffer is local. Restrict the operation to a WebView2
    // render host that still belongs to the selected Lector overlay.
    unsafe {
        let len = GetClassNameW(child, &mut name) as usize;
        if name[..len]
            .iter()
            .copied()
            .eq("Chrome_RenderWidgetHostHWND".encode_utf16())
            && IsChild(parent, child).as_bool()
            && GetWindowLongW(child, GWL_STYLE) as u32 & (WS_HSCROLL | WS_VSCROLL).0 != 0
            && ShowScrollBar(child, SB_BOTH, false).is_ok()
        {
            // Repaint the stale corner only when we actually hid native bars.
            let _ = RedrawWindow(
                Some(parent),
                None,
                None,
                RDW_INVALIDATE | RDW_FRAME | RDW_ERASE | RDW_ALLCHILDREN,
            );
        }
    }
    BOOL(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_local_transparent_windows_get_the_frame_fix() {
        for label in ["main", "settings", "marker"] {
            assert!(is_overlay(label));
        }
        assert!(!is_overlay("other"));
    }
}
