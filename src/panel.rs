//! Jendela setting. Isinya sama dengan menu tray ditambah ukuran, dan keduanya memakai nomor pilihan yang sama.
//!
//! Tombolnya tetap tombol Windows, supaya keyboard dan pembaca layar jalan. Cuma gambarnya yang diganti.

use crate::{
    Choices, MENU_CLOSE, MENU_DANCE, MENU_FUR, MENU_PAUSE, MENU_QUIT, MENU_SIZE, MENU_STARTUP,
    fluffy::{Area, Canvas, grow, mix, rounded},
    pointer, poses,
    settings,
    sprites::{self, BUST, FURS, SIDES},
};
use std::{
    cell::Cell,
    mem::zeroed,
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{
        Foundation::{HWND, INVALID_HANDLE_VALUE, LPARAM, RECT, WPARAM},
        Graphics::{
            Dwm::{DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute},
            Gdi::{
                BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DT_CENTER, DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE,
                DT_VCENTER, DrawTextW, GetClipBox, GetStockObject, HDC, InvalidateRect, MapWindowPoints,
                NULL_BRUSH, SetBkMode, SetDIBitsToDevice, SetTextColor, TRANSPARENT,
            },
        },
        System::{
            ApplicationInstallationAndServicing::{
                ACTCTXW, ActivateActCtx, CreateActCtxW, DeactivateActCtx, ReleaseActCtx,
            },
            LibraryLoader::GetModuleHandleW,
            SystemInformation::GetSystemDirectoryW,
        },
        UI::{
            Controls::{
                CDDS_PREPAINT, CDIS_FOCUS, CDIS_HOT, CDIS_SELECTED, CDIS_SHOWKEYBOARDCUES, CDRF_SKIPDEFAULT,
                CheckDlgButton, CheckRadioButton, IsDlgButtonChecked, NM_CUSTOMDRAW, NMCUSTOMDRAW,
            },
            HiDpi::GetDpiForWindow,
            Input::KeyboardAndMouse::SetFocus,
            WindowsAndMessaging::*,
        },
    },
    core::w,
};

/// Ukuran jendela dan isinya dalam satuan dialog, jadi ikut membesar di layar yang rapat.
const WIDTH: i16 = 250;
const HEIGHT: i16 = 288;
/// Tempat kucing contoh.
const HERO: [i16; 4] = [0, 0, WIDTH, 90];
const CARDS: [[i16; 4]; 2] = [[11, 92, 228, 52], [11, 152, 228, 5 * ROW]];
const ROW: i16 = 20;
/// Alas pilihan ukuran.
const SIZES: [i16; 4] = [105, 155, 126, 14];
/// Nomor catatan kaki, supaya warnanya bisa dibedakan.
const HINT: usize = 100;

/// Warna jendela. Netral semua, kecuali satu kuning yang sama dengan mata kucingnya.
struct Look {
    dark: bool,
    back: u32,
    card: u32,
    /// Alas tombol dan gambar, dan garis antar baris.
    fill: u32,
    /// Ukuran yang dipilih, terangkat dari alasnya.
    raised: u32,
    cushion: u32,
    off: u32,
    text: u32,
    /// Tulisan yang kurang penting.
    quiet: u32,
    /// Yang dipilih atau menyala.
    accent: u32,
    shade: f32,
}

const SHADOW: u32 = 0x000000;

static DARK: Look = Look {
    dark: true,
    back: 0x1C1C1E,
    card: 0x2C2C2E,
    fill: 0x3D3D41,
    raised: 0x636368,
    cushion: 0x4A4A50,
    off: 0x55555A,
    text: 0xF5F5F7,
    quiet: 0xA6A6AC,
    accent: 0xFFB733,
    shade: 0.45,
};

static LIGHT: Look = Look {
    dark: false,
    back: 0xECECF1,
    card: 0xFFFFFF,
    fill: 0xDEDEE5,
    raised: 0xFFFFFF,
    cushion: 0xFFFFFF,
    off: 0xD0D0D7,
    text: 0x1D1D1F,
    quiet: 0x66666B,
    accent: 0xF0A010,
    shade: 0.16,
};

thread_local! {
    static WINDOW: Cell<HWND> = const { Cell::new(null_mut()) };
    static LOOK: Cell<&'static Look> = const { Cell::new(&DARK) };
}

