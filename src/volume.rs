//! Tahu kapan volume suara berubah, dari tombol, slider, atau headset, dan seberapa keras suaranya sekarang.
//!
//! Tombol volumenya sendiri tidak dicek: di sebagian laptop (misalnya Lenovo) program bawaan
//! menelannya sebelum sampai ke aplikasi lain.

use std::{
    ffi::c_void,
    mem::transmute_copy,
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::{
    Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx},
    core::{GUID, HRESULT},
};

const DEVICE_ENUMERATOR: GUID = GUID::from_u128(0xBCDE0395_E52F_467C_8E3D_C4579291692E);
const I_DEVICE_ENUMERATOR: GUID = GUID::from_u128(0xA95664D2_9614_4F35_A746_DE8DB63617E6);
const I_ENDPOINT_VOLUME: GUID = GUID::from_u128(0x5CDF2C82_841E_4546_9722_0CF74078229A);

const I_METER: GUID = GUID::from_u128(0xC02216F6_8C67_4B5B_9D00_D008E73E0064);

const CHECK_EVERY: Duration = Duration::from_millis(200);
/// Sedikit di bawah putaran diam (100 ms), supaya tidak ada putaran yang terlewat dan ketukan lagu tetap terdengar.
const HEAR_EVERY: Duration = Duration::from_millis(90);

/// Objek COM. Nol berarti tidak ada.
struct Com(*mut c_void);

impl Com {
    /// SAFETY: objeknya tidak nol, dan `F` harus cocok dengan fungsi ke-`slot` di tabelnya.
    unsafe fn method<F>(&self, slot: usize) -> F {
        unsafe { transmute_copy(&*(*self.0.cast::<*const *const c_void>()).add(slot)) }
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: slot 2 di semua objek COM adalah Release.
            unsafe { self.method::<unsafe extern "system" fn(*mut c_void) -> u32>(2)(self.0) };
        }
    }
}

type Get<T> = unsafe extern "system" fn(*mut c_void, *mut T) -> HRESULT;

pub struct Volume {
    devices: Com,
    speaker: Com,
    meter: Com,
    last: Option<(f32, i32)>,
    peak: f32,
    checked: Instant,
    heard: Instant,
}

impl Volume {
    pub fn new() -> Self {
        let mut devices = Com(null_mut());
        // SAFETY: `devices` hidup selama panggilan, dan tetap nol kalau gagal.
        unsafe {
            CoInitializeEx(null(), COINIT_MULTITHREADED as u32);
            CoCreateInstance(
                &DEVICE_ENUMERATOR,
                null_mut(),
                CLSCTX_INPROC_SERVER,
                &I_DEVICE_ENUMERATOR,
                &mut devices.0,
            );
        }
        let now = Instant::now();
        let (speaker, meter) = (Com(null_mut()), Com(null_mut()));
        let mut volume = Self { devices, speaker, meter, last: None, peak: 0.0, checked: now, heard: now };
        volume.open();
        volume
    }

    /// Volume atau mute berubah sejak dicek terakhir.
    pub fn changed(&mut self) -> bool {
        if self.checked.elapsed() < CHECK_EVERY {
            return false;
        }
        self.checked = Instant::now();
        let now = self.read();
        let changed = now.is_some() && self.last.is_some() && now != self.last;
        self.last = now;
        changed
    }

    /// Suara terkeras yang baru saja keluar dari speaker, 0 sampai 1. Isinya tidak dibaca atau direkam.
    pub fn loudness(&mut self) -> f32 {
        if self.heard.elapsed() < HEAR_EVERY {
            return self.peak;
        }
        self.heard = Instant::now();
        self.peak = 0.0;
        let audible = self.last.is_some_and(|(level, mute)| level > 0.0 && mute == 0);
        if audible && !self.meter.0.is_null() {
            // SAFETY: IAudioMeterInformation::GetPeakValue. Kalau gagal, `peak` tetap nol.
            unsafe { self.meter.method::<Get<f32>>(3)(self.meter.0, &mut self.peak) };
        }
        self.peak
    }

    /// Sambung ke speaker utama. Diulang sesekali karena bisa berganti, misalnya saat headset dicolok.
    pub fn open(&mut self) {
        let device = self.default_device();
        (self.speaker, self.meter) = (activate(&device, &I_ENDPOINT_VOLUME), activate(&device, &I_METER));
        self.last = self.read();
    }

    fn default_device(&self) -> Com {
        type GetDefault = unsafe extern "system" fn(*mut c_void, i32, i32, *mut *mut c_void) -> HRESULT;
        let mut device = Com(null_mut());
        if !self.devices.0.is_null() {
            // SAFETY: IMMDeviceEnumerator::GetDefaultAudioEndpoint(eRender, eMultimedia). Tetap nol kalau gagal.
            unsafe { self.devices.method::<GetDefault>(4)(self.devices.0, 0, 1, &mut device.0) };
        }
        device
    }

    fn read(&self) -> Option<(f32, i32)> {
        if self.speaker.0.is_null() {
            return None;
        }
        let (mut level, mut mute) = (0.0, 0);
        // SAFETY: IAudioEndpointVolume::GetMasterVolumeLevelScalar dan GetMute.
        let ok = unsafe {
            self.speaker.method::<Get<f32>>(9)(self.speaker.0, &mut level) >= 0
                && self.speaker.method::<Get<i32>>(15)(self.speaker.0, &mut mute) >= 0
        };
        ok.then_some((level, mute))
    }
}

fn activate(device: &Com, interface: &GUID) -> Com {
    type Activate =
        unsafe extern "system" fn(*mut c_void, *const GUID, u32, *const c_void, *mut *mut c_void) -> HRESULT;
    let mut found = Com(null_mut());
    if !device.0.is_null() {
        // SAFETY: IMMDevice::Activate. Tetap nol kalau gagal.
        unsafe { device.method::<Activate>(3)(device.0, interface, CLSCTX_INPROC_SERVER, null(), &mut found.0) };
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loudness_is_read_at_most_ten_times_a_second() {
        let none = || Com(null_mut());
        let now = Instant::now();
        let mut volume = Volume {
            devices: none(),
            speaker: none(),
            meter: none(),
            last: None,
            peak: 0.3,
            checked: now,
            heard: now,
        };
        assert_eq!(volume.loudness(), 0.3);
        std::thread::sleep(HEAR_EVERY);
        assert_eq!(volume.loudness(), 0.0);
    }
}
