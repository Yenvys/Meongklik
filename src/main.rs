#![windows_subsystem = "windows"]

mod cat;
mod fluffy;
mod fullscreen;
mod panel;
mod pointer;
mod poses;
mod settings;
mod sprites;
mod volume;

use cat::{ANCHOR, CLOSE_ANCHOR, Cat, Input, View};
use std::{
    cell::{Cell, RefCell},
    mem::zeroed,
    ptr::{null, null_mut, slice_from_raw_parts_mut},
    sync::atomic::{AtomicU32, Ordering},
    time::Instant,
};
use windows_sys::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, FILETIME, GetLastError, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM},
        Graphics::Gdi::{
            AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateCompatibleDC,
            CreateDIBSection, DIB_RGB_COLORS, DeleteObject, GetMonitorInfoW, HDC, MONITOR_DEFAULTTONEAREST,
            MONITORINFO, MonitorFromPoint, SelectObject,
        },
        System::{
            Diagnostics::Debug::{EXCEPTION_POINTERS, SetUnhandledExceptionFilter},
            LibraryLoader::GetModuleHandleW,
            Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS},
            ProcessStatus::K32EmptyWorkingSet,
            RemoteDesktop::{NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification},
            SystemInformation::GetTickCount,
            Threading::{CreateMutexW, GetCurrentProcess, GetSystemTimes, INFINITE},
        },
        UI::{
            HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext},
            Input::{
                GetRawInputBuffer,
                KeyboardAndMouse::{
                    GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
                    RegisterHotKey, VK_LBUTTON, VK_RBUTTON,
                },
                RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RIDEV_INPUTSINK, RIDEV_REMOVE, RegisterRawInputDevices,
            },
            Shell::{NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW, Shell_NotifyIconW},
            WindowsAndMessaging::*,
        },
    },
    core::w,
};
use volume::Volume;

const TICK: usize = 1;
const GUARD: usize = 2;
const WATCH: usize = 3;
const MOVING_MS: u32 = 10;
const IDLE_MS: u32 = 100;
/// Memori dilepas segera setelah ada yang baru dibuka, lalu makin jarang sampai `GUARD_MS`.
const FIRST_GUARD_MS: u32 = 60;
const GUARD_MS: u32 = 30_000;
/// Seberapa sering dicek apakah ada aplikasi fullscreen.
const WATCH_MS: u32 = 1_000;
/// Gambar nempel pertama dan terakhir untuk tiap ukuran. Di luar itu, kucingnya lebih kecil dari kucing Besar.
const CLOSE_STEPS: [(usize, usize); 3] = [(0, 53), (0, 53), (2, 51)];
const WM_TRAY: u32 = WM_APP + 1;
/// Aplikasi dibuka lagi padahal sudah jalan.
const WM_OPENED_AGAIN: u32 = WM_APP + 2;
// Nomor pilihan di menu dan jendela setting. 1 dan 2 dipakai Windows untuk Enter dan Esc.
const MENU_PAUSE: usize = 3;
const MENU_QUIT: usize = 4;
const MENU_STARTUP: usize = 5;
const MENU_DANCE: usize = 6;
const MENU_SETTINGS: usize = 7;
const MENU_CLOSE: usize = 8;
/// Warna pertama, sisanya berurutan.
const MENU_FUR: usize = 10;
/// Ukuran pertama, sisanya berurutan.
const MENU_SIZE: usize = 20;

static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    /// Layar sedang terkunci. Tidak di dalam App, karena `with_app` bisa melewatkan pesannya.
    static LOCKED: Cell<bool> = const { Cell::new(false) };
}

/// Dilewati kalau App sedang dipakai, karena Windows bisa memanggil `on_message` dari dalam panggilan lain.
fn with_app(f: impl FnOnce(&mut App)) {
    APP.with(|cell| {
        if let Ok(mut app) = cell.try_borrow_mut()
            && let Some(app) = app.as_mut()
        {
            f(app);
        }
    });
}

/// Keadaan semua pilihan di menu dan jendela setting.
struct Choices {
    fur: usize,
    /// Nomor ukuran di `sprites::SIDES`.
    size: usize,
    paused: bool,
    dances: bool,
    closeups: bool,
    startup: bool,
}

struct App {
    window: HWND,
    canvas: HDC,
    /// Isi bitmap yang terpasang di `canvas`, `side` x `side` piksel. Ketiganya cuma diganti di `fit`.
    pixels: *mut [u32],
    side: usize,
    /// Nomor ukuran di `sprites::SIDES`.
    size: usize,
    /// Nomor warna di `sprites::FURS`.
    fur: usize,
    palette: [u32; 256],
    icon: HICON,
    cat: Cat,
    /// Posisi dan gambar yang sekarang tampil.
    shown: Option<(i32, i32, View)>,
    target: (i32, i32),
    moving: bool,
    paused: bool,
    /// Dijeda, atau ada aplikasi fullscreen.
    hidden: bool,
    /// Pointer tunggu milik Windows.
    busy_pointers: [HCURSOR; 2],
    last: Instant,
    last_input: u32,
    /// Kapan kucing mulai tampil, memakai jam yang sama dengan `last_input`.
    shown_from: u32,
    /// Hasil `battery`, dibaca tiap `WATCH_MS`.
    power: (bool, bool),
    load: Load,
    volume: Volume,
    /// Joget pas ada musik.
    dances: bool,
    /// Boleh nempel ke layar.
    closeups: bool,
    /// Jarak ke perawatan berikutnya.
    guard_ms: u32,
}

impl App {
    fn new(window: HWND) -> Option<Self> {
        // SAFETY: tanpa pointer.
        unsafe {
            let canvas = CreateCompatibleDC(null_mut());
            let size = settings::size();
            let side = sprites::SIDES[size];
            let pixels = new_bitmap(canvas, side)?;
            let (x, y) = pointer_position().unwrap_or_default();
            let fur = settings::fur();
            let palette = sprites::palette(&sprites::FURS[fur]);
            let scale = sprites::SIDES[size] as f32 / sprites::SIZE as f32;
            let mut cat = Cat::new(x as f32 / scale - 70.0, y as f32 / scale, std::process::id());
            cat.greet();
            Some(Self {
                window,
                canvas,
                pixels,
                side,
                size,
                fur,
                icon: tray_icon(&palette),
                palette,
                cat,
                shown: None,
                target: (x, y),
                moving: true,
                paused: false,
                hidden: false,
                busy_pointers: [IDC_WAIT, IDC_APPSTARTING].map(|id| LoadCursorW(null_mut(), id)),
                last: Instant::now(),
                last_input: last_input(),
                shown_from: GetTickCount(),
                power: battery(&power_status()),
                load: Load::new(),
                volume: Volume::new(),
                dances: settings::dances(),
                closeups: settings::closeups(),
                guard_ms: FIRST_GUARD_MS,
            })
        }
    }