/// Tampilkan jendela setting di depan.
pub fn open() {
    let now = crate::choices();
    if WINDOW.get().is_null() {
        // shortcut: mode gelap dibaca waktu dibuka, ganti kalau jendelanya sering dibiarkan terbuka.
        WINDOW.set(create(&now, if settings::dark_windows() { &DARK } else { &LIGHT }));
    }
    let window = WINDOW.get();
    // SAFETY: kalau jendelanya gagal dibuat, semua panggilan ini tidak berpengaruh.
    unsafe {
        ShowWindow(window, SW_SHOWNORMAL);
        SetForegroundWindow(window);
        SetFocus(GetDlgItem(window, (MENU_FUR + now.fur) as i32));
    }
    crate::guard_soon();
}

/// Samakan jendela yang terbuka dengan keadaan sekarang.
pub fn refresh() {
    let window = WINDOW.get();
    if !window.is_null() {
        show(window, &crate::choices());
    }
}

/// Tab, panah, Esc, dan pesan lain untuk jendela ini.
pub fn takes(message: &MSG) -> bool {
    let window = WINDOW.get();
    // SAFETY: `message` hidup selama panggilan.
    !window.is_null() && unsafe { IsDialogMessageW(window, message) } != 0
}

struct Item {
    id: usize,
    class: u16,
    style: i32,
    text: &'static str,
    area: [i16; 4],
}

fn items() -> Vec<Item> {
    const BUTTON: u16 = 0x80;
    const LABEL: u16 = 0x82;
    let label = |text, area| Item { id: 0xFFFF, class: LABEL, style: 0, text, area };
    // Awal grup, supaya tombol panah berputar di antara pilihan yang sejenis saja.
    let group = |first: bool| if first { WS_GROUP as i32 } else { 0 };
    let switch = |id, text, row| {
        let style = BS_AUTOCHECKBOX | (WS_TABSTOP | WS_GROUP) as i32;
        Item { id, class: BUTTON, style, text, area: [16, CARDS[1][1] + row * ROW, 218, ROW - 1] }
    };
    let radio = |id, text, first, area| Item { id, class: BUTTON, style: BS_AUTORADIOBUTTON | group(first), text, area };
    let mut items = Vec::new();
    items.extend((0..FURS.len()).map(|i| radio(MENU_FUR + i, "", i == 0, [17 + 36 * i as i16, 97, 35, 42])));
    const ONE_LINE_IN_THE_MIDDLE: i32 = 0x200;
    let style = ONE_LINE_IN_THE_MIDDLE | WS_GROUP as i32;
    items.push(Item { style, ..label("Ukuran", [19, CARDS[1][1], 80, ROW]) });
    let [x, y, width, height] = SIZES;
    let sizes = ["Kecil", "Sedang", "Besar"].into_iter().zip(0..);
    items.extend(sizes.map(|(text, i)| {
        radio(MENU_SIZE + i as usize, text, i == 0, [x + width / 3 * i, y, width / 3 - 1, height])
    }));
    items.push(switch(MENU_DANCE, "Joget pas ada musik", 1));
    items.push(switch(MENU_CLOSE, "Nempel ke layar", 2));
    items.push(switch(MENU_STARTUP, "Jalan saat Windows nyala", 3));
    // Setelah tab: pintasannya, dengan warna yang lebih redup.
    items.push(switch(MENU_PAUSE, "Jeda, sembunyikan kucing\tCtrl+Alt+K", 4));
    let hint = "Boleh ditutup, kucingnya tetap jalan. Buka lagi dari ikon kucing di dekat jam.";
    items.push(Item { id: HINT, ..label(hint, [13, 262, 152, 18]) });
    let style = BS_PUSHBUTTON | (WS_TABSTOP | WS_GROUP) as i32;
    items.push(Item { id: MENU_QUIT, class: BUTTON, style, text: "Matikan kucing", area: [173, 262, 66, 16] });
    items
}

