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

use cat::{ANCHOR, Cat, Input, View};
use std::{
    cell::RefCell,
    mem::zeroed,
    ptr::{null, null_mut},
    sync::atomic::{AtomicU32, Ordering},
    time::Instant,
};
use windows_sys::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, FILETIME, GetLastError, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM},
        Graphics::Gdi::{
            AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateCompatibleDC,
            CreateDIBSection, DIB_RGB_COLORS, DeleteObject, HDC, SelectObject,
        },
        System::{
            Diagnostics::Debug::{EXCEPTION_POINTERS, SetUnhandledExceptionFilter},
            LibraryLoader::GetModuleHandleW,
            ProcessStatus::K32EmptyWorkingSet,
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
const WM_TRAY: u32 = WM_APP + 1;
/// Aplikasi dibuka lagi padahal sudah jalan.
const WM_OPENED_AGAIN: u32 = WM_APP + 2;
// Nomor pilihan di menu dan jendela setting. 1 dan 2 dipakai Windows untuk Enter dan Esc.
const MENU_PAUSE: usize = 3;
const MENU_QUIT: usize = 4;
const MENU_STARTUP: usize = 5;
const MENU_DANCE: usize = 6;
const MENU_SETTINGS: usize = 7;
/// Warna pertama, sisanya berurutan.
const MENU_FUR: usize = 10;
/// Ukuran pertama, sisanya berurutan.
const MENU_SIZE: usize = 20;

static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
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
    startup: bool,
}

struct App {
    window: HWND,
    canvas: HDC,
    pixels: *mut u32,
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
    load: Load,
    volume: Volume,
    /// Joget pas ada musik.
    dances: bool,
    /// Jarak ke perawatan berikutnya.
    guard_ms: u32,
}

impl App {
    fn new(window: HWND) -> Option<Self> {
        // SAFETY: tanpa pointer.
        unsafe {
            let canvas = CreateCompatibleDC(null_mut());
            let size = settings::size();
            let pixels = new_bitmap(canvas, sprites::SIDES[size])?;
            let (x, y) = pointer_position().unwrap_or_default();
            let fur = settings::fur();
            let palette = sprites::palette(&sprites::FURS[fur]);
            let scale = sprites::SIDES[size] as f32 / sprites::SIZE as f32;
            Some(Self {
                window,
                canvas,
                pixels,
                size,
                fur,
                icon: tray_icon(&palette),
                palette,
                cat: Cat::new(x as f32 / scale - 70.0, y as f32 / scale, std::process::id()),
                shown: None,
                target: (x, y),
                moving: true,
                paused: false,
                hidden: false,
                busy_pointers: [IDC_WAIT, IDC_APPSTARTING].map(|id| LoadCursorW(null_mut(), id)),
                last: Instant::now(),
                last_input: last_input(),
                load: Load::new(),
                volume: Volume::new(),
                dances: settings::dances(),
                guard_ms: FIRST_GUARD_MS,
            })
        }
    }

    fn tick(&mut self) {
        let dt = self.last.elapsed().as_secs_f32().min(1.0);
        self.last = Instant::now();
        // Kosong saat layar terkunci atau dialog UAC.
        let Some(target) = pointer_position() else { return };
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
        };
        self.last_input = last_input;
        self.cat.update(&input, dt);
        self.draw();
        let moving = self.cat.busy() || target != self.target;
        self.target = target;
        if moving != self.moving {
            self.moving = moving;
            self.start_ticking();
        }
    }

    fn start_ticking(&self) {
        // SAFETY: `window` hidup selama App ada.
        unsafe { SetTimer(self.window, TICK, if self.moving { MOVING_MS } else { IDLE_MS }, None) };
    }

    fn draw(&mut self) {
        let side = sprites::SIDES[self.size] as i32;
        let corner = |cat: f32, anchor: f32| ((cat - anchor) * self.scale()).round() as i32;
        let (x, y) = (corner(self.cat.x, ANCHOR.0), corner(self.cat.y, ANCHOR.1));
        let view = self.cat.view();
        if self.shown == Some((x, y, view)) {
            return;
        }
        let same_picture = self.shown.is_some_and(|(_, _, old)| old == view);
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

    fn paint(&mut self, view: View) {
        let side = sprites::SIDES[self.size];
        // SAFETY: `new_bitmap` membuat bitmap `side` x `side` piksel 32 bit untuk ukuran ini.
        let canvas = unsafe { std::slice::from_raw_parts_mut(self.pixels, side * side) };
        sprites::paint(view, &self.palette, side, canvas);
    }

    /// Piksel layar per piksel gambar. Aturan kucing memakai piksel gambar, jadi jarak dan larinya ikut membesar.
    fn scale(&self) -> f32 {
        sprites::SIDES[self.size] as f32 / sprites::SIZE as f32
    }

    fn set_size(&mut self, size: usize) {
        let Some(pixels) = new_bitmap(self.canvas, sprites::SIDES[size]) else { return };
        let old = self.scale();
        (self.pixels, self.size) = (pixels, size);
        settings::save_size(size);
        // Jaraknya ke pointer tetap sama menurut kucing, supaya tidak tiba-tiba menimpa pointer.
        let moved = |cat: f32, pointer: i32| cat + pointer as f32 / self.scale() - pointer as f32 / old;
        let (x, y) = (moved(self.cat.x, self.target.0), moved(self.cat.y, self.target.1));
        self.cat = Cat::new(x, y, std::process::id());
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
    }

    fn toggle_pause(&mut self) {
        self.paused = !self.paused;
        self.show_or_hide();
    }

    fn show_or_hide(&mut self) {
        let hide = self.paused || pointer_position().map_or(self.hidden, fullscreen::active);
        if hide == self.hidden {
            return;
        }
        self.hidden = hide;
        // SAFETY: `window` hidup selama App ada.
        unsafe {
            if hide {
                KillTimer(self.window, TICK);
                ShowWindow(self.window, SW_HIDE);
                listen_to_mouse(self.window, false);
                read_mouse(); // Buang sisa antrean supaya tidak terbaca saat lanjut.
                pointer::restore();
            } else {
                ShowWindow(self.window, SW_SHOWNOACTIVATE);
                self.last = Instant::now();
                listen_to_mouse(self.window, true);
                self.start_ticking();
                pointer::apply();
            }
        }
    }
}