    /// `pointer` dari `pointer_position`.
    fn tick(&mut self, pointer: Option<(i32, i32)>) {
        let dt = self.last.elapsed().as_secs_f32().min(1.0);
        self.last = Instant::now();
        let Some(target) = pointer else {
            self.settle();
            read_mouse(); // Klik di layar kunci jangan dibalas nanti.
            self.set_moving(false);
            return;
        };
        let input = self.input(target);
        self.cat.update(&input, dt);
        self.draw();
        // Timer 100 ms sebenarnya berbunyi tiap 109 ms, jadi satu dari sebelas gambar tingkah akan terlewat.
        self.set_moving(self.cat.busy() || self.cat.acting() || target != self.target);
        self.target = target;
    }

    /// Yang terjadi sejak dibaca terakhir, dengan pointer di `target`.
    fn input(&mut self, target: (i32, i32)) -> Input {
        // Dibaca sebelum event mouse, supaya gerak mouse tidak disangka ketikan.
        let last_input = last_input();
        let mouse = read_mouse();
        let input = Input {
            x: target.0 as f32 / self.scale(),
            y: target.1 as f32 / self.scale(),
            left: mouse.left,
            right: mouse.right,
            wheel: mouse.wheel,
            volume: self.volume.changed(),
            typed: last_input != self.last_input && !mouse.any,
            waiting: self.busy_pointers.contains(&pointer_shape()),
            held: main_button_is_down(),
            cpu: self.load.sample(),
            sound: if self.dances { self.volume.loudness() } else { 0.0 },
            away: away(self.last_input, self.shown_from, last_input),
            low: self.power.0,
            plugged: self.power.1,
            closeups: self.closeups,
        };
        self.last_input = last_input;
        input
    }

    /// Layar baru saja dikunci. Input yang menguncinya mungkin belum sempat dibaca.
    fn lock(&mut self) {
        // Kalau tick terakhirnya sudah lama, komputernya baru bangun dari tidur, dan input itu yang membangunkannya.
        if self.last.elapsed().as_secs() < 1 {
            self.last_input = last_input();
        }
    }

    fn set_moving(&mut self, moving: bool) {
        if moving != self.moving {
            self.moving = moving;
            self.start_ticking();
        }
    }

    fn start_ticking(&self) {
        // SAFETY: `window` hidup selama App ada.
        unsafe { SetTimer(self.window, TICK, if self.moving { MOVING_MS } else { IDLE_MS }, None) };
    }

    /// Posisi dan gambar yang seharusnya tampil.
    fn aim(&self) -> (i32, i32, View) {
        let mut view = self.cat.view();
        let close = view.index >= poses::CLOSE;
        let (step, (first, last)) = (view.index.saturating_sub(poses::CLOSE), CLOSE_STEPS[self.size]);
        if close {
            view.index = poses::CLOSE + step.clamp(first, last);
        }
        let side = sprites::view_side(view.index, self.size);
        let zoom = side as f32 / sprites::frame_side(view.index) as f32;
        let anchor = if close { CLOSE_ANCHOR } else { ANCHOR };
        let (x, y) = (self.cat.x * self.scale(), self.cat.y * self.scale());
        let mut corner = ((x - anchor.0 * zoom).round() as i32, (y - anchor.1 * zoom).round() as i32);
        if close {
            // Langkah yang sebenarnya, bukan gambarnya, supaya jendelanya tetap pulang selama gambarnya ditahan.
            corner = place(corner, side as i32, screen_at(x as i32, y as i32), step, first);
        }
        (corner.0, corner.1, view)
    }

    fn draw(&mut self) {
        let (x, y, view) = self.aim();
        if self.shown == Some((x, y, view)) {
            return;
        }
        let same_picture = self.shown.is_some_and(|(_, _, old)| old == view);
        if !same_picture && !self.fit(sprites::view_side(view.index, self.size)) {
            // Gambar lama dibiarkan, dan dicoba lagi di tick berikutnya.
            return;
        }
        self.shown = Some((x, y, view));
        if same_picture {
            // Geser saja lebih murah daripada mengirim gambarnya lagi.
            // SAFETY: tanpa gambar baru, Windows cuma memakai posisinya.
            unsafe {
                UpdateLayeredWindow(self.window, null_mut(), &POINT { x, y }, null(), null_mut(), null(), 0, null(), 0)
            };
            return;
        }
        self.paint(view);
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let side = self.side as i32;
        // SAFETY: semua pointer menunjuk nilai lokal yang hidup selama panggilan.
        unsafe {
            UpdateLayeredWindow(
                self.window,
                null_mut(),
                &POINT { x, y },
                &SIZE { cx: side, cy: side },
                self.canvas,
                &POINT { x: 0, y: 0 },
                0,
                &blend,
                ULW_ALPHA,
            )
        };
    }

    /// Pasang kanvas `side` x `side` piksel. Kalau gagal, yang lama tetap terpasang.
    fn fit(&mut self, side: usize) -> bool {
        if side == self.side {
            return true;
        }
        let Some(pixels) = new_bitmap(self.canvas, side) else { return false };
        (self.pixels, self.side) = (pixels, side);
        // Sisa memori sebelumnya dilepas dulu. Kalau tidak, kanvas besar di atasnya bisa membuat totalnya lewat 1 MB.
        // SAFETY: cuma mengurangi memori yang sedang ditahan, isinya tetap.
        unsafe { K32EmptyWorkingSet(GetCurrentProcess()) };
        self.guard_soon();
        true
    }

    fn paint(&mut self, view: View) {
        // SAFETY: bitmapnya masih terpilih di `canvas`, dan panjang `pixels` berasal dari `new_bitmap` sendiri.
        let canvas = unsafe { &mut *self.pixels };
        sprites::paint(view, &self.palette, self.side, canvas);
    }

    /// Piksel layar per piksel gambar. Aturan kucing memakai piksel gambar, jadi jarak dan larinya ikut membesar.
    fn scale(&self) -> f32 {
        sprites::SIDES[self.size] as f32 / sprites::SIZE as f32
    }

    fn set_size(&mut self, size: usize) {
        if !self.fit(sprites::SIDES[size]) {
            return;
        }
        let old = self.scale();
        self.size = size;
        settings::save_size(size);
        // Jaraknya ke pointer tetap sama menurut kucing, supaya tidak tiba-tiba menimpa pointer.
        let moved = |cat: f32, pointer: i32| cat + pointer as f32 / self.scale() - pointer as f32 / old;
        let (x, y) = (moved(self.cat.x, self.target.0), moved(self.cat.y, self.target.1));
        self.cat = self.cat.moved_to(x, y);
        self.shown = None;
        self.draw();
    }