/// Isi jendela dalam format DLGTEMPLATE milik Windows.
fn template() -> Vec<u32> {
    fn long(data: &mut Vec<u16>, value: u32) {
        data.extend([value as u16, (value >> 16) as u16]);
    }
    fn text(data: &mut Vec<u16>, value: &str) {
        data.extend(value.encode_utf16().chain([0]));
    }
    let items = items();
    let mut data = Vec::new();
    long(&mut data, WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | (DS_CENTER | DS_SETFONT) as u32);
    long(&mut data, WS_EX_APPWINDOW);
    data.extend([items.len() as u16, 0, 0, WIDTH as u16, HEIGHT as u16, 0, 0]);
    text(&mut data, "Meongklik");
    data.push(10);
    text(&mut data, "Segoe UI");
    for item in items {
        data.resize(data.len().next_multiple_of(2), 0); // Tiap isi mulai di kelipatan 4 byte.
        long(&mut data, WS_CHILD | WS_VISIBLE | item.style as u32);
        long(&mut data, 0);
        data.extend(item.area.map(|side| side as u16));
        data.extend([item.id as u16, 0xFFFF, item.class]);
        text(&mut data, item.text);
        data.push(0);
    }
    data.resize(data.len().next_multiple_of(2), 0);
    data.chunks_exact(2).map(|pair| u32::from(pair[0]) | u32::from(pair[1]) << 16).collect()
}

fn create(choices: &Choices, look: &'static Look) -> HWND {
    LOOK.set(look);
    let template = template();
    // SAFETY: template dan struct hidup selama panggilan, dan `on_message` cocok dengan DLGPROC.
    unsafe {
        // Tombol versi baru, yang gambarnya bisa diganti, harus diminta lewat manifest.
        // Exe ini tidak punya manifest, jadi pinjam milik shell32.
        let mut folder = [0; 260];
        GetSystemDirectoryW(folder.as_mut_ptr(), folder.len() as u32);
        const FOLDER_AND_RESOURCE_ARE_SET: u32 = 4 | 8;
        let style = CreateActCtxW(&ACTCTXW {
            cbSize: size_of::<ACTCTXW>() as u32,
            dwFlags: FOLDER_AND_RESOURCE_ARE_SET,
            lpSource: w!("shell32.dll"),
            lpAssemblyDirectory: folder.as_ptr(),
            lpResourceName: 124 as _,
            ..zeroed()
        });
        let mut cookie = 0;
        let styled = style != INVALID_HANDLE_VALUE && ActivateActCtx(style, &mut cookie) != 0;
        let instance = GetModuleHandleW(null());
        let window = CreateDialogIndirectParamW(instance, template.as_ptr().cast(), null_mut(), Some(on_message), 0);
        if styled {
            DeactivateActCtx(0, cookie);
        }
        if style != INVALID_HANDLE_VALUE {
            ReleaseActCtx(style);
        }
        if window.is_null() {
            return window;
        }
        for (i, fur) in FURS.iter().enumerate() {
            SetDlgItemTextW(window, (MENU_FUR + i) as i32, fur.name);
        }
        // Bar judulnya menyatu dengan jendela. Warna persisnya cuma ada di Windows 11.
        let title = [
            (DWMWA_USE_IMMERSIVE_DARK_MODE, look.dark.into()),
            (DWMWA_CAPTION_COLOR, colorref(look.back)),
            (DWMWA_TEXT_COLOR, colorref(look.text)),
        ];
        for (part, value) in title {
            DwmSetWindowAttribute(window, part as u32, (&raw const value).cast(), 4);
        }
        show(window, choices);
        window
    }
}

fn show(window: HWND, choices: &Choices) {
    let palette = sprites::palette(&FURS[choices.fur]);
    // SAFETY: `window` hidup, dan ikon lama tidak dipakai lagi setelah diganti.
    unsafe {
        for (first, count, on) in [(MENU_FUR, FURS.len(), choices.fur), (MENU_SIZE, SIDES.len(), choices.size)] {
            CheckRadioButton(window, first as i32, (first + count - 1) as i32, (first + on) as i32);
        }
        for (id, on) in [
            (MENU_PAUSE, choices.paused),
            (MENU_DANCE, choices.dances),
            (MENU_CLOSE, choices.closeups),
            (MENU_STARTUP, choices.startup),
        ] {
            CheckDlgButton(window, id as i32, on.into());
        }
        let size = GetSystemMetrics(SM_CXICON).max(16);
        let icon = pointer::make_icon(size, true, &sprites::icon(size as usize, &palette));
        SendMessageW(window, WM_SETICON, ICON_SMALL as usize, icon as isize);
        DestroyIcon(SendMessageW(window, WM_SETICON, ICON_BIG as usize, icon as isize) as HICON);
        let [left, top, right, bottom] = mapped(window, HERO).map(|side| side as i32);
        InvalidateRect(window, &RECT { left, top, right, bottom }, 1);
    }
}

