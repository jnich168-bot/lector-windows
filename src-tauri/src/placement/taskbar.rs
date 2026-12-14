//! Read only the bounds of controls in the selected Windows taskbar.
//! All coordinates are physical pixels, including negative monitor origins.
use tauri::{Monitor, PhysicalPosition, PhysicalSize};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Band {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

impl Band {
    fn for_display(monitor: &Monitor) -> Self {
        let work = monitor.work_area();
        Self {
            left: monitor.position().x,
            right: monitor.position().x + monitor.size().width as i32,
            top: work.position.y + work.size.height as i32,
            bottom: monitor.position().y + monitor.size().height as i32,
        }
    }
}

pub(super) struct Layout {
    band: Band,
    occupied: Vec<(i32, i32)>,
}

impl Layout {
    pub(super) fn inspect(monitor: &Monitor) -> Option<Self> {
        let band = Band::for_display(monitor);
        if band.bottom <= band.top {
            return None;
        }
        let mut occupied = windows_bar::controls(band)?;
        occupied.sort_unstable();
        Some(Self { band, occupied })
    }

    pub(super) fn target(
        &self,
        monitor: &Monitor,
        size: PhysicalSize<u32>,
        edge: f64,
    ) -> Option<PhysicalPosition<i32>> {
        // Reject data collected just before a resolution or taskbar change.
        if self.band != Band::for_display(monitor) {
            return None;
        }
        let pad = (12. * monitor.scale_factor()).round() as i32;
        self.fit(size.width as i32, size.height as i32, edge, pad)
    }

    fn fit(&self, width: i32, height: i32, edge: f64, pad: i32) -> Option<PhysicalPosition<i32>> {
        let b = self.band;
        let slack = b.bottom - b.top - height;
        if slack < 0 || self.occupied.is_empty() || width + 2 * pad > b.right - b.left {
            return None;
        }
        let middle = b.left + (b.right - b.left - width) / 2;
        let ideal = b.left + ((b.right - b.left - width) as f64 * edge).round() as i32;
        let mut start = b.left;
        let mut best = None;
        // Merge overlapping controls as we go. Prefer the closest free slot,
        // but don't jump to the other side of the screen for a corner lock.
        for &(left, right) in self.occupied.iter().chain(&[(b.right, b.right)]) {
            let end = left - pad - width;
            if start + pad <= end {
                let x = ideal.clamp(start + pad, end);
                let wrong_side = (edge == 0. && x > middle) || (edge == 1. && x < middle);
                if !wrong_side && best.is_none_or(|last| ideal.abs_diff(x) < ideal.abs_diff(last)) {
                    best = Some(x);
                }
            }
            start = start.max(right);
        }
        best.map(|x| PhysicalPosition::new(x, b.top + slack / 2))
    }
}

#[cfg(windows)]
mod windows_bar {
    use super::Band;
    use windows::{
        core::w,
        Win32::{
            Foundation::{HWND, RECT},
            System::Com::{
                CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
                COINIT_MULTITHREADED,
            },
            UI::{
                Accessibility::{
                    CUIAutomation, IUIAutomation, TreeScope_Descendants,
                    UIA_BoundingRectanglePropertyId, UIA_ButtonControlTypeId,
                    UIA_ControlTypePropertyId, UIA_GroupControlTypeId, UIA_IsOffscreenPropertyId,
                    UIA_PaneControlTypeId, UIA_ToolBarControlTypeId,
                },
                WindowsAndMessaging::{FindWindowExW, GetWindowRect, IsWindowVisible},
            },
        },
    };

    fn find_bar(band: Band) -> Option<HWND> {
        // Verify a visible Explorer taskbar really occupies the reserved band.
        // Auto-hide and unrelated appbars must never be mistaken for empty space.
        for class in [w!("Shell_TrayWnd"), w!("Shell_SecondaryTrayWnd")] {
            let mut after = None;
            while let Ok(hwnd) = unsafe { FindWindowExW(None, after, class, None) } {
                after = Some(hwnd);
                let mut rect = RECT::default();
                if unsafe {
                    IsWindowVisible(hwnd).as_bool() && GetWindowRect(hwnd, &mut rect).is_ok()
                } && rect.left.abs_diff(band.left) <= 2
                    && rect.right.abs_diff(band.right) <= 2
                    && rect.top.abs_diff(band.top) <= 2
                    && rect.bottom.abs_diff(band.bottom) <= 2
                {
                    return Some(hwnd);
                }
            }
        }
        None
    }

    pub(super) fn controls(band: Band) -> Option<Vec<(i32, i32)>> {
        let hwnd = find_bar(band)?;
        // Called on Lector's placement thread, never from the WebView event loop.
        // All COM values stay in read_controls and drop before CoUninitialize.
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok().ok()?;
            let result = read_controls(hwnd, band);
            CoUninitialize();
            result.ok()
        }
    }

    fn read_controls(hwnd: HWND, band: Band) -> windows::core::Result<Vec<(i32, i32)>> {
        // Cache the three numeric properties in a single UIA request. No titles,
        // accessible names, button actions or processes outside the taskbar.
        unsafe {
            let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
            let bar = uia.ElementFromHandle(hwnd)?;
            let cache = uia.CreateCacheRequest()?;
            cache.AddProperty(UIA_ControlTypePropertyId)?;
            cache.AddProperty(UIA_BoundingRectanglePropertyId)?;
            cache.AddProperty(UIA_IsOffscreenPropertyId)?;
            let items =
                bar.FindAllBuildCache(TreeScope_Descendants, &uia.CreateTrueCondition()?, &cache)?;
            let mut occupied = Vec::new();
            let mut has_button = false;
            let mut has_tray = false;
            for i in 0..items.Length()? {
                let item = items.GetElement(i)?;
                if item.CachedIsOffscreen()?.as_bool() {
                    continue;
                }
                let r = item.CachedBoundingRectangle()?;
                let left = r.left.max(band.left);
                let right = r.right.min(band.right);
                if left >= right || r.bottom <= band.top || r.top >= band.bottom {
                    continue;
                }
                let kind = item.CachedControlType()?;
                // The task list and XAML surface can span the whole display.
                // Count their child buttons, plus smaller panels like the tray.
                if [
                    UIA_PaneControlTypeId,
                    UIA_GroupControlTypeId,
                    UIA_ToolBarControlTypeId,
                ]
                .contains(&kind)
                    && right - left > (band.right - band.left) / 2
                {
                    continue;
                }
                has_button |= kind == UIA_ButtonControlTypeId;
                has_tray |= right >= band.right - (band.right - band.left) / 10;
                occupied.push((left, right));
            }
            // Fail closed on partial shell trees, e.g. while Explorer restarts.
            if !has_button || !has_tray {
                occupied.clear();
            }
            Ok(occupied)
        }
    }
}