    fn set_fur(&mut self, fur: usize) {
        self.fur = fur;
        settings::save_fur(fur);
        self.palette = sprites::palette(&sprites::FURS[fur]);
        let old = std::mem::replace(&mut self.icon, tray_icon(&self.palette));
        tray(self.window, NIM_MODIFY, self.icon);
        // SAFETY: Windows sudah menyalin ikon baru, jadi yang lama tidak dipakai lagi.
        unsafe { DestroyIcon(old) };
        // Kalau sedang sembunyi, jendelanya tetap tersembunyi.
        self.shown = None;
        self.draw();
    }

    fn toggle_dance(&mut self) {
        self.dances = !self.dances;
        settings::save_dances(self.dances);
        // Selama jogetnya mati kucing tidak mendengar apa-apa, dan itu bukan hening atau lagu yang habis.
        self.cat.restart_hush();
    }

    fn toggle_closeups(&mut self) {
        self.closeups = !self.closeups;
        settings::save_closeups(self.closeups);
    }

    /// Dipakai selama kucingnya tidak kelihatan. Yang besar dikecilkan sekarang. Kalau tidak, kanvasnya menganggur
    /// dan kucing besarnya sekilas muncul lagi nanti.
    fn settle(&mut self) {
        self.cat.forget();
        self.draw();
    }

    /// Mulai lagi melepas memori dengan sering.
    fn guard_soon(&mut self) {
        self.guard_ms = FIRST_GUARD_MS;
        // SAFETY: timer milik jendela di thread ini.
        unsafe { SetTimer(self.window, GUARD, self.guard_ms, None) };
    }

    fn toggle_pause(&mut self) {
        self.paused = !self.paused;
        self.show_or_hide();
    }

    fn show_or_hide(&mut self) {
        let hide = self.paused || pointer_position().map_or(self.hidden, fullscreen::active);
        if hide != self.hidden {
            self.set_hidden(hide);
        }
    }

    fn set_hidden(&mut self, hide: bool) {
        self.hidden = hide;
        // SAFETY: `window` hidup selama App ada.
        unsafe {
            if hide {
                KillTimer(self.window, TICK);
                ShowWindow(self.window, SW_HIDE);
                self.settle();
                listen_to_mouse(self.window, false);
                read_mouse(); // Buang sisa antrean supaya tidak terbaca saat lanjut.
                pointer::restore();
            } else {
                ShowWindow(self.window, SW_SHOWNOACTIVATE);
                self.last = Instant::now();
                // Selama sembunyi user tetap memakai komputernya, jadi bukan pergi.
                (self.last_input, self.shown_from) = (last_input(), GetTickCount());
                listen_to_mouse(self.window, true);
                self.start_ticking();
                pointer::apply();
            }
        }
    }
}

/// Ganti bitmap di `canvas` dengan yang kosong berukuran `side` x `side`, dan hapus yang lama.
fn new_bitmap(canvas: HDC, side: usize) -> Option<*mut [u32]> {
    // SAFETY: bitmap baru tetap terpilih di `canvas` sampai diganti, jadi pikselnya valid sampai saat itu.
    unsafe {
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: side as i32,
            biHeight: -(side as i32),
            biPlanes: 1,
            biBitCount: 32,
            ..zeroed()
        };
        let mut pixels = null_mut();
        let bitmap = CreateDIBSection(canvas, &info, DIB_RGB_COLORS, &mut pixels, null_mut(), 0);
        // Null kalau bitmapnya gagal dibuat atau gagal dipasang.
        let old = SelectObject(canvas, bitmap);
        if old.is_null() {
            DeleteObject(bitmap);
            return None;
        }
        DeleteObject(old);
        Some(slice_from_raw_parts_mut(pixels.cast(), side * side))
    }
}

/// Pojok jendela nempel di langkah `step`, digeser ke dalam `screen` pelan-pelan dari langkah `first` sampai 9.
/// Mulai langkah 49 kembali ke tempatnya.
fn place(corner: (i32, i32), side: i32, screen: RECT, step: usize, first: usize) -> (i32, i32) {
    let (step, first) = (step as f32, first as f32);
    let share = ((step - first) / (9.0 - first)).min((53.0 - step) / 4.0).clamp(0.0, 1.0);
    let slide = |at: i32, from: i32, to: i32| at + ((at.min(to - side).max(from) - at) as f32 * share).round() as i32;
    (slide(corner.0, screen.left, screen.right), slide(corner.1, screen.top, screen.bottom))
}

/// Layar tempat titik itu berada. Kalau tidak terbaca, dianggap tanpa tepi, jadi tidak ada yang digeser.
fn screen_at(x: i32, y: i32) -> RECT {
    let endless = RECT { left: i32::MIN, top: i32::MIN, right: i32::MAX, bottom: i32::MAX };
    let mut monitor =
        MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, rcMonitor: endless, ..Default::default() };
    // SAFETY: `monitor` hidup selama panggilan, dan tidak diisi kalau gagal.
    unsafe { GetMonitorInfoW(MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST), &mut monitor) };
    monitor.rcMonitor
}

/// Kosong saat layar terkunci atau dialog UAC.
fn pointer_position() -> Option<(i32, i32)> {
    let mut point = POINT { x: 0, y: 0 };
    // Layar kunci yang bergambar tampil di desktop biasa, jadi di sana posisinya tetap terbaca.
    // SAFETY: `point` hidup selama panggilan.
    (!LOCKED.get() && unsafe { GetCursorPos(&mut point) } != 0).then_some((point.x, point.y))
}

fn pointer_shape() -> HCURSOR {
    let mut info = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
    // SAFETY: `info` hidup selama panggilan, dan tetap nol kalau gagal.
    unsafe { GetCursorInfo(&mut info) };
    info.hCursor
}

/// Cuma tombol mouse yang dibaca di sini, bukan keyboard.
fn main_button_is_down() -> bool {
    // SAFETY: tanpa pointer.
    unsafe {
        let button = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON } else { VK_LBUTTON };
        GetAsyncKeyState(i32::from(button)) < 0
    }
}

/// Yang dilakukan mouse sejak dibaca terakhir.
#[derive(Default)]
struct Mouse {
    any: bool,
    left: bool,
    right: bool,
    wheel: bool,
}