fn colorref(color: u32) -> u32 {
    color.swap_bytes() >> 8
}

fn scale(window: HWND) -> f32 {
    // SAFETY: tanpa pointer.
    unsafe { GetDpiForWindow(window) as f32 / 96.0 }
}

fn client_size(window: HWND) -> (i32, i32) {
    let mut area = RECT::default();
    // SAFETY: `area` hidup selama panggilan.
    unsafe { GetClientRect(window, &mut area) };
    (area.right, area.bottom)
}

/// Letak satu tombol di dalam jendela.
fn area_of(window: HWND, id: usize) -> RECT {
    let mut area = RECT::default();
    // SAFETY: `area` hidup selama panggilan, dan RECT sama dengan dua POINT.
    unsafe {
        GetWindowRect(GetDlgItem(window, id as i32), &mut area);
        MapWindowPoints(null_mut(), window, (&raw mut area).cast(), 2);
    }
    area
}

/// Letak tulisan satu tombol di dalam jendela.
fn label(window: HWND, id: usize) -> RECT {
    let (area, unit) = (area_of(window, id), |size: f32| (size * scale(window)) as i32);
    match id {
        MENU_PAUSE | MENU_DANCE | MENU_CLOSE | MENU_STARTUP => {
            RECT { left: area.left + unit(5.0), right: area.right - unit(54.0), ..area }
        }
        MENU_FUR..MENU_SIZE => RECT { top: area.top + unit(60.0), ..area },
        _ => area,
    }
}

fn text(window: HWND, id: usize) -> ([u16; 64], i32) {
    let mut text = [0; 64];
    // SAFETY: Windows menulis paling banyak 64 huruf.
    let length = unsafe { GetDlgItemTextW(window, id as i32, text.as_mut_ptr(), text.len() as i32) };
    (text, length as i32)
}

/// Letak dan sisi gambar kucing contoh, seukuran kucing aslinya. Kakinya selalu di tempat yang sama.
fn seat(window: HWND) -> (i32, i32, i32) {
    /// Alas kaki dan tengah badan di dalam gambar.
    const FEET: (f32, f32) = (80.0 / 160.0, 138.0 / 160.0);
    let (hero, unit) = (mapped(window, HERO), scale(window));
    let side = SIDES[picked(window, MENU_SIZE, SIDES.len())] as f32 * unit;
    let (x, y) = ((hero[0] + hero[2]) / 2.0, hero[3] - 34.0 * unit);
    ((x - FEET.0 * side) as i32, (y - FEET.1 * side) as i32, side as i32)
}

/// Ubah satuan dialog ke piksel.
fn mapped(window: HWND, area: [i16; 4]) -> Area {
    let [x, y, width, height] = area.map(i32::from);
    let mut area = RECT { left: x, top: y, right: x + width, bottom: y + height };
    // SAFETY: `area` hidup selama panggilan.
    unsafe { MapDialogRect(window, &mut area) };
    float(area)
}

fn float(area: RECT) -> Area {
    [area.left, area.top, area.right, area.bottom].map(|side| side as f32)
}

/// Yang tercentang di antara `count` pilihan mulai dari `first`.
fn picked(window: HWND, first: usize, count: usize) -> usize {
    // SAFETY: tanpa pointer.
    let on = |i: &usize| unsafe { IsDlgButtonChecked(window, (first + i) as i32) } != 0;
    (0..count).find(on).unwrap_or(0)
}