/// Ganti bitmap di `canvas` dengan yang kosong berukuran `side` x `side`, dan hapus yang lama.
fn new_bitmap(canvas: HDC, side: usize) -> Option<*mut u32> {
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
        if bitmap.is_null() {
            return None;
        }
        DeleteObject(SelectObject(canvas, bitmap));
        Some(pixels.cast())
    }
}

fn pointer_position() -> Option<(i32, i32)> {
    let mut point = POINT { x: 0, y: 0 };
    // SAFETY: `point` hidup selama panggilan.
    (unsafe { GetCursorPos(&mut point) } != 0).then_some((point.x, point.y))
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
    with_app(|app| {
        app.guard_ms = FIRST_GUARD_MS;
        // SAFETY: timer milik jendela di thread ini.
        unsafe { SetTimer(app.window, GUARD, app.guard_ms, None) };
    });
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
    let mut choices = Choices { fur: 0, size: 1, paused: false, dances: false, startup: settings::runs_at_startup() };
    with_app(|app| {
        (choices.fur, choices.size, choices.paused, choices.dances) = (app.fur, app.size, app.paused, app.dances);
    });
    choices
}

/// Jalankan satu pilihan dari menu atau jendela setting.
fn choose(choice: usize) {
    match choice {
        MENU_SETTINGS => panel::open(),
        MENU_PAUSE => with_app(App::toggle_pause),
        MENU_DANCE => with_app(App::toggle_dance),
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
        WM_TIMER if wparam == TICK => with_app(App::tick),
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
        WM_TIMER if wparam == WATCH => with_app(App::show_or_hide),
        WM_HOTKEY => choose(MENU_PAUSE),
        // Mungkin headset, jadi speaker utamanya ikut berganti.
        WM_DEVICECHANGE => guard_soon(),
        WM_TRAY if lparam as u32 == WM_RBUTTONUP => show_menu(window),
        WM_TRAY if lparam as u32 == WM_LBUTTONUP => panel::open(),
        WM_OPENED_AGAIN => panel::open(),
        WM_ENDSESSION if wparam != 0 => pointer::restore(),
        WM_DESTROY => {
            tray(window, NIM_DELETE, null_mut());
            unsafe { PostQuitMessage(0) };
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

    #[test]
    fn memory_is_checked_soon_and_then_rarely() {
        let checks: Vec<u32> = std::iter::successors(Some(FIRST_GUARD_MS), |ms| Some(next_guard(*ms))).take(20).collect();
        assert!(checks[0] <= 100 && checks[..6].iter().sum::<u32>() >= 3_000, "{checks:?}");
        assert!(checks.is_sorted() && checks[19] == GUARD_MS, "{checks:?}");
    }

    #[test]
    fn moving_without_a_new_picture_only_moves_the_window() {
        let window = create_window().unwrap();
        let mut app = App::new(window).unwrap();
        (app.cat.x, app.cat.y) = (-3000.0, 500.0);
        app.draw();
        let place = || {
            let mut area = Default::default();
            // SAFETY: `area` hidup selama panggilan.
            unsafe { GetWindowRect(window, &mut area) };
            (area.left, area.top, area.right - area.left, area.bottom - area.top)
        };
        let (left, top, width, height) = place();
        assert_eq!((width, height), (sprites::SIDES[app.size] as i32, sprites::SIDES[app.size] as i32));
        app.cat.x += 40.0 / app.scale();
        app.draw();
        assert_eq!(place(), (left + 40, top, width, height));
        // SAFETY: jendelanya dibuat di thread ini.
        unsafe { DestroyWindow(window) };
    }
}