fn listen_to_mouse(window: HWND, on: bool) {
    let mouse = RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: 2,
        dwFlags: if on { RIDEV_INPUTSINK } else { RIDEV_REMOVE },
        hwndTarget: if on { window } else { null_mut() },
    };
    // SAFETY: `mouse` hidup selama panggilan. Kalau gagal, kucing cuma tidak bereaksi ke klik dan scroll.
    unsafe { RegisterRawInputDevices(&mouse, 1, size_of::<RAWINPUTDEVICE>() as u32) };
}

/// Baca semua event mouse yang mengantre sekaligus.
fn read_mouse() -> Mouse {
    let mut mouse = Mouse::default();
    let mut buffer = [0u64; 512];
    loop {
        let mut size = size_of_val(&buffer) as u32;
        // SAFETY: buffer sejajar 8 byte, dan Windows menulis paling banyak `size` byte.
        let count = unsafe {
            GetRawInputBuffer(buffer.as_mut_ptr().cast(), &mut size, size_of::<RAWINPUTHEADER>() as u32)
        };
        if count == 0 || count == u32::MAX {
            return mouse;
        }
        let mut event = buffer.as_ptr().cast::<RAWINPUT>();
        for _ in 0..count {
            // SAFETY: cuma mouse yang didaftarkan. Event berikutnya ada di kelipatan 8 byte setelah `dwSize`.
            unsafe {
                let buttons = u32::from((*event).data.mouse.Anonymous.Anonymous.usButtonFlags);
                mouse.any = true;
                mouse.left |= buttons & RI_MOUSE_LEFT_BUTTON_DOWN != 0;
                mouse.right |= buttons & RI_MOUSE_RIGHT_BUTTON_DOWN != 0;
                mouse.wheel |= buttons & (RI_MOUSE_WHEEL | RI_MOUSE_HWHEEL) != 0;
                event = event.byte_add(((*event).header.dwSize as usize).next_multiple_of(8));
            }
        }
    }
}

/// Waktu input terakhir di seluruh Windows, tanpa tahu tombol apa.
fn last_input() -> u32 {
    let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    // SAFETY: `info` hidup selama panggilan.
    unsafe { GetLastInputInfo(&mut info) };
    info.dwTime
}

/// Detik dari input sebelumnya sampai input `now`. Kalau kucing baru tampil sesudah `before`, dihitung sejak tampil.
fn away(before: u32, shown_from: u32, now: u32) -> f32 {
    // Jamnya kembali ke nol tiap 49 hari, dan kadang mundur sedikit. Mundur sampai semenit bukan pergi.
    let since = |from: u32| {
        let gap = now.wrapping_sub(from);
        if gap > u32::MAX - 60_000 { 0 } else { gap }
    };
    since(before).min(since(shown_from)) as f32 / 1000.0
}

fn power_status() -> SYSTEM_POWER_STATUS {
    // Kalau gagal dibaca, colokannya tetap tidak diketahui.
    let mut status = SYSTEM_POWER_STATUS { ACLineStatus: 255, ..Default::default() };
    // SAFETY: `status` hidup selama panggilan.
    unsafe { GetSystemPowerStatus(&mut status) };
    status
}

/// Apakah baterainya 20% ke bawah, dan apakah sedang dicolok. Yang tidak diketahui dianggap aman.
fn battery(status: &SYSTEM_POWER_STATUS) -> (bool, bool) {
    // Bit 128: tidak ada baterai. Ikut menyala di 255, yaitu tidak diketahui.
    let known = status.BatteryFlag & 128 == 0 && status.ACLineStatus != 255;
    (known && status.BatteryLifePercent <= 20, status.ACLineStatus != 0)
}

/// Beban CPU seluruh komputer, dihitung ulang tiap detik.
struct Load {
    idle: u64,
    total: u64,
    at: Instant,
    value: f32,
}

impl Load {
    fn new() -> Self {
        let (idle, total) = cpu_times();
        Self { idle, total, at: Instant::now(), value: 0.0 }
    }

    fn sample(&mut self) -> f32 {
        if self.at.elapsed().as_secs() >= 1 {
            let (idle, total) = cpu_times();
            let spent = total.saturating_sub(self.total).max(1);
            self.value = 1.0 - idle.saturating_sub(self.idle) as f32 / spent as f32;
            *self = Self { idle, total, at: Instant::now(), value: self.value };
        }
        self.value
    }
}

/// Waktu nganggur dan waktu total semua core.
fn cpu_times() -> (u64, u64) {
    let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut idle, mut kernel, mut user) = (zero, zero, zero);
    // SAFETY: ketiganya hidup selama panggilan.
    unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
    let ticks = |time: FILETIME| u64::from(time.dwHighDateTime) << 32 | u64::from(time.dwLowDateTime);
    (ticks(idle), ticks(kernel) + ticks(user)) // Waktu kernel sudah termasuk nganggur.
}

/// Mulai lagi melepas memori dengan sering, karena jendela atau menu baru saja dibuka, diubah, atau ditutup.
fn guard_soon() {
    with_app(App::guard_soon);
}

fn next_guard(ms: u32) -> u32 {
    (ms * 2).min(GUARD_MS)
}

fn tray_icon(palette: &[u32; 256]) -> HICON {
    // SAFETY: tanpa pointer.
    let size = unsafe { GetSystemMetrics(SM_CXSMICON) }.max(16);
    pointer::make_icon(size, true, &sprites::icon(size as usize, palette))
}

fn tray(window: HWND, action: u32, picture: HICON) {
    // SAFETY: struct nol valid, dan `cbSize` diisi sebelum dipakai.
    unsafe {
        let mut icon: NOTIFYICONDATAW = zeroed();
        icon.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        icon.hWnd = window;
        icon.uID = 1;
        icon.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        icon.uCallbackMessage = WM_TRAY;
        icon.hIcon = picture;
        for (slot, unit) in icon.szTip.iter_mut().zip("Meongklik".encode_utf16()) {
            *slot = unit;
        }
        Shell_NotifyIconW(action, &icon);
    }
}

fn choices() -> Choices {
    let startup = settings::runs_at_startup();
    let mut choices = Choices { fur: 0, size: 1, paused: false, dances: false, closeups: false, startup };
    with_app(|app| {
        (choices.fur, choices.size, choices.paused) = (app.fur, app.size, app.paused);
        (choices.dances, choices.closeups) = (app.dances, app.closeups);
    });
    choices
}