/// Kucing contoh di atas bantal bulu, dua kotak, dan garis antar baris di bagian `area`.
fn backdrop(window: HWND, area: RECT) -> Canvas {
    let (look, unit) = (LOOK.get(), scale(window));
    let mut canvas = Canvas::new(area.left, area.top, area.right - area.left, area.bottom - area.top, |_| look.back);
    let hero = mapped(window, HERO);
    if (area.top as f32) < hero[3] {
        let (x, bottom) = ((hero[0] + hero[2]) / 2.0, hero[3] - 17.0 * unit);
        let cushion = [x - 100.0 * unit, bottom - 42.0 * unit, x + 100.0 * unit, bottom];
        let (shape, drop) = (rounded(cushion, 21.0 * unit), 8.0 * unit);
        canvas.fill(grow(cushion, 24.0 * unit), SHADOW, look.shade, 30.0 * unit, |x, y| shape(x, y - drop));
        // Tepinya bergelombang dan memudar seperti bulu, dan atasnya lebih terang.
        let curl = |x: f32, y: f32| ((x + 0.5 * y) / 2.3 / unit).sin() + ((x - 0.7 * y) / 3.7 / unit).cos();
        let fur = |x: f32, y: f32| shape(x, y) + 0.8 * unit * curl(x, y);
        canvas.fill(grow(cushion, 8.0 * unit), look.cushion, 1.0, 8.0 * unit, fur);
        canvas.fill(cushion, 0xFFFFFF, 0.1, 26.0 * unit, |x, y| shape(x, y + 12.0 * unit) + 8.0 * unit);
        let (left, top, side) = seat(window);
        let (feet, wide) = (hero[3] - 35.0 * unit, 0.24 * side as f32);
        // Bayangan pipih di bawah badan, supaya kelihatan duduk dan bukan melayang.
        let within = [x - 2.0 * wide, feet - wide, x + 2.0 * wide, feet + wide];
        canvas.fill(within, SHADOW, 0.7 * look.shade, 0.7 * wide, |px, py| (px - x).hypot((py - feet) * 4.0) - wide);
        let palette = sprites::palette(&FURS[picked(window, MENU_FUR, FURS.len())]);
        canvas.picture(left, top, side as usize, &sprites::picture(poses::SIT, sprites::ALL, side as usize, &palette));
    }
    for card in CARDS.map(|area| mapped(window, area)) {
        canvas.fill(card, look.card, 1.0, 1.0, rounded(card, 14.0 * unit));
    }
    for row in 1..5 {
        let [left, top, right, _] = mapped(window, [19, CARDS[1][1] + row * ROW, 212, 0]);
        canvas.fill([left, top, right, top + 1.0], look.fill, 1.0, 1.0, |_, _| -1.0);
    }
    let sizes = mapped(window, SIZES);
    canvas.fill(sizes, look.fill, 1.0, 1.0, rounded(sizes, 8.0 * unit));
    canvas
}

fn copy(canvas: &Canvas, hdc: HDC, left: i32, top: i32) {
    let height = canvas.pixels.len() as i32 / canvas.width.max(1);
    // SAFETY: ukuran di `info` sama dengan isi `pixels`.
    unsafe {
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: canvas.width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            ..zeroed()
        };
        let (width, rows) = (canvas.width as u32, height as u32);
        let pixels = canvas.pixels.as_ptr().cast();
        SetDIBitsToDevice(hdc, left, top, width, rows, 0, 0, 0, rows, pixels, &info, DIB_RGB_COLORS);
    }
}

