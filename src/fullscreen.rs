//! Tahu kapan aplikasi fullscreen menutupi layar tempat pointer berada.

use std::mem::zeroed;
use windows_sys::Win32::{
    Foundation::{POINT, RECT},
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow},
    UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow, GetWindowRect, IsZoomed},
};

/// Jendela Windows sendiri yang selebar layar: desktop, menu Start dan pencarian, lalu Alt+Tab.
const SHELL: [&str; 4] = ["Progman", "WorkerW", "Windows.UI.Core.CoreWindow", "XamlExplorerHostIslandWindow"];

/// Apakah jendela yang aktif memenuhi layar tempat `pointer` berada.
pub fn active(pointer: (i32, i32)) -> bool {
    let mut name = [0; 64];
    // SAFETY: semua pointer menunjuk nilai lokal. Jendela yang keburu tutup cuma menghasilkan persegi kosong.
    unsafe {
        let window = GetForegroundWindow();
        if window.is_null() {
            return false;
        }
        let length = GetClassNameW(window, name.as_mut_ptr(), name.len() as i32);
        if SHELL.contains(&String::from_utf16_lossy(&name[..length as usize]).as_str()) {
            return false;
        }
        let mut rect = zeroed();
        GetWindowRect(window, &mut rect);
        let mut monitor = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..zeroed() };
        GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut monitor);
        covers(rect, monitor.rcMonitor, IsZoomed(window) != 0, POINT { x: pointer.0, y: pointer.1 })
    }
}

fn covers(window: RECT, monitor: RECT, maximized: bool, pointer: POINT) -> bool {
    let holds = |x, y| (monitor.left..monitor.right).contains(&x) && (monitor.top..monitor.bottom).contains(&y);
    // Bingkai jendela maximize biasa melewati tepi layar. Kalau taskbar sembunyi otomatis, cuma ini bedanya.
    let framed = maximized && window.left < monitor.left;
    let full = window.left <= monitor.left
        && window.top <= monitor.top
        && window.right >= monitor.right
        && window.bottom >= monitor.bottom;
    full && !framed && holds(pointer.x, pointer.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT { left, top, right, bottom }
    }

    const MAIN: RECT = rect(0, 0, 1920, 1080);
    /// Monitor kedua di kiri atas monitor utama.
    const SECOND: RECT = rect(-2560, -200, 0, 1240);
    const ON_MAIN: POINT = POINT { x: 500, y: 500 };
    const ON_SECOND: POINT = POINT { x: -500, y: 500 };

    #[test]
    fn a_window_as_big_as_its_monitor_is_fullscreen() {
        assert!(covers(MAIN, MAIN, false, ON_MAIN));
        assert!(covers(MAIN, MAIN, true, ON_MAIN), "game tanpa bingkai yang di-maximize");
        assert!(covers(rect(0, 0, 1920, 1081), MAIN, false, ON_MAIN), "sebagian game melebihi layar 1 px");
    }

    #[test]
    fn a_normal_or_maximized_window_is_not() {
        assert!(!covers(rect(100, 100, 900, 700), MAIN, false, ON_MAIN));
        assert!(!covers(rect(-8, -8, 1928, 1040), MAIN, true, ON_MAIN));
        // Taskbar yang sembunyi otomatis membuat jendela maximize menutupi seluruh layar.
        assert!(!covers(rect(-8, -8, 1928, 1088), MAIN, true, ON_MAIN));
    }

    #[test]
    fn only_the_monitor_under_the_pointer_counts() {
        assert!(covers(SECOND, SECOND, false, ON_SECOND));
        assert!(!covers(SECOND, SECOND, false, ON_MAIN));
        assert!(!covers(MAIN, MAIN, false, ON_SECOND));
    }
}