/// Jalankan satu pilihan dari menu atau jendela setting.
fn choose(choice: usize) {
    match choice {
        MENU_SETTINGS => panel::open(),
        MENU_PAUSE => with_app(App::toggle_pause),
        MENU_DANCE => with_app(App::toggle_dance),
        MENU_CLOSE => with_app(App::toggle_closeups),
        MENU_STARTUP => settings::set_runs_at_startup(!settings::runs_at_startup()),
        MENU_QUIT => {
            let mut window = null_mut();
            with_app(|app| window = app.window);
            // SAFETY: App tidak dipinjam lagi, jadi WM_DESTROY bisa diproses.
            unsafe { DestroyWindow(window) };
        }
        choice if choice >= MENU_SIZE => with_app(|app| app.set_size(choice - MENU_SIZE)),
        choice if choice >= MENU_FUR => with_app(|app| app.set_fur(choice - MENU_FUR)),
        _ => {}
    }
    panel::refresh();
    guard_soon();
}

fn show_menu(window: HWND) {
    let now = choices();
    // SAFETY: menu dihapus sebelum fungsi selesai. App tidak dipinjam selama menu terbuka, jadi kucing tetap jalan.
    let choice = unsafe {
        let (menu, colors) = (CreatePopupMenu(), CreatePopupMenu());
        let check = |on| if on { MF_CHECKED } else { MF_STRING };
        for (i, option) in sprites::FURS.iter().enumerate() {
            AppendMenuW(colors, check(i == now.fur), MENU_FUR + i, option.name);
        }
        AppendMenuW(menu, MF_STRING, MENU_SETTINGS, w!("Setting"));
        AppendMenuW(menu, MF_POPUP, colors as usize, w!("Warna"));
        let label = if now.paused { w!("Lanjut\tCtrl+Alt+K") } else { w!("Jeda\tCtrl+Alt+K") };
        AppendMenuW(menu, MF_STRING, MENU_PAUSE, label);
        AppendMenuW(menu, check(now.dances), MENU_DANCE, w!("Joget pas ada musik"));
        AppendMenuW(menu, check(now.closeups), MENU_CLOSE, w!("Nempel ke layar"));
        AppendMenuW(menu, check(now.startup), MENU_STARTUP, w!("Jalan saat Windows nyala"));
        AppendMenuW(menu, MF_STRING, MENU_QUIT, w!("Keluar"));
        let (x, y) = pointer_position().unwrap_or_default();
        // Tanpa ini menu tidak menutup saat user klik di tempat lain.
        SetForegroundWindow(window);
        guard_soon();
        let choice = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, x, y, 0, window, null());
        DestroyMenu(menu);
        choice
    };
    choose(choice as usize);
}

unsafe extern "system" fn on_message(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_TIMER if wparam == TICK => with_app(|app| app.tick(pointer_position())),
        WM_TIMER if wparam == GUARD => {
            with_app(|app| {
                // Dilepas dulu, supaya yang ditarik dua langkah berikutnya tidak menumpuk di atas sisa sebelumnya.
                unsafe { K32EmptyWorkingSet(GetCurrentProcess()) };
                // Saat Windows baru nyala, ikon tray kadang ditolak. Kalau sudah ada, ini tidak berpengaruh.
                tray(window, NIM_ADD, app.icon);
                app.volume.open();
                app.guard_ms = next_guard(app.guard_ms);
                // Paling akhir, karena dua langkah di atas menarik banyak memori yang jarang dipakai.
                unsafe {
                    SetTimer(window, GUARD, app.guard_ms, None);
                    K32EmptyWorkingSet(GetCurrentProcess());
                }
            });
        }
        WM_TIMER if wparam == WATCH => with_app(|app| {
            app.power = battery(&power_status());
            app.show_or_hide();
        }),
        WM_WTSSESSION_CHANGE => match wparam as u32 {
            WTS_SESSION_LOCK if !LOCKED.replace(true) => with_app(App::lock),
            WTS_SESSION_UNLOCK => LOCKED.set(false),
            _ => {}
        },
        WM_HOTKEY => choose(MENU_PAUSE),
        // Mungkin headset, jadi speaker utamanya ikut berganti.
        WM_DEVICECHANGE => guard_soon(),
        WM_TRAY if lparam as u32 == WM_RBUTTONUP => show_menu(window),
        WM_TRAY if lparam as u32 == WM_LBUTTONUP => panel::open(),
        WM_OPENED_AGAIN => panel::open(),
        WM_ENDSESSION if wparam != 0 => pointer::restore(),
        WM_DESTROY => {
            tray(window, NIM_DELETE, null_mut());
            // SAFETY: jendelanya masih ada sampai pesan ini selesai.
            unsafe {
                WTSUnRegisterSessionNotification(window);
                PostQuitMessage(0);
            }
        }
        _ if message == TASKBAR_CREATED.load(Ordering::Relaxed) => {
            with_app(|app| tray(window, NIM_ADD, app.icon));
        }
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    0
}

unsafe extern "system" fn on_crash(_: *const EXCEPTION_POINTERS) -> i32 {
    pointer::restore();
    0 // EXCEPTION_CONTINUE_SEARCH: biarkan Windows menangani crash seperti biasa.
}

fn create_window() -> Option<HWND> {
    // SAFETY: semua string statis, dan `on_message` cocok dengan WNDPROC.
    unsafe {
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(on_message),
            hInstance: instance,
            lpszClassName: w!("Meongklik"),
            ..zeroed()
        };
        RegisterClassW(&class);
        let window = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            w!("Meongklik"),
            w!("Meongklik"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        (!window.is_null()).then_some(window)
    }
}

fn pump() {
    // SAFETY: `message` diisi PeekMessageW sebelum dipakai.
    unsafe {
        let mut message: MSG = zeroed();
        loop {
            // Event mouse sengaja tidak membangunkan loop. Mereka menunggu dibaca sekaligus di `App::tick`.
            MsgWaitForMultipleObjectsEx(0, null(), INFINITE, QS_ALLINPUT & !QS_RAWINPUT, MWMO_INPUTAVAILABLE);
            for (from, to) in [(0, WM_INPUT - 1), (WM_INPUT + 1, u32::MAX)] {
                while PeekMessageW(&mut message, null_mut(), from, to, PM_REMOVE) != 0 {
                    if message.message == WM_QUIT {
                        return;
                    }
                    if !panel::takes(&message) {
                        DispatchMessageW(&message);
                    }
                }
            }
        }
    }
}