fn draw_button(window: HWND, note: &NMCUSTOMDRAW) {
    let look = LOOK.get();
    let (id, unit) = (note.hdr.idFrom, scale(window));
    let is = |state: u32| note.uItemState & state != 0;
    // SAFETY: tanpa pointer.
    let on = unsafe { IsDlgButtonChecked(window, id as i32) } != 0;
    let area = area_of(window, id);
    let mut canvas = backdrop(window, area);
    let spot = float(area);
    let mut words = label(window, id);
    let fill = match () {
        () if is(CDIS_SELECTED) => mix(look.fill, SHADOW, 0.2),
        () if is(CDIS_HOT) => mix(look.fill, look.text, 0.1),
        () => look.fill,
    };
    let middle = (spot[1] + spot[3]) / 2.0;
    let mut corner = 10.0 * unit;
    match id {
        MENU_PAUSE | MENU_DANCE | MENU_CLOSE | MENU_STARTUP => {
            let right = spot[2] - 5.0 * unit;
            let track = [right - 42.0 * unit, middle - 12.0 * unit, right, middle + 12.0 * unit];
            let color = if on { look.accent } else { look.off };
            canvas.fill(track, color, 1.0, 1.0, rounded(track, 12.0 * unit));
            let x = if on { track[2] - 12.0 * unit } else { track[0] + 12.0 * unit };
            let knob = [x, middle, x, middle];
            let shadow = |px: f32, py: f32| (px - x).hypot(py - middle - unit) - 10.0 * unit;
            canvas.fill(grow(knob, 12.0 * unit), SHADOW, 0.25, 4.0 * unit, shadow);
            canvas.dot(x, middle, 10.0 * unit, 0xFFFFFF, 1.0);
        }
        MENU_QUIT => {
            corner = (spot[3] - spot[1]) / 2.0;
            canvas.fill(spot, fill, 1.0, 1.0, rounded(spot, corner));
        }
        MENU_SIZE.. => {
            corner = 7.0 * unit;
            let pill = grow(spot, -2.0 * unit);
            if on {
                canvas.fill(spot, SHADOW, 0.18, 4.0 * unit, rounded(pill, 6.0 * unit));
                canvas.fill(pill, look.raised, 1.0, 1.0, rounded(pill, 6.0 * unit));
            } else if is(CDIS_HOT) {
                canvas.fill(pill, fill, 1.0, 1.0, rounded(pill, 6.0 * unit));
            }
        }
        _ => {
            let (x, y, radius) = ((spot[0] + spot[2]) / 2.0, spot[1] + 31.0 * unit, 25.0 * unit);
            let circle = grow([x, y, x, y], radius);
            canvas.fill(circle, fill, 1.0, 1.0, |_, _| -1.0);
            let palette = sprites::palette(&FURS[(id - MENU_FUR).min(FURS.len() - 1)]);
            let size = (2.0 * radius) as usize;
            canvas.picture(circle[0] as i32, circle[1] as i32, size, &sprites::picture(poses::SIT, BUST, size, &palette));
            // Yang di luar lingkaran ditutup lagi dengan warna kotaknya.
            let away = |px: f32, py: f32| (px - x).hypot(py - y) - radius;
            canvas.fill(grow(circle, 1.0), look.card, 1.0, 1.0, |px, py| -away(px, py));
            if on {
                canvas.fill(grow(circle, 6.0 * unit), look.accent, 1.0, 1.0, |px, py| {
                    (away(px, py) - 3.5 * unit).abs() - 1.25 * unit
                });
            }
        }
    }
    if is(CDIS_FOCUS) && is(CDIS_SHOWKEYBOARDCUES) {
        let ring = rounded(grow(spot, -unit), corner - unit);
        canvas.fill(spot, look.text, 1.0, 1.0, |x, y| ring(x, y).abs() - unit);
    }
    copy(&canvas, note.hdc, note.rc.left, note.rc.top);
    let (letters, length) = text(window, id);
    let is_switch = matches!(id, MENU_PAUSE | MENU_DANCE | MENU_CLOSE | MENU_STARTUP);
    (words.left, words.right) = (words.left - area.left, words.right - area.left);
    (words.top, words.bottom) = (words.top - area.top, words.bottom - area.top);
    // Setelah tab: pintasan keyboard, di kanan dan lebih redup.
    let letters = &letters[..length as usize];
    let mut parts = letters.split(|letter| *letter == b'\t' as u16);
    let color = if is_switch || on || id == MENU_QUIT || id >= MENU_SIZE { look.text } else { look.quiet };
    let align = if is_switch { DT_LEFT } else { DT_CENTER };
    for (part, color, align) in [(parts.next(), color, align), (parts.next(), look.quiet, DT_RIGHT)] {
        let Some(part) = part else { continue };
        // SAFETY: `part` dan `words` hidup selama panggilan.
        unsafe {
            SetBkMode(note.hdc, TRANSPARENT as i32);
            SetTextColor(note.hdc, colorref(color));
            let style = align | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
            DrawTextW(note.hdc, part.as_ptr(), part.len() as i32, &mut words, style);
        }
    }
}

fn close(window: HWND) {
    // SAFETY: dipanggil dari thread yang membuat jendelanya.
    unsafe { DestroyWindow(window) };
    crate::guard_soon();
}

