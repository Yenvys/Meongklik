//! Setting milik user di registry: warna bulu, ukuran, joget, nempel ke layar, dan jalan otomatis.

use crate::sprites::{FURS, SIDES};
use std::ptr::null_mut;
use windows_sys::{
    Win32::System::Registry::{
        HKEY_CURRENT_USER, REG_DWORD, REG_SZ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW,
        RegSetKeyValueW,
    },
    core::{PCWSTR, w},
};

#[cfg(not(test))]
const APP: PCWSTR = w!("Software\\Meongklik");
#[cfg(not(test))]
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
#[cfg(test)]
const APP: PCWSTR = w!("Software\\MeongklikTes1");
#[cfg(test)]
const RUN: PCWSTR = w!("Software\\MeongklikTes2");

const FUR: PCWSTR = w!("Warna");
const SIZE: PCWSTR = w!("Ukuran");
const DANCE: PCWSTR = w!("Joget");
const CLOSE: PCWSTR = w!("Nempel");
const NAME: PCWSTR = w!("Meongklik");

/// Kosong kalau belum pernah disimpan atau jenis nilainya salah.
fn number(key: PCWSTR, name: PCWSTR) -> Option<u32> {
    let (mut value, mut size) = (0u32, 4);
    // SAFETY: Windows menulis paling banyak `size` byte ke `value`.
    let error = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, key, name, RRF_RT_REG_DWORD, null_mut(), (&raw mut value).cast(), &mut size)
    };
    (error == 0).then_some(value)
}

fn save_number(name: PCWSTR, value: u32) {
    // SAFETY: `value` hidup selama panggilan. Kalau gagal, pilihannya cuma tidak diingat.
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, APP, name, REG_DWORD, (&raw const value).cast(), 4) };
}

/// Nomor warna yang terakhir dipilih. Hitam kalau belum ada atau nilainya rusak.
pub fn fur() -> usize {
    number(APP, FUR).map(|fur| fur as usize).filter(|fur| *fur < FURS.len()).unwrap_or(0)
}

pub fn save_fur(fur: usize) {
    save_number(FUR, fur as u32);
}

/// Nomor ukuran yang terakhir dipilih. Sedang kalau belum ada atau nilainya rusak.
pub fn size() -> usize {
    number(APP, SIZE).map(|size| size as usize).filter(|size| *size < SIDES.len()).unwrap_or(1)
}

pub fn save_size(size: usize) {
    save_number(SIZE, size as u32);
}

/// Aplikasi di Windows ini diatur ke mode gelap.
pub fn dark_windows() -> bool {
    let key = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    number(key, w!("AppsUseLightTheme")) == Some(0)
}

/// Joget pas ada musik. Menyala sampai user mematikannya.
pub fn dances() -> bool {
    number(APP, DANCE) != Some(0)
}

pub fn save_dances(on: bool) {
    save_number(DANCE, on.into());
}

/// Boleh nempel ke layar. Menyala sampai user mematikannya.
pub fn closeups() -> bool {
    number(APP, CLOSE) != Some(0)
}

pub fn save_closeups(on: bool) {
    save_number(CLOSE, on.into());
}

/// Buka kucingnya saja, tanpa jendela setting.
pub const SILENT: &str = "--diam";

/// Perintah yang dijalankan Windows saat user masuk.
fn command() -> Option<String> {
    Some(format!("\"{}\" {SILENT}", std::env::current_exe().ok()?.to_str()?))
}

/// Entri untuk exe di tempat lain dianggap mati, karena tidak akan membuka aplikasi ini.
pub fn runs_at_startup() -> bool {
    let mut text = [0u16; 512];
    let mut size = size_of_val(&text) as u32;
    // SAFETY: Windows menulis paling banyak `size` byte ke `text`, selalu diakhiri nol.
    let error = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, RUN, NAME, RRF_RT_REG_SZ, null_mut(), text.as_mut_ptr().cast(), &mut size)
    };
    let text = String::from_utf16_lossy(text.split(|unit| *unit == 0).next().unwrap_or_default());
    error == 0 && command().is_some_and(|command| command.eq_ignore_ascii_case(&text))
}