fn main() {
    let silent = std::env::args().any(|arg| arg == settings::SILENT);
    // SAFETY: dipanggil sekali di awal, sebelum ada jendela.
    unsafe {
        CreateMutexW(null(), 0, w!("Local\\Meongklik"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if !silent {
                let running = FindWindowW(w!("Meongklik"), null());
                // Yang baru dibuka user cuma proses ini, jadi izin tampil di depan harus dioper.
                AllowSetForegroundWindow(ASFW_ANY);
                PostMessageW(running, WM_OPENED_AGAIN, 0, 0);
            }
            return;
        }
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        SetUnhandledExceptionFilter(Some(on_crash));
    }
    std::panic::set_hook(Box::new(|_| pointer::restore()));
    // Sisa titik kalau sesi sebelumnya dimatikan paksa.
    pointer::restore();

    let Some(window) = create_window() else { return };
    let Some(app) = App::new(window) else { return };
    APP.with(|cell| *cell.borrow_mut() = Some(app));
    // SAFETY: `window` valid sampai WM_DESTROY, dan loop berhenti setelahnya.
    unsafe {
        TASKBAR_CREATED.store(RegisterWindowMessageW(w!("TaskbarCreated")), Ordering::Relaxed);
        with_app(|app| tray(window, NIM_ADD, app.icon));
        // Gagal kalau kombinasinya dipakai aplikasi lain. Jeda tetap bisa lewat tray.
        RegisterHotKey(window, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, u32::from(b'K'));
        // Kalau gagal, layar terkunci cuma ketahuan dari pointer yang tidak terbaca.
        WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION);
        ShowWindow(window, SW_SHOWNOACTIVATE);
        with_app(|app| app.start_ticking());
        guard_soon();
        SetTimer(window, WATCH, WATCH_MS, None);
        pointer::apply();
        listen_to_mouse(window, true);
        if !silent {
            panel::open();
        }
        pump();
    }
    pointer::restore();
}

#[cfg(test)]
mod tests {
    use super::*;
    use cat::Mood;
    use std::time::Duration;

    #[test]
    fn memory_is_checked_soon_and_then_rarely() {
        let checks: Vec<u32> = std::iter::successors(Some(FIRST_GUARD_MS), |ms| Some(next_guard(*ms))).take(20).collect();
        assert!(checks[0] <= 100 && checks[..6].iter().sum::<u32>() >= 3_000, "{checks:?}");
        assert!(checks.is_sorted() && checks[19] == GUARD_MS, "{checks:?}");
    }

    #[test]
    fn computers_without_a_battery_are_never_low() {
        let read = |line, flag, percent| {
            battery(&SYSTEM_POWER_STATUS {
                ACLineStatus: line,
                BatteryFlag: flag,
                BatteryLifePercent: percent,
                ..Default::default()
            })
        };
        assert_eq!(read(0, 2, 20), (true, false));
        assert_eq!(read(1, 8, 20), (true, true));
        assert_eq!(read(0, 0, 21), (false, false));
        for (flag, percent) in [(128, 10), (255, 10), (0, 255)] {
            assert_eq!(read(0, flag, percent), (false, false), "{flag} {percent}");
        }
        assert_eq!(read(255, 2, 10), (false, true), "colokannya tidak diketahui");
    }

    const HOUR: u32 = 3_600_000;

    #[test]
    fn time_away_survives_the_wrapping_clock() {
        assert_eq!(away(5_000, 0, 5_000), 0.0);
        assert_eq!(away(5_000, 0, 305_000), 300.0);
        assert_eq!(away(u32::MAX - 99_999, u32::MAX - 200_000, 200_000), 300.0);
        // Windows kadang memberi waktu yang sedikit lebih awal dari input sebelumnya.
        assert_eq!(away(5_000, 0, 4_984), 0.0);
        assert_eq!(away(0, 0, 30 * 24 * HOUR), 30.0 * 86_400.0);
    }

    #[test]
    fn time_away_only_counts_while_the_cat_is_shown() {
        // Main game sejam pakai gamepad, lalu mouse digerakkan 5 detik setelah kucingnya tampil lagi.
        assert_eq!(away(5_000, HOUR, HOUR + 5_000), 5.0);
        assert_eq!(away(5_000, HOUR, HOUR + 300_000), 300.0);
        assert_eq!(away(5_000, HOUR, 5_000), 0.0, "belum ada input baru");
        assert_eq!(away(5_000, HOUR, HOUR - 10), 0.0, "input persis sebelum tampil");
        // Sudah tampil terus selama 30 hari.
        assert_eq!(away(30 * 24 * HOUR, 0, 30 * 24 * HOUR + 300_000), 300.0);
    }

    #[test]
    fn moving_without_a_new_picture_only_moves_the_window() {
        let mut app = app(1, -3000, 500);
        let (left, top, width, height) = area(&app);
        assert_eq!((width, height), (160, 160));
        app.cat.x += 40.0;
        app.draw();
        assert_eq!(area(&app), (left + 40, top, width, height));
        close(app);
    }

    /// App dengan kucing berdiri di (x, y) piksel layar dan pointer di kanannya. Jendelanya tidak pernah ditampilkan.
    fn app(size: usize, x: i32, y: i32) -> App {
        let mut app = App::new(create_window().unwrap()).unwrap();
        app.size = size;
        app.cat = Cat::new(x as f32 / app.scale(), y as f32 / app.scale(), 1);
        app.target = (x + 60, y);
        app.draw();
        app
    }

    fn close(app: App) {
        // SAFETY: jendelanya dibuat di thread ini.
        unsafe { DestroyWindow(app.window) };
    }

    /// Kiri, atas, lebar, dan tinggi jendela kucing.
    fn area(app: &App) -> (i32, i32, i32, i32) {
        let mut area = Default::default();
        // SAFETY: `area` hidup selama panggilan.
        unsafe { GetWindowRect(app.window, &mut area) };
        (area.left, area.top, area.right - area.left, area.bottom - area.top)
    }

    /// Kanvasnya berisi gambar yang seharusnya tampil, seukuran jendelanya.
    fn is_painted(app: &App) -> bool {
        let mut expected = vec![0; app.side * app.side];
        sprites::paint(app.shown.unwrap().2, &app.palette, app.side, &mut expected);
        // SAFETY: bitmapnya masih terpilih di `canvas`.
        area(app).2 == app.side as i32 && unsafe { &*app.pixels } == expected
    }

    /// Jalankan jam kucingnya sampai baru mulai nempel. Hasilnya input yang membiarkannya.
    fn come_close(app: &mut App) -> Input {
        let still = Input { x: app.cat.x + 60.0, y: app.cat.y, closeups: true, ..Input::default() };
        for i in 0..100_000 {
            // Diklik tiap 30 detik supaya duduk dan diundi lagi.
            app.cat.update(&Input { left: i % 300 == 0, ..still }, 0.1);
            if app.cat.mood == Mood::Close {
                return still;
            }
        }
        panic!("tidak pernah nempel");
    }