unsafe extern "system" fn on_message(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> isize {
    match message {
        WM_COMMAND if wparam as i32 == IDCANCEL => close(window),
        // Bagian atas `wparam` nol berarti tombolnya diklik.
        WM_COMMAND if wparam >= MENU_PAUSE && wparam < 0xFFFF => crate::choose(wparam),
        WM_CLOSE => close(window),
        WM_NOTIFY => {
            // SAFETY: semua pemberitahuan diawali NMHDR, dan jenis ini membawa NMCUSTOMDRAW.
            let note = unsafe { &*(lparam as *const NMCUSTOMDRAW) };
            if note.hdr.code != NM_CUSTOMDRAW || note.dwDrawStage != CDDS_PREPAINT {
                return 0;
            }
            draw_button(window, note);
            unsafe { SetWindowLongPtrW(window, DWLP_MSGRESULT as i32, CDRF_SKIPDEFAULT as isize) };
        }
        WM_ERASEBKGND => {
            let (hdc, mut dirty) = (wparam as HDC, RECT::default());
            unsafe { GetClipBox(hdc, &mut dirty) };
            let (width, height) = client_size(window);
            let (left, right) = (dirty.left.max(0), dirty.right.min(width));
            // Sepotong demi sepotong, supaya memorinya kecil.
            for top in (dirty.top.max(0)..dirty.bottom.min(height)).step_by(48) {
                let bottom = (top + 48).min(dirty.bottom.min(height));
                copy(&backdrop(window, RECT { left, top, right: right.max(left), bottom }), hdc, left, top);
            }
        }
        WM_CTLCOLORSTATIC => unsafe {
            SetBkMode(wparam as HDC, TRANSPARENT as i32);
            let is_hint = GetDlgCtrlID(lparam as HWND) as usize == HINT;
            SetTextColor(wparam as HDC, colorref(if is_hint { LOOK.get().quiet } else { LOOK.get().text }));
            return GetStockObject(NULL_BRUSH) as isize;
        },
        WM_DESTROY => {
            WINDOW.set(null_mut());
            unsafe { DestroyIcon(SendMessageW(window, WM_SETICON, ICON_BIG as usize, 0) as HICON) };
        }
        _ => return 0,
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::Graphics::Gdi::{CreateCompatibleDC, DT_CALCRECT, DeleteDC, GetDC, ReleaseDC, SelectObject};

    const NONE: Choices = Choices { fur: 0, size: 1, paused: false, dances: false, closeups: false, startup: false };

    /// Nomor semua kotak dan bulatan yang tercentang.
    fn checked(window: HWND) -> Vec<usize> {
        // SAFETY: `window` hidup selama tes.
        buttons().filter(|id| unsafe { IsDlgButtonChecked(window, *id as i32) } != 0).collect()
    }

    fn text_width(window: HWND, id: usize) -> i32 {
        let ((letters, length), mut area) = (text(window, id), RECT::default());
        // SAFETY: semua pointer menunjuk nilai lokal yang hidup selama panggilan.
        unsafe {
            let hdc = GetDC(window);
            let old = SelectObject(hdc, SendMessageW(window, WM_GETFONT, 0, 0) as _);
            DrawTextW(hdc, letters.as_ptr(), length, &mut area, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
            SelectObject(hdc, old);
            ReleaseDC(window, hdc);
        }
        area.right
    }

    fn with_window(choices: &Choices, test: impl FnOnce(HWND)) {
        let window = create(choices, &DARK);
        assert!(!window.is_null());
        test(window);
        // SAFETY: jendelanya dibuat di thread ini.
        unsafe { DestroyWindow(window) };
    }

    #[test]
    fn opens_with_the_current_choices_and_follows_changes() {
        with_window(&Choices { fur: 3, dances: true, ..NONE }, |window| {
            assert_eq!(checked(window), [MENU_FUR + 3, MENU_SIZE + 1, MENU_DANCE]);
            show(window, &Choices { fur: 5, size: 2, paused: true, closeups: true, startup: true, ..NONE });
            assert_eq!(checked(window), [MENU_FUR + 5, MENU_SIZE + 2, MENU_PAUSE, MENU_CLOSE, MENU_STARTUP]);
            show(window, &NONE);
            assert_eq!(checked(window), [MENU_FUR, MENU_SIZE + 1]);
        });
    }

    fn buttons() -> impl Iterator<Item = usize> {
        let sizes = MENU_SIZE..MENU_SIZE + SIDES.len();
        let switches = [MENU_PAUSE, MENU_DANCE, MENU_CLOSE, MENU_STARTUP];
        (MENU_FUR..MENU_FUR + FURS.len()).chain(sizes).chain(switches).chain([MENU_QUIT])
    }

    #[test]
    fn buttons_are_inside_the_window_and_never_overlap() {
        with_window(&NONE, |window| {
            let areas: Vec<RECT> = buttons().map(|id| area_of(window, id)).collect();
            for (i, a) in areas.iter().enumerate() {
                let (width, height) = client_size(window);
                assert!(a.left > 0 && a.top > 0 && a.right < width && a.bottom < height);
                for b in &areas[i + 1..] {
                    assert!(a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top);
                }
            }
        });
    }

    fn painted(window: HWND, id: usize) -> Vec<u32> {
        const SIDE: usize = 400;
        // SAFETY: gambarnya hidup sampai disalin, dan ukurannya sesuai.
        unsafe {
            let hdc = CreateCompatibleDC(null_mut());
            let pixels = crate::new_bitmap(hdc, SIDE).unwrap();
            SendMessageW(GetDlgItem(window, id as i32), WM_PRINTCLIENT, hdc as usize, PRF_CLIENT as isize);
            let copy = (*pixels).iter().map(|pixel| pixel & 0xFF_FFFF).collect();
            DeleteDC(hdc);
            copy
        }
    }

    #[test]
    fn only_chosen_buttons_are_yellow() {
        with_window(&Choices { fur: 2, closeups: true, ..NONE }, |window| {
            for id in buttons() {
                let pixels = painted(window, id);
                assert!(pixels.contains(&DARK.text) || pixels.contains(&DARK.quiet), "tombol {id} tanpa tulisan");
                let on = [MENU_FUR + 2, MENU_CLOSE].contains(&id);
                assert_eq!(pixels.contains(&DARK.accent), on, "tombol {id}");
            }
        });
    }

    #[test]
    fn no_text_is_cut_off() {
        with_window(&NONE, |window| {
            for id in buttons() {
                let (text, room) = (text_width(window, id), label(window, id));
                assert!(text > 10, "tombol {id} tanpa tulisan");
                assert!(text <= room.right - room.left, "tombol {id}: {text} px di {} px", room.right - room.left);
            }
            // Catatan kaki paling banyak dua baris.
            let room = area_of(window, HINT);
            let lines = (text_width(window, HINT) as f32 / (room.right - room.left) as f32 * 1.1).ceil() as i32;
            assert!(lines <= 2, "catatannya {lines} baris");
        });
    }

    #[test]
    fn painting_in_pieces_gives_the_same_picture() {
        with_window(&Choices { fur: 1, ..NONE }, |window| {
            let (width, height) = client_size(window);
            let whole = backdrop(window, RECT { left: 0, top: 0, right: width, bottom: height });
            assert_eq!(whole.pixels.len(), (width * height) as usize);
            let part = backdrop(window, RECT { left: 300, top: 150, right: 420, bottom: 260 });
            for (y, row) in part.pixels.chunks_exact(120).enumerate() {
                let start = (150 + y) * width as usize + 300;
                assert_eq!(row, &whole.pixels[start..start + 120]);
            }
        });
    }

    #[test]
    fn text_is_readable_in_light_and_dark() {
        let light = |color: u32| {
            let channel = |shift: u32| {
                let value = (color >> shift & 255) as f32 / 255.0;
                if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0) + 0.05
        };
        for look in [&DARK, &LIGHT] {
            for (text, back) in [
                (look.text, look.back), (look.text, look.card), (look.text, look.fill), (look.text, look.raised),
                (look.quiet, look.back), (look.quiet, look.card),
            ] {
                let ratio = light(text).max(light(back)) / light(text).min(light(back));
                assert!(ratio >= 4.5, "kontras {text:06X} di {back:06X} cuma {ratio:.1}");
            }
        }
    }

    #[test]
    fn the_cat_on_the_cushion_has_the_chosen_color_and_size() {
        let seen = |size: usize, fur: usize| {
            let mut count = 0;
            with_window(&Choices { fur: 1, size, ..NONE }, |window| {
                let area = mapped(window, HERO).map(|side| side as i32);
                let area = RECT { left: area[0], top: area[1], right: area[2], bottom: area[3] };
                count = backdrop(window, area).pixels.iter().filter(|pixel| **pixel == FURS[fur].coat).count();
                let (_, top, side) = seat(window);
                assert!(top + side * 40 / 160 > 0, "telinganya terpotong di ukuran {size}");
            });
            count
        };
        let [small, middle, big] = [0, 1, 2].map(|size| seen(size, 1));
        assert!(small > 500 && middle > small * 3 / 2 && big > middle * 3 / 2, "{small} {middle} {big}");
        assert_eq!(seen(1, 5), 0, "warna yang tidak dipilih");
    }
}