pub fn set_runs_at_startup(on: bool) {
    let Some(command) = command() else { return };
    let command: Vec<u16> = command.encode_utf16().chain([0]).collect();
    // SAFETY: `command` hidup selama panggilan. Kalau gagal, centang di menu tetap mengikuti keadaan sebenarnya.
    unsafe {
        if on {
            RegSetKeyValueW(HKEY_CURRENT_USER, RUN, NAME, REG_SZ, command.as_ptr().cast(), size_of_val(&command[..]) as u32);
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME);
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::sync::{LockResult, Mutex, MutexGuard};
    use windows_sys::Win32::System::Registry::RegDeleteTreeW;

    static BUSY: Mutex<()> = Mutex::new(());

    /// Dipegang tes yang menyimpan pilihan, supaya tidak saling menimpa. Pilihannya kosong di awal dan di akhir.
    pub struct Alone {
        _lock: LockResult<MutexGuard<'static, ()>>,
    }

    pub fn alone() -> Alone {
        let alone = Alone { _lock: BUSY.lock() };
        forget(APP);
        alone
    }

    impl Drop for Alone {
        fn drop(&mut self) {
            forget(APP);
        }
    }

    fn write(key: PCWSTR, name: PCWSTR, kind: u32, bytes: &[u8]) {
        // SAFETY: `bytes` hidup selama panggilan.
        let error = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, key, name, kind, bytes.as_ptr().cast(), bytes.len() as u32) };
        assert_eq!(error, 0);
    }

    fn forget(key: PCWSTR) {
        // SAFETY: cuma menghapus kunci khusus tes.
        unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, key) };
    }

    #[test]
    fn choices_are_remembered_and_broken_values_mean_the_default() {
        let _alone = alone();
        assert_eq!((fur(), size(), dances()), (0, 1, true), "belum pernah disimpan");
        for i in 0..SIDES.len() {
            save_size(i);
            assert_eq!(size(), i);
        }
        write(APP, SIZE, REG_DWORD, &(SIDES.len() as u32).to_le_bytes());
        assert_eq!(size(), 1, "ukuran yang tidak ada");
        for on in [false, true] {
            save_dances(on);
            assert_eq!(dances(), on);
        }
        for i in 0..FURS.len() {
            save_fur(i);
            assert_eq!(fur(), i);
        }
        write(APP, FUR, REG_DWORD, &(FURS.len() as u32).to_le_bytes());
        assert_eq!(fur(), 0, "nomor warna yang tidak ada");
        write(APP, FUR, REG_SZ, b"3\0\0\0");
        assert_eq!(fur(), 0, "jenis nilainya salah");
    }

    #[test]
    fn closeups_are_on_until_turned_off() {
        let _alone = alone();
        assert!(closeups(), "belum pernah disimpan");
        for on in [false, true] {
            save_closeups(on);
            assert_eq!((closeups(), dances()), (on, true));
        }
    }

    #[test]
    fn startup_can_be_turned_on_and_off() {
        forget(RUN);
        assert!(!runs_at_startup());
        set_runs_at_startup(true);
        assert!(runs_at_startup());
        assert!(command().unwrap().ends_with(".exe\" --diam"), "jendela setting tidak ikut terbuka");
        set_runs_at_startup(false);
        assert!(!runs_at_startup());
        // Entri dari tempat lama tidak akan membuka aplikasi ini, jadi dianggap mati dan bisa dinyalakan ulang.
        let old: Vec<u8> = "\"C:\\lama\\meongklik.exe\"\0".encode_utf16().flat_map(u16::to_le_bytes).collect();
        write(RUN, NAME, REG_SZ, &old);
        assert!(!runs_at_startup());
        set_runs_at_startup(true);
        assert!(runs_at_startup());
        forget(RUN);
    }
}