    #[test]
    fn a_closeup_slides_into_the_screen_without_a_jump() {
        const SIDE: i32 = 360;
        for (left, top) in [(0, 0), (-1920, -200)] {
            let (right, bottom) = (left + 1920, top + 1080);
            let screen = RECT { left, top, right, bottom };
            let (x, y) = (right - SIDE, bottom - SIDE);
            for (corner, inside) in [
                ((left - 170, top - 185), (left, top)),
                ((x + 171, top + 300), (x, top + 300)),
                ((left + 700, y + 1), (left + 700, y)),
                ((left + 700, top + 300), (left + 700, top + 300)),
            ] {
                // Kucing Besar mulai dari langkah 2.
                for first in [0, 2] {
                    let spots: Vec<_> = (0..54).map(|step| place(corner, SIDE, screen, step, first)).collect();
                    assert!(spots[..=first].iter().all(|spot| *spot == corner), "awalnya: {spots:?}");
                    assert!(spots[9..=49].iter().all(|spot| *spot == inside), "tengahnya: {spots:?}");
                    assert_eq!(spots[53], corner);
                    // Satu piksel untuk pembulatan.
                    let most = |from: i32, to: i32| (from - to).abs() / 4 + 1;
                    for (a, b) in spots.iter().zip(&spots[1..]) {
                        assert!((a.0 - b.0).abs() <= most(corner.0, inside.0), "{spots:?}");
                        assert!((a.1 - b.1).abs() <= most(corner.1, inside.1), "{spots:?}");
                    }
                }
            }
        }
        // Layar yang lebih kecil dari jendelanya.
        assert_eq!(place((50, 50), SIDE, RECT { left: 0, top: 0, right: 300, bottom: 200 }, 20, 0), (0, 0));
    }

    #[test]
    fn the_window_grows_for_a_closeup_and_shrinks_back() {
        // Pojok kanan bawah layar utama, jadi jendelanya harus digeser.
        let screen = screen_at(0, 0);
        let body = (screen.right - 20, screen.bottom - 20);
        for (size, side, first, last) in [(0, 270, 0, 53), (1, 360, 0, 53), (2, 360, 2, 51)] {
            let mut app = app(size, body.0, body.1);
            let normal = area(&app);
            assert_eq!(app.side, sprites::SIDES[size]);
            assert!(is_painted(&app));
            let still = come_close(&mut app);
            app.guard_ms = GUARD_MS;
            for step in 0..54 {
                app.draw();
                assert_eq!(app.side, side, "langkah {step}");
                assert_eq!(app.shown.unwrap().2.index, poses::CLOSE + step.clamp(first, last));
                assert!(is_painted(&app), "langkah {step}");
                let (left, top, ..) = area(&app);
                let side = side as i32;
                if step <= first {
                    let (x, y) = (left + side * 180 / 360, top + side * 195 / 360);
                    assert!((x - body.0).abs() <= 1 && (y - body.1).abs() <= 1, "badannya pindah ke {x}, {y}");
                }
                if (9..=49).contains(&step) {
                    assert!(left + side <= screen.right && top + side <= screen.bottom, "langkah {step}");
                }
                assert_eq!(app.guard_ms, if step == 0 { FIRST_GUARD_MS } else { GUARD_MS });
                app.guard_ms = GUARD_MS;
                app.cat.update(&still, 0.1);
            }
            app.draw();
            assert_eq!(area(&app), normal);
            assert!(is_painted(&app));
            assert_eq!((app.side, app.guard_ms), (sprites::SIDES[size], FIRST_GUARD_MS));
            close(app);
        }
    }

    #[test]
    fn a_big_cat_never_gets_smaller_than_usual_and_still_slides_home() {
        let screen = screen_at(0, 0);
        let body = (screen.right - 20, screen.bottom - 20);
        let mut app = app(2, body.0, body.1);
        let still = come_close(&mut app);
        let side = sprites::BIG as i32;
        // Pojok jendela kalau tidak digeser, dan geseran penuhnya.
        let home = (body.0 - 180, body.1 - 195);
        let full = (home.0 + side - screen.right, home.1 + side - screen.bottom);
        let mut before = (0, 0);
        for step in 0..54 {
            app.draw();
            let picture = app.shown.unwrap().2.index - poses::CLOSE;
            assert!(![0, 1, 52, 53].contains(&picture), "langkah {step} menampilkan gambar {picture}");
            assert_eq!(picture, step.clamp(2, 51));
            let (left, top, width, height) = area(&app);
            assert_eq!((width, height), (side, side), "langkah {step}");
            assert!(is_painted(&app), "langkah {step}");
            let shift = (home.0 - left, home.1 - top);
            match step {
                0..=2 | 53 => assert_eq!(shift, (0, 0), "langkah {step}"),
                9..=49 => assert_eq!(shift, full, "langkah {step}"),
                _ => {}
            }
            // Satu piksel untuk pembulatan.
            assert!((shift.0 - before.0).abs() <= full.0 / 4 + 1, "langkah {step}: {before:?} ke {shift:?}");
            assert!((shift.1 - before.1).abs() <= full.1 / 4 + 1, "langkah {step}: {before:?} ke {shift:?}");
            before = shift;
            app.cat.update(&still, 0.1);
        }
        app.draw();
        assert_eq!(app.side, sprites::SIDES[2]);
        close(app);
    }

    #[test]
    fn changing_the_size_during_a_closeup_keeps_the_window_right() {
        let _alone = settings::tests::alone();
        for (from, to) in [(0, 2), (1, 0), (2, 1)] {
            let mut app = app(from, 600, 500);
            come_close(&mut app);
            app.draw();
            app.set_size(to);
            assert_eq!((app.side, settings::size(), app.cat.mood), (sprites::SIDES[to], to, Mood::Stand));
            assert!(is_painted(&app));
            // Jaraknya ke pointer tetap, dan nempelnya tetap paling sering 10 menit sekali.
            let still = Input { x: 660.0 / app.scale(), y: 500.0 / app.scale(), closeups: true, ..Input::default() };
            let gap = (still.x - app.cat.x, still.y - app.cat.y);
            let old = 60.0 * sprites::SIZE as f32 / sprites::SIDES[from] as f32;
            assert!((gap.0 - old).abs() < 0.01 && gap.1.abs() < 0.01, "{gap:?}");
            for i in 0..5_900 {
                app.cat.update(&Input { left: i % 300 == 0, ..still }, 0.1);
                assert_ne!(app.cat.mood, Mood::Close);
            }
            close(app);
        }
    }

