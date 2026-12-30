//! Mengganti pointer panah dan tangan dengan titik, dan memulihkannya.
#![cfg_attr(any(test, feature = "tanpa_titik"), allow(dead_code, unused_imports))]

use std::{mem::zeroed, ptr::null_mut};
use windows_sys::Win32::{
    Graphics::Gdi::{BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS, DeleteObject},
    UI::WindowsAndMessaging::{
        CreateIconIndirect, DestroyCursor, GetSystemMetrics, HICON, ICONINFO, OCR_HAND, OCR_NORMAL, SM_CXCURSOR,
        SPI_SETCURSORS, SetSystemCursor, SystemParametersInfoW,
    },
};

/// Jari-jari titik di kursor 32 px: panah, lalu tangan.
const DOTS: [(u32, f32); 2] = [(OCR_NORMAL, 7.0), (OCR_HAND, 10.0)];

pub fn apply() {
    #[cfg(not(any(test, feature = "tanpa_titik")))]
    for (id, radius) in DOTS {
        // SAFETY: SetSystemCursor mengambil alih kursor kalau berhasil, jadi cuma dihapus kalau gagal.
        unsafe {
            let size = GetSystemMetrics(SM_CXCURSOR).max(32);
            let cursor = make_icon(size, false, &dot(size, radius * size as f32 / 32.0));
            if !cursor.is_null() && SetSystemCursor(cursor, id) == 0 {
                DestroyCursor(cursor);
            }
        }
    }
}

/// Memuat ulang skema pointer milik user. Aman dipanggil kapan saja, termasuk saat crash.
pub fn restore() {
    #[cfg(not(any(test, feature = "tanpa_titik")))]
    // SAFETY: SPI_SETCURSORS tidak memakai parameter lain.
    unsafe {
        SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), 0);
    }
}

/// Titik hitam bergaris putih.
fn dot(size: i32, radius: f32) -> Vec<u32> {
    let pixel = |i: i32| {
        let far = ((i % size - size / 2) as f32).hypot((i / size - size / 2) as f32);
        let inside = |r: f32| ((r - far + 0.5).clamp(0.0, 1.0) * 255.0) as u32;
        let white = 255 - inside(radius - 2.0);
        inside(radius) << 24 | white << 16 | white << 8 | white
    };
    (0..size * size).map(pixel).collect()
}

/// Ikon, atau kursor dengan titik klik di tengah, dari `size` x `size` piksel ARGB. Null kalau Windows menolak.
pub fn make_icon(size: i32, is_icon: bool, pixels: &[u32]) -> HICON {
    assert_eq!(pixels.len(), (size * size) as usize);
    // SAFETY: `bits` menunjuk size*size piksel milik `color` sampai `color` dihapus.
    unsafe {
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size,
            biHeight: -size,
            biPlanes: 1,
            biBitCount: 32,
            ..zeroed()
        };
        let mut bits = null_mut();
        let color = CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if color.is_null() {
            return null_mut();
        }
        bits.cast::<u32>().copy_from_nonoverlapping(pixels.as_ptr(), pixels.len());
        let blank = vec![0u8; (size * (size + 15) / 16 * 2) as usize];
        let mask = CreateBitmap(size, size, 1, 1, blank.as_ptr().cast());
        let half = (size / 2) as u32;
        let icon = CreateIconIndirect(&ICONINFO {
            fIcon: is_icon.into(),
            xHotspot: half,
            yHotspot: half,
            hbmMask: mask,
            hbmColor: color,
        });
        DeleteObject(mask);
        DeleteObject(color);
        icon
    }
}