#[cfg(not(windows))]
mod windows_bar {
    pub(super) fn controls(_: super::Band) -> Option<Vec<(i32, i32)>> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout() -> Layout {
        Layout {
            band: Band {
                left: -2560,
                right: 0,
                top: 1720,
                bottom: 1780,
            },
            occupied: vec![(-1583, -1527), (-1527, -977), (-132, -45), (-40, -10)],
        }
    }

    #[test]
    fn secondary_display_leaves_room_for_the_clock_and_centres_vertically() {
        let bar = layout();
        assert_eq!(
            bar.fit(525, 50, 1., 15),
            Some(PhysicalPosition::new(-672, 1725))
        );
        assert_eq!(
            bar.fit(525, 50, 0., 15),
            Some(PhysicalPosition::new(-2545, 1725))
        );
        assert_eq!(bar.fit(525, 50, 0.5, 15).unwrap().x, -962);
    }

    #[test]
    fn leaves_widgets_and_nested_icons_clear() {
        let mut bar = layout();
        bar.occupied.splice(0..0, [(-2560, -2320), (-2540, -2500)]);
        assert_eq!(bar.fit(525, 50, 0., 15).unwrap().x, -2305);
        bar.occupied.push((-10, 0));
        assert_eq!(bar.fit(525, 50, 1., 15).unwrap().x, -672);
    }

    #[test]
    fn no_fit_falls_back_instead_of_overlapping_or_switching_sides() {
        let mut bar = layout();
        assert_eq!(bar.fit(525, 61, 1., 15), None);
        bar.occupied[1].1 = -687;
        assert_eq!(bar.fit(525, 60, 1., 15).unwrap().x, -672);
        bar.occupied[1].1 += 1;
        assert_eq!(bar.fit(525, 60, 1., 15), None);
        bar.occupied.clear();
        assert_eq!(bar.fit(525, 50, 0., 15), None);
    }
}