    #[test]
    fn without_a_new_canvas_the_old_picture_stays_until_it_works() {
        let mut app = app(1, 600, 500);
        let still = come_close(&mut app);
        // Bitmapnya tidak bisa dipasang di HDC yang tidak ada.
        let fails = |app: &mut App| {
            let state = |app: &App| (app.shown, app.side, app.pixels, area(app));
            let (before, canvas) = (state(app), std::mem::replace(&mut app.canvas, 1 as HDC));
            app.draw();
            app.canvas = canvas;
            assert!(state(app) == before);
            assert!(is_painted(app));
        };
        fails(&mut app);
        app.draw();
        assert_eq!(app.side, sprites::BIG);
        assert!(is_painted(&app));
        app.cat.update(&Input { left: true, ..still }, 0.1);
        fails(&mut app);
        app.draw();
        assert_eq!(app.side, sprites::SIZE);
        assert!(is_painted(&app));
        close(app);
    }

    #[test]
    fn a_hidden_cat_is_small_again_before_it_comes_back() {
        let mut app = app(1, 600, 500);
        let normal = area(&app);
        come_close(&mut app);
        app.draw();
        assert_eq!(app.side, sprites::BIG);
        app.toggle_pause();
        assert_eq!((app.hidden, app.side, app.cat.mood), (true, sprites::SIZE, Mood::Stand));
        assert_eq!(area(&app), normal);
        assert!(is_painted(&app));
        close(app);
    }

    #[test]
    fn the_switch_is_remembered_and_obeyed_at_the_next_tick() {
        let _alone = settings::tests::alone();
        APP.set(Some(app(1, 600, 500)));
        for on in [false, true] {
            choose(MENU_CLOSE);
            assert_eq!((settings::closeups(), choices().closeups), (on, on));
            with_app(|app| {
                come_close(app);
                assert_eq!(app.input((660, 500)).closeups, on);
                app.tick(Some((660, 500)));
                // User yang sedang memakai komputernya juga mengakhirinya, jadi yang menyala tidak dicek di sini.
                assert!(on || app.cat.mood != Mood::Close);
            });
        }
        close(APP.take().unwrap());
    }

    #[test]
    fn the_battery_and_the_charger_are_not_mixed_up() {
        let mut app = app(1, 600, 500);
        for power in [(true, false), (false, true)] {
            app.power = power;
            let input = app.input((660, 500));
            assert_eq!((input.low, input.plugged), power);
        }
        close(app);
    }

    /// Tick berikutnya datang dalam 50 ms. Diulang, supaya PC yang sibuk tidak membuat timer lambat terlihat cepat.
    fn ticks_fast(app: &App) -> bool {
        let rang = || {
            let (mut message, mut rang) = (MSG::default(), false);
            // SAFETY: `message` hidup selama panggilan, dan jendelanya milik thread ini.
            while unsafe { PeekMessageW(&mut message, app.window, WM_TIMER, WM_TIMER, PM_REMOVE) } != 0 {
                rang |= message.wParam == TICK;
            }
            rang
        };
        (0..5).all(|_| {
            rang();
            std::thread::sleep(Duration::from_millis(50));
            rang()
        })
    }

    #[test]
    fn without_a_pointer_the_cat_rests_on_the_slow_timer() {
        let mut app = app(1, 600, 500);
        come_close(&mut app);
        app.draw();
        app.start_ticking();
        assert!(app.side == sprites::BIG && ticks_fast(&app));
        app.last_input = 7;
        app.tick(None);
        assert_eq!((app.side, app.cat.mood, app.last_input), (sprites::SIZE, Mood::Stand, 7));
        assert!(!ticks_fast(&app));
        app.tick(Some((1_600, 500)));
        assert!(ticks_fast(&app), "pointernya kembali dan sudah jauh");
        close(app);
    }

    /// Kirim pesan ke jendela kucing di `APP`, seperti Windows.
    fn send(message: u32, wparam: usize) {
        let mut window = null_mut();
        with_app(|app| window = app.window);
        // SAFETY: jendelanya milik thread ini, dan App tidak sedang dipinjam.
        unsafe { SendMessageW(window, message, wparam, 0) };
    }

    #[test]
    fn time_away_counts_from_the_last_input_before_the_lock() {
        APP.set(Some(app(1, 600, 500)));
        // Input terakhir yang dibaca kucing sudah sejam lalu, dan tick terakhirnya `ticked` detik lalu.
        let idle = |ticked| {
            with_app(|app| {
                app.last_input = last_input().wrapping_sub(HOUR);
                app.shown_from = app.last_input;
                app.last = Instant::now() - Duration::from_secs(ticked);
            });
        };
        let away = || {
            let mut away = 0.0;
            with_app(|app| away = app.input((660, 500)).away);
            away
        };
        let (lock, unlock) = (WTS_SESSION_LOCK as usize, WTS_SESSION_UNLOCK as usize);

        send(WM_WTSSESSION_CHANGE, lock);
        idle(0);
        // Layar kunci bergambar tampil di desktop biasa, jadi pointer dan input barunya terbaca.
        for _ in 0..3 {
            send(WM_TIMER, TICK);
        }
        send(WM_WTSSESSION_CHANGE, lock);
        send(WM_TIMER, TICK);
        send(WM_WTSSESSION_CHANGE, unlock);
        assert!(away() >= 3_599.0, "dikunci sejam");

        idle(0);
        send(WM_WTSSESSION_CHANGE, lock);
        send(WM_WTSSESSION_CHANGE, unlock);
        assert!(away() < 300.0, "input yang mengunci belum sempat dibaca");

        idle(10);
        send(WM_WTSSESSION_CHANGE, lock);
        send(WM_WTSSESSION_CHANGE, unlock);
        assert!(away() >= 3_599.0, "baru dikunci waktu bangun dari tidur, setelah input yang membangunkan");
        close(APP.take().unwrap());
    }

    #[test]
    fn the_lock_screen_is_not_a_fullscreen_app() {
        APP.set(Some(app(1, -30_000, 500)));
        send(WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK as usize);
        with_app(|app| {
            for hidden in [false, true] {
                app.hidden = hidden;
                app.show_or_hide();
                assert_eq!(app.hidden, hidden);
            }
        });
        send(WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK as usize);
        close(APP.take().unwrap());
    }

    #[test]
    fn time_away_starts_over_when_the_cat_comes_back() {
        let mut app = app(1, -30_000, 500);
        app.last_input = last_input().wrapping_sub(HOUR);
        app.shown_from = app.last_input;
        app.set_hidden(false);
        let fresh = |at: u32, now: u32| at.wrapping_sub(now).min(now.wrapping_sub(at)) < 60_000;
        assert!(fresh(app.last_input, last_input()));
        // SAFETY: tanpa pointer.
        assert!(fresh(app.shown_from, unsafe { GetTickCount() }));
        app.set_hidden(true);
        close(app);
    }
}
