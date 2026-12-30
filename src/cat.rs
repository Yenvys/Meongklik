//! Aturan gerak dan tingkah kucing. Tanpa panggilan Windows supaya bisa dites.

use crate::poses;
use std::f32::consts::FRAC_PI_8;

/// Tengah badan kucing di dalam gambar.
pub const ANCHOR: (f32, f32) = (80.0, 95.0);
/// Titik yang sama di gambar nempel.
pub const CLOSE_ANCHOR: (f32, f32) = (180.0, 195.0);

/// Mulai lari kalau titik lebih jauh dari ini (px dari tengah badan).
const START: f32 = 90.0;
/// Berhenti di jarak ini.
const STOP: f32 = 70.0;
/// Makin kecil makin nempel. 0,1 berarti 95% jarak tertutup dalam 0,3 detik.
const FOLLOW: f32 = 0.1;
const MIN_SPEED: f32 = 200.0;
const MAX_SPEED: f32 = 4000.0;
/// Langkah putar per detik, 16 langkah satu putaran.
const TURN_RATE: f32 = 40.0;
/// Di bawah kecepatan ini kucing berjalan, bukan lari.
const WALK_BELOW: f32 = 500.0;
/// Seberapa lama kecepatan tadi masih dianggap, supaya langkahnya tidak gonta-ganti.
const PACE_MEMORY: f32 = 0.5;
/// Gambar lari dan jalan per detik.
const RUN_FPS: f32 = 14.0;
const WALK_FPS: f32 = 10.0;
const RUN_FRAMES: u8 = 6;

/// Pusing: 4 balik arah selebar ini dalam `SHAKE_WINDOW` detik.
const SHAKE_WIDTH: f32 = 100.0;
const SHAKE_WINDOW: f64 = 1.0;
const DIZZY_TIME: f64 = 3.0;
/// Pusing dimulai dengan berputar lalu jatuh, dan ditutup dengan duduk oleng.
const SPIN_TIME: f64 = 0.8;
const SPIN_TURNS: f64 = 2.0;
const FALL_TIME: f64 = 0.25;
const SIT_UP_TIME: f64 = 0.7;
/// Elusan: 3 balik arah yang lebih sempit dari goyangan, dengan pointer di atas badan.
const PET_WINDOW: f64 = 2.0;
const PET_TIME: f64 = 2.0;
/// Lama satu putaran saat dielus, dan lama duduk keenakan sebelum berputar lagi.
const PURR_TIME: f64 = 1.6;
const BODY_RADIUS: f32 = 55.0;
/// Gerakan lebih kecil dari ini dianggap getaran tangan.
const JITTER: f32 = 5.0;

const MEOW_TIME: f64 = 1.2;
const ROLL_TIME: f64 = 0.4;
const SWAT_TIME: f64 = 0.3;
/// Dua klik dalam waktu ini dibalas dua kaki sekaligus.
const DOUBLE_CLICK: f64 = 0.4;
const PAWS_TIME: f64 = 0.45;
const WAKE_TIME: f64 = 0.4;
const STRETCH_TIME: f64 = 1.0;
/// Pointer tunggu yang cuma sekilas tidak dihitung.
const LOAD_AFTER: f64 = 0.3;

const TYPING_START: f64 = 3.0;
const TYPING_GAP: f64 = 2.0;
/// Lagu: suara yang nyambung selama ini. Omongan punya jeda lebih panjang, dan notifikasi lebih pendek.
const MUSIC_AFTER: f64 = 5.0;
const MUSIC_GAP: f64 = 0.5;
/// Setelah joget, jeda di tengah lagu boleh sepanjang ini.
const MUSIC_STOP: f64 = 2.0;
/// Di bawah ini dianggap sunyi, seberapa pun pelannya lagu.
const SILENCE: f32 = 0.0005;
/// Bagian yang jauh lebih pelan dari suara terkeras belakangan ini juga dihitung jeda.
const QUIET_PART: f32 = 0.1;
const LOUD_MEMORY: f32 = 10.0;
const HOT_LOAD: f32 = 0.85;
const HOT_AFTER: f32 = 10.0;
const COOL_LOAD: f32 = 0.70;
const COOL_AFTER: f32 = 5.0;

/// Pointer harus diam selama ini sebelum kucing mungkin menerkam.
const POUNCE_REST: f64 = 3.0;
const POUNCE_CHANCE: f32 = 1.0 / 3.0;
const CROUCH_TIME: f64 = 0.5;
const LEAP_TIME: f64 = 0.25;
const LAND_TIME: f64 = 0.15;
const LEAP_MAX: f32 = 300.0;

// Pemicu tingkah sekali jalan. Lamanya ada di `act`.
/// Tingkah yang belum sempat dimainkan batal setelah ini.
const WISH_TIME: f64 = 10.0;
/// Disapa lagi setelah selama ini tanpa input.
const AWAY: f32 = 300.0;
/// Kaget: suara sekeras `LOUD` yang datang paling lama `SUDDEN` detik setelah bunyi pertama sejak hening.
const HUSH: f64 = 30.0;
const LOUD: f32 = 0.35;
const SUDDEN: f64 = 0.3;
const SHOCK_EVERY: f64 = 120.0;
/// Selama masih di udara, pointer pun tidak bisa memotongnya.
const SHOCK_AIR: f64 = 1.2;
const SHOCK_TIME: f64 = 5.0;
/// Ngambek: diklik sebanyak ini di badannya.
const POKES: usize = 5;
const POKE_WINDOW: f64 = 3.0;
const SMUG_CHANCE: f32 = 1.0 / 3.0;
/// Joget dan ngetik selama ini baru ada tingkah penutupnya.
const DANCED: f32 = 20.0;
const TYPED: f64 = 20.0;
const HUH_EVERY: f64 = 300.0;

/// Tombol kiri ditahan sambil digeser sejauh ini dianggap drag.
const DRAG_START: f32 = 16.0;
/// Makin kecil makin cepat kucing naik ke pointer.
const GRAB: f32 = 0.04;
/// Ayunan badan: seberapa cepat (radian per detik), seberapa cepat reda, dan miringnya per px per detik.
const SWING_RATE: f32 = 8.0;
const SWING_FADE: f32 = 0.2;
const SWING_LEAN: f32 = 0.0006;
/// Miring per gambar ayunan, sama dengan di `art/cat.py`.
const SWING_STEP: f32 = 9.0 * std::f32::consts::PI / 180.0;
/// Digeser balik sejauh ini, kucing yang membawa barang ikut berbalik.
const CARRY_TURN: f32 = 24.0;
/// Berapa lama kakinya masih melangkah setelah pointer berhenti, dan mulai secepat apa ia melangkah.
const CARRY_MEMORY: f32 = 0.1;
const CARRY_STILL: f32 = 40.0;
const FALL_DOWN_TIME: f64 = 0.15;
const DROP_TIME: f64 = 0.3;

const SIT_AFTER: f64 = 3.0;
const DROWSY_AFTER: f64 = 45.0;
const SLEEP_AFTER: f64 = 60.0;
const LIE_TIME: f64 = 0.8;
const BLINK_TIME: f64 = 0.3;
const BLINK_EVERY: (f64, f64) = (3.0, 6.0);
const GROOM_TIME: f64 = 3.0;
const GROOM_EVERY: (f64, f64) = (10.0, 20.0);
const CURIOUS_TIME: f64 = 1.6;
const CURIOUS_EVERY: (f64, f64) = (12.0, 25.0);
const TAIL_TIME: f64 = 7.2;
const TAIL_EVERY: (f64, f64) = (25.0, 60.0);
const WINK_TIME: f64 = 1.8;
const WINK_EVERY: (f64, f64) = (15.0, 30.0);
/// Memelas: selama ini tidak dielus.
const BEG_EVERY: f64 = 1800.0;
const HUNGRY_EVERY: f64 = 120.0;
/// Nempel ke layar: selama ini tanpa input apa pun.
const CLOSE_AFTER: f64 = 20.0;
const CLOSE_CHANCE: f32 = 1.0 / 3.0;
const CLOSE_EVERY: f64 = 600.0;

/// Tingkah acak selagi duduk, urut prioritas: lamanya dan jarak antar kemunculan.
const ANTICS: [(Mood, f64, (f64, f64)); 5] = [
    (Mood::Tail, TAIL_TIME, TAIL_EVERY),
    (Mood::Wink, WINK_TIME, WINK_EVERY),
    (Mood::Groom, GROOM_TIME, GROOM_EVERY),
    (Mood::Curious, CURIOUS_TIME, CURIOUS_EVERY),
    (Mood::Blink, BLINK_TIME, BLINK_EVERY),
];

/// Yang terjadi sejak tick sebelumnya.
#[derive(Clone, Copy, Default)]
pub struct Input {
    pub x: f32,
    pub y: f32,
    pub left: bool,
    pub right: bool,
    pub wheel: bool,
    pub volume: bool,
    /// Ada input selain mouse, tanpa tahu tombol apa.
    pub typed: bool,
    /// Pointer Windows sedang menunjukkan tanda tunggu.
    pub waiting: bool,
    /// Tombol kiri sedang ditahan.
    pub held: bool,
    /// Beban CPU 0 sampai 1.
    pub cpu: f32,
    /// Seberapa keras suara speaker sekarang, 0 sampai 1.
    pub sound: f32,
    /// Detik antara input ini dan input sebelumnya di seluruh Windows, 0 kalau tidak ada input baru.
    pub away: f32,
    /// Baterai 20% ke bawah.
    pub low: bool,
    pub plugged: bool,
    /// Boleh nempel ke layar.
    pub closeups: bool,
}

/// Gambar yang harus tampil.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub index: usize,
    pub flip: bool,
    /// Balon atau hati, digambar di atasnya dan tidak pernah dicermin.
    pub overlay: Option<usize>,
}

/// Urut dari prioritas tertinggi.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Mood {
    /// Ikut barang yang diseret user, caranya menurut `Hold`.
    Drag,
    Land,
    Dizzy,
    Meow,
    Roll,
    Pet,
    Shock,
    Stretch,
    Pounce,
    Run,
    // Dari sini sampai `Huh` dimainkan sekali setelah ada kejadian.
    Greet,
    Sulk,
    Eat,
    Smug,
    Goofy,
    Huh,
    Swat,
    Hot,
    Load,
    Type,
    Dance,
    Stand,
    // Dari sini sampai `Wink` muncul sendiri selagi duduk, dan diselesaikan walaupun sudah waktunya ngantuk.
    Beg,
    Hungry,
    Close,
    Tail,
    Wink,
    Groom,
    Curious,
    Blink,
    Sit,
    Drowsy,
    Sleep,
}

/// Cara kucing ikut saat user menyeret barang, bergantian tiap drag.
#[derive(Clone, Copy, PartialEq)]
enum Hold {
    /// Menggantung dengan dua tangan.
    Paws,
    /// Lari sambil menggigit barangnya.
    Carry,
    /// Menggantung dengan gigitan.
    Bite,
}

/// Balik arah pointer di satu sumbu.
#[derive(Clone, Copy)]
struct Axis {
    from: f32,
    peak: f32,
    shakes: [f64; 4],
    rubs: [f64; 3],
}

impl Axis {
    fn new(at: f32) -> Self {
        Self { from: at, peak: at, shakes: [f64::NEG_INFINITY; 4], rubs: [f64::NEG_INFINITY; 3] }
    }

    /// Lebar ayunan yang baru selesai, kalau pointer berbalik arah.
    fn turned(&mut self, at: f32) -> Option<f32> {
        let swing = self.peak - self.from;
        if (at - self.peak) * swing >= 0.0 {
            self.peak = at;
            return None;
        }
        if (at - self.peak).abs() < JITTER {
            return None;
        }
        self.from = self.peak;
        self.peak = at;
        (swing.abs() >= JITTER).then_some(swing.abs())
    }
}

/// Catat kejadian, lalu cek apakah semua yang tercatat masih di dalam `window` detik.
fn all_within<const N: usize>(times: &mut [f64; N], now: f64, window: f64) -> bool {
    times.rotate_left(1);
    times[N - 1] = now;
    now - times[0] <= window
}

/// Sambung rentetan kejadian (waktu pertama dan terakhir), atau mulai baru kalau jedanya sudah selama `gap`.
fn extend(burst: Option<(f64, f64)>, now: f64, gap: f64) -> Option<(f64, f64)> {
    let first = burst.filter(|(_, last)| now - last < gap).map_or(now, |(first, _)| first);
    Some((first, now))
}

/// Tingkah bergambar jadi: gambar pertama, jumlah gambar, dan lamanya. Tiap gambar tampil 0,1 detik, lalu berulang.
fn act(mood: Mood) -> Option<(usize, usize, f64)> {
    Some(match mood {
        Mood::Shock => (poses::SHOCK, 50, SHOCK_TIME),
        Mood::Greet => (poses::GREET, 36, 3.6),
        Mood::Sulk => (poses::SULK, 72, 7.2),
        Mood::Eat => (poses::EAT, 48, 4.8),
        Mood::Smug => (poses::SMUG, 48, 4.8),
        Mood::Goofy => (poses::GOOFY, 48, 4.8),
        Mood::Huh => (poses::HUH, 60, 6.0),
        Mood::Beg => (poses::BEG, 60, 6.0),
        Mood::Hungry => (poses::HUNGRY, 24, 4.8),
        Mood::Close => (poses::CLOSE, 54, 5.4),
        Mood::Tail => (poses::TAIL, 72, TAIL_TIME),
        Mood::Wink => (poses::WINK, 18, WINK_TIME),
        Mood::Drag
        | Mood::Land
        | Mood::Dizzy
        | Mood::Meow
        | Mood::Roll
        | Mood::Pet
        | Mood::Stretch
        | Mood::Pounce
        | Mood::Run
        | Mood::Swat
        | Mood::Hot
        | Mood::Load
        | Mood::Type
        | Mood::Dance
        | Mood::Stand
        | Mood::Groom
        | Mood::Curious
        | Mood::Blink
        | Mood::Sit
        | Mood::Drowsy
        | Mood::Sleep => return None,
    })
}

struct Leap {
    from: (f32, f32),
    by: (f32, f32),
}

/// Kucing yang memegang barang di pointer.
struct Hang {
    /// Sisa jarak ke tempatnya di pointer.
    gap: (f32, f32),
    pointer: (f32, f32),
    /// Titik terjauh pointer ke arah hadap kucing.
    edge: f32,
    /// Miring badan dalam radian, positif ke kanan layar.
    angle: f32,
    speed: f32,
}

pub struct Cat {
    pub x: f32,
    pub y: f32,
    pub mood: Mood,
    /// Detik sejak kucing dibuat. f64 karena f32 berhenti maju setelah beberapa hari.
    now: f64,
    /// Kapan tingkah sekarang mulai.
    since: f64,
    /// Kapan kucing terakhir sibuk.
    rest_from: f64,
    /// 0 hadap bawah, 4 kanan, 8 atas, 12 kiri.
    dir: u8,
    turn: f32,
    stride: f32,
    /// Kecepatan mengejar yang baru saja dipakai, px per detik.
    pace: f32,
    pointer: Option<(f32, f32)>,
    pointer_moved: f64,
    /// Pointer sempat diam cukup lama, jadi kejaran berikutnya boleh jadi terkaman.
    may_pounce: bool,
    axes: [Axis; 2],
    dizzy_until: f64,
    meow_until: f64,
    roll_until: f64,
    pet_until: f64,
    swat_until: f64,
    right_paw: bool,
    both_paws: bool,
    clicked: f64,
    waiting_from: Option<f64>,
    /// Ketikan pertama dan terakhir dari rentetan yang sedang jalan.
    typing: Option<(f64, f64)>,
    /// Suara pertama dan terakhir dari rentetan yang sedang jalan.
    sound: Option<(f64, f64)>,
    loudest: f32,
    music: bool,
    hot: bool,
    /// Berapa lama CPU sudah melewati batas untuk ganti keadaan `hot`.
    heat: f32,
    leap: Option<Leap>,
    /// Tempat tombol kiri mulai ditahan.
    pressed: Option<(f32, f32)>,
    hang: Option<Hang>,
    hold: Hold,
    /// Tingkah sekali jalan yang menunggu giliran, dan sejak kapan.
    wish: Option<(Mood, f64)>,
    plugged: bool,
    /// Bunyi pertama dan terakhir sejak hening. Pertama 0 berarti sudah tidak bisa mengagetkan.
    noise: Option<(f64, f64)>,
    /// Kapan terakhir kaget karena suara.
    shocked: f64,
    pokes: [f64; POKES],
    /// Berapa lama kucing joget di lagu ini.
    danced: f32,
    /// Kapan terakhir bingung karena ngetiknya berhenti.
    wondered: f64,
    /// Kapan tiap `ANTICS` muncul lagi.
    next: [f64; ANTICS.len()],
    /// Kapan terakhir ada input apa pun, juga yang tidak membuat kucingnya sibuk.
    input_at: f64,
    /// Kapan terakhir dielus atau memelas.
    begged: f64,
    /// Kapan terakhir lapar.
    hungered: f64,
    /// Kapan terakhir nempel.
    closed: f64,
    /// Nempel sudah diundi di duduk yang ini, dan yang menang tapi belum sempat tampil.
    close_rolled: bool,
    close_due: bool,
    random: u32,
}

impl Cat {
    pub fn new(x: f32, y: f32, seed: u32) -> Self {
        Self {
            x,
            y,
            mood: Mood::Stand,
            now: 0.0,
            since: 0.0,
            rest_from: 0.0,
            dir: 0,
            turn: 0.0,
            stride: 0.0,
            pace: 0.0,
            pointer: None,
            pointer_moved: 0.0,
            may_pounce: false,
            axes: [Axis::new(x), Axis::new(y)],
            dizzy_until: 0.0,
            meow_until: 0.0,
            roll_until: 0.0,
            pet_until: 0.0,
            swat_until: 0.0,
            right_paw: false,
            both_paws: false,
            clicked: f64::NEG_INFINITY,
            waiting_from: None,
            typing: None,
            sound: None,
            loudest: 0.0,
            music: false,
            hot: false,
            heat: 0.0,
            leap: None,
            pressed: None,
            hang: None,
            hold: Hold::Bite,
            wish: None,
            // Supaya aplikasi yang dibuka selagi dicas tidak langsung makan.
            plugged: true,
            noise: None,
            shocked: f64::NEG_INFINITY,
            pokes: [f64::NEG_INFINITY; POKES],
            danced: 0.0,
            wondered: f64::NEG_INFINITY,
            next: [0.0; ANTICS.len()],
            input_at: 0.0,
            begged: 0.0,
            hungered: f64::NEG_INFINITY,
            closed: f64::NEG_INFINITY,
            close_rolled: false,
            close_due: false,
            random: seed.max(1),
        }
    }

    /// Kucing baru yang berdiri di tempat lain, tapi tingkah yang berjeda panjang tetap menunggu sisanya.
    pub fn moved_to(&self, x: f32, y: f32) -> Self {
        // Jam kucing baru mulai lagi dari nol.
        let ago = |at: f64| at - self.now;
        Self {
            shocked: ago(self.shocked),
            wondered: ago(self.wondered),
            begged: ago(self.begged),
            hungered: ago(self.hungered),
            closed: ago(self.closed),
            ..Self::new(x, y, self.random)
        }
    }

    pub fn greet(&mut self) {
        self.wish(Mood::Greet);
    }

    /// Hitung hening dari sekarang. Jogetnya juga dilupakan, karena lagunya belum tentu habis.
    pub fn restart_hush(&mut self) {
        self.noise = Some((0.0, self.now));
        self.danced = 0.0;
    }

    /// Jam kucing berhenti selama dia sembunyi atau layar terkunci. Yang belum selesai jangan menyusul sejam kemudian.
    pub fn forget(&mut self) {
        self.restart_hush();
        // Kalau belum pernah tampil, sapaan pertamanya tetap ditunggu.
        if self.now > 0.0 {
            self.wish = None;
        }
        if self.mood < Mood::Stand || self.acting() {
            self.mood = Mood::Stand;
        }
        self.dizzy_until = 0.0;
        self.input_at = self.now;
        self.close_due = false;
        self.typing = None;
    }

    /// Mainkan `mood` begitu tidak ada yang lebih penting. Yang sudah menunggu cuma diganti oleh yang lebih atas.
    fn wish(&mut self, mood: Mood) {
        if mood != self.mood && self.wish.is_none_or(|(waiting, _)| mood < waiting) {
            self.wish = Some((mood, self.now));
        }
    }

    pub fn update(&mut self, input: &Input, dt: f32) {
        self.now += f64::from(dt);
        self.sense(input, dt);
        let mood = self.pick(input);
        if mood != self.mood {
            self.mood = mood;
            self.since = self.now;
            self.leap = None;
            self.hang = None;
            self.pace = 0.0;
            if mood == Mood::Drag {
                self.hold = match self.hold {
                    Hold::Paws => Hold::Carry,
                    Hold::Carry => Hold::Bite,
                    Hold::Bite => Hold::Paws,
                };
            }
        }
        if mood < Mood::Stand {
            self.rest_from = self.now;
        }
        if self.acting() {
            // Klik selama tingkah sekali jalan tidak dibalas, juga tidak sesudahnya. Tingkah selagi duduk tidak
            // terpengaruh, karena klik sudah mengakhirinya di `pick`.
            self.swat_until = self.now;
        }
        match mood {
            Mood::Run => self.chase(input, dt),
            Mood::Pounce => self.pounce(input),
            Mood::Drag => self.follow(input, dt),
            Mood::Land => self.fall(),
            _ => {}
        }
        let frozen = match mood {
            Mood::Pounce => self.age() >= CROUCH_TIME,
            _ => matches!(
                mood,
                Mood::Drag
                    | Mood::Land
                    | Mood::Dizzy
                    | Mood::Roll
                    | Mood::Pet
                    | Mood::Shock
                    | Mood::Stretch
                    | Mood::Curious
                    | Mood::Sleep
            ),
        };
        if !frozen {
            self.face(input.x - self.x, input.y - self.y, dt);
        }
    }

    /// Terjemahkan input jadi pemicu.
    fn sense(&mut self, input: &Input, dt: f32) {
        self.wish = self.wish.filter(|(_, from)| self.now - from < WISH_TIME);
        let at = (input.x, input.y);
        let moved = self.pointer.replace(at).is_some_and(|old| old != at);
        if moved {
            self.pointer_moved = self.now;
            self.typing = None;
            if self.mood != Mood::Drag {
                self.sense_swings(at);
            }
        } else if self.now - self.pointer_moved >= POUNCE_REST {
            self.may_pounce = true;
        }
        let touched = moved
            || input.left
            || input.right
            || input.wheel
            || input.volume
            || input.typed
            || input.held
            || input.away > 0.0;
        if touched {
            self.input_at = self.now;
        }
        if touched || !input.closeups {
            self.close_due = false;
        }
        self.pressed = input.held.then(|| self.pressed.unwrap_or(at));
        if input.volume {
            self.meow_until = self.now + MEOW_TIME;
            self.typing = None;
        }
        if input.wheel {
            self.roll_until = self.now + ROLL_TIME;
        }
        if input.left || input.right {
            self.both_paws = input.left && input.right || self.now - self.clicked < DOUBLE_CLICK;
            self.clicked = self.now;
            self.swat_until = self.now + if self.both_paws { PAWS_TIME } else { SWAT_TIME };
            self.right_paw = input.right;
            if self.mood == Mood::Swat {
                self.since = self.now;
            }
            if self.on_body(at) && all_within(&mut self.pokes, self.now, POKE_WINDOW) {
                self.wish(Mood::Sulk);
            }
        }
        if self.mood == Mood::Sulk {
            // Klik yang membuatnya ngambek dan yang datang selagi ngambek tidak dihitung lagi sesudahnya.
            self.pokes = [f64::NEG_INFINITY; POKES];
        }
        if input.typed && !moved {
            self.typing = extend(self.typing, self.now, TYPING_GAP);
        }
        if let Some((first, last)) = self.typing
            && self.now - last >= TYPING_GAP
        {
            self.typing = None;
            // Klik dan scroll juga berarti tangannya sudah pindah ke mouse.
            let mouse = self.clicked.max(self.roll_until - ROLL_TIME);
            if last - first >= TYPED && mouse <= last && self.now - self.wondered >= HUH_EVERY {
                self.wondered = self.now;
                self.wish(Mood::Huh);
            }
        }
        self.loudest = input.sound.max(self.loudest * (-dt / LOUD_MEMORY).exp());
        if input.sound > SILENCE && input.sound > self.loudest * QUIET_PART {
            self.sound = extend(self.sound, self.now, if self.music { MUSIC_STOP } else { MUSIC_GAP });
        }
        self.music =
            self.sound.is_some_and(|(first, last)| last - first >= MUSIC_AFTER && self.now - last < MUSIC_STOP);
        if self.mood == Mood::Dance {
            self.danced += dt;
        }
        if !self.music {
            if self.danced >= DANCED {
                self.wish(Mood::Goofy);
            }
            self.danced = 0.0;
        }
        if input.sound > SILENCE {
            self.noise = extend(self.noise, self.now, HUSH);
        }
        self.waiting_from = input.waiting.then(|| self.waiting_from.unwrap_or(self.now));
        let crossing = if self.hot { input.cpu < COOL_LOAD } else { input.cpu > HOT_LOAD };
        self.heat = if crossing { self.heat + dt } else { 0.0 };
        if self.heat >= if self.hot { COOL_AFTER } else { HOT_AFTER } {
            self.hot = !self.hot;
            self.heat = 0.0;
        }
        if input.away >= AWAY {
            self.greet();
        }
        if input.low && input.plugged && !self.plugged {
            self.wish(Mood::Eat);
        }
        self.plugged = input.plugged;
        if self.mood == Mood::Dizzy && self.now >= self.dizzy_until {
            self.wish(Mood::Sulk);
        }
        if self.now < self.pet_until {
            self.begged = self.now;
            self.wish = self.wish.filter(|(mood, _)| *mood != Mood::Sulk);
        }
    }

    fn on_body(&self, at: (f32, f32)) -> bool {
        (at.0 - self.x).hypot(at.1 - self.y) < BODY_RADIUS
    }

    fn sense_swings(&mut self, at: (f32, f32)) {
        let on_body = self.on_body(at);
        for (axis, at) in self.axes.iter_mut().zip([at.0, at.1]) {
            let Some(width) = axis.turned(at) else { continue };
            if width >= SHAKE_WIDTH {
                if all_within(&mut axis.shakes, self.now, SHAKE_WINDOW) {
                    self.dizzy_until = self.now + DIZZY_TIME;
                }
            } else if on_body && all_within(&mut axis.rubs, self.now, PET_WINDOW) {
                self.pet_until = self.now + PET_TIME;
            }
        }
    }

    /// Tingkah dengan prioritas tertinggi yang sedang terpicu.
    fn pick(&mut self, input: &Input) -> Mood {
        let (dx, dy) = (input.x - self.x, input.y - self.y);
        let dist = dx.hypot(dy);
        let far = dist > START || self.mood == Mood::Run && dist > STOP + 0.5;
        let swatting = self.now < self.swat_until;
        let asleep = self.mood == Mood::Sleep;
        let waiting = self.waiting_from.is_some_and(|from| self.now - from >= LOAD_AFTER);
        let typing = self
            .typing
            .is_some_and(|(first, last)| last - first >= TYPING_START && self.now - last < TYPING_GAP);
        let pouncing = self.still_in(Mood::Pounce, CROUCH_TIME + LEAP_TIME + LAND_TIME);
        if self.mood == Mood::Pounce && !pouncing && !far && self.roll_dice() < SMUG_CHANCE {
            self.wish(Mood::Smug);
        }
        let startled = input.sound > LOUD
            && self.noise.is_some_and(|(first, _)| first >= HUSH && self.now - first <= SUDDEN);
        if startled {
            // Satu bunyi dinilai sekali. Kalau saat itu ada yang lebih penting, kagetnya tidak menyusul.
            self.restart_hush();
        }

        let dragged = |(x, y): (f32, f32)| (input.x - x).hypot(input.y - y) >= DRAG_START;
        if input.held && self.mood == Mood::Drag || self.pressed.is_some_and(dragged) {
            Mood::Drag
        } else if self.mood == Mood::Drag && self.hold != Hold::Carry || self.still_in(Mood::Land, DROP_TIME) {
            Mood::Land
        } else if self.now < self.dizzy_until {
            Mood::Dizzy
        } else if self.now < self.meow_until {
            Mood::Meow
        } else if self.now < self.roll_until {
            Mood::Roll
        } else if self.now < self.pet_until {
            Mood::Pet
        } else if self.still_in(Mood::Shock, SHOCK_AIR) || asleep && swatting {
            Mood::Shock
        } else if startled && self.now - self.shocked >= SHOCK_EVERY {
            // Terbang dari awal, walaupun masih mendarat dari kaget sebelumnya.
            (self.shocked, self.since) = (self.now, self.now);
            Mood::Shock
        } else if self.still_in(Mood::Stretch, WAKE_TIME + STRETCH_TIME)
            || asleep && (far || self.hot || typing || self.music || self.wish.is_some())
        {
            Mood::Stretch
        } else if pouncing {
            Mood::Pounce
        } else if far {
            let rested = std::mem::take(&mut self.may_pounce);
            if rested && dx.abs() > dy.abs() && self.roll_dice() < POUNCE_CHANCE { Mood::Pounce } else { Mood::Run }
        } else if self.mood < Mood::Stand && act(self.mood).is_some_and(|(_, _, time)| self.age() < time) {
            self.mood
        } else if let Some((mood, _)) = self.wish.take() {
            mood
        } else if swatting {
            Mood::Swat
        } else if self.hot {
            Mood::Hot
        } else if waiting && !asleep {
            Mood::Load
        } else if typing {
            Mood::Type
        } else if self.music {
            Mood::Dance
        } else {
            self.rest(input)
        }
    }

    fn rest(&mut self, input: &Input) -> Mood {
        let resting = self.now - self.rest_from;
        if (SIT_AFTER..DROWSY_AFTER).contains(&resting) {
            if self.mood == Mood::Stand {
                for (i, (_, _, every)) in ANTICS.into_iter().enumerate() {
                    self.next[i] = self.soon(every);
                }
                (self.close_rolled, self.close_due) = (false, false);
            }
            if !self.close_rolled && self.now - self.input_at >= CLOSE_AFTER {
                self.close_rolled = true;
                self.close_due =
                    input.closeups && self.now - self.closed >= CLOSE_EVERY && self.roll_dice() < CLOSE_CHANCE;
            }
        }
        // Tingkah yang sedang tampil diselesaikan dulu. Nempel langsung bubar begitu ada input.
        let wanted = self.mood != Mood::Close || input.closeups && self.input_at < self.since;
        if wanted && act(self.mood).is_some_and(|(_, _, time)| self.age() < time) {
            return self.mood;
        }
        if resting >= SLEEP_AFTER {
            return Mood::Sleep;
        }
        if resting >= DROWSY_AFTER {
            return Mood::Drowsy;
        }
        if resting < SIT_AFTER {
            return Mood::Stand;
        }
        if ANTICS.iter().any(|&(mood, time, _)| self.still_in(mood, time)) {
            return self.mood;
        }
        if self.now - self.begged >= BEG_EVERY {
            self.begged = self.now;
            return Mood::Beg;
        }
        if input.low && !input.plugged && self.now - self.hungered >= HUNGRY_EVERY {
            self.hungered = self.now;
            return Mood::Hungry;
        }
        if std::mem::take(&mut self.close_due) {
            self.closed = self.now;
            return Mood::Close;
        }
        for (i, (mood, time, every)) in ANTICS.into_iter().enumerate() {
            if self.now >= self.next[i] {
                // Jeda kedip dihitung dari mulainya, yang lain dari selesainya.
                self.next[i] = self.soon(every) + if mood == Mood::Blink { 0.0 } else { time };
                return mood;
            }
        }
        Mood::Sit
    }

    fn age(&self) -> f64 {
        self.now - self.since
    }

    fn still_in(&self, mood: Mood, time: f64) -> bool {
        self.mood == mood && self.age() < time
    }

    fn soon(&mut self, (from, to): (f64, f64)) -> f64 {
        self.now + from + f64::from(self.roll_dice()) * (to - from)
    }

    /// Angka acak 0 sampai 1 (xorshift32).
    fn roll_dice(&mut self) -> f32 {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 17;
        self.random ^= self.random << 5;
        (self.random >> 8) as f32 / (1 << 24) as f32
    }

    fn chase(&mut self, input: &Input, dt: f32) {
        let (dx, dy) = (input.x - self.x, input.y - self.y);
        let dist = dx.hypot(dy);
        let left = dist - STOP;
        self.pace = (left / FOLLOW).clamp(MIN_SPEED, MAX_SPEED).max(self.pace * (-dt / PACE_MEMORY).exp());
        let eased = left * (1.0 - (-dt / FOLLOW).exp());
        let step = eased.clamp(MIN_SPEED * dt, MAX_SPEED * dt).min(left);
        self.x += dx / dist * step;
        self.y += dy / dist * step;
        self.step(dt);
    }

    fn step(&mut self, dt: f32) {
        let fps = if self.pace < WALK_BELOW { WALK_FPS } else { RUN_FPS };
        self.stride = (self.stride + dt * fps) % f32::from(RUN_FRAMES);
    }

    /// Ancang-ancang di tempat, lalu lompat lurus ke arah pointer.
    fn pounce(&mut self, input: &Input) {
        let progress = (self.age() - CROUCH_TIME) / LEAP_TIME;
        if progress < 0.0 {
            return;
        }
        let from = (self.x, self.y);
        let leap = self.leap.get_or_insert_with(|| {
            let (dx, dy) = (input.x - from.0, input.y - from.1);
            let dist = dx.hypot(dy).max(1.0);
            let length = (dist - STOP).clamp(0.0, LEAP_MAX);
            Leap { from, by: (dx / dist * length, dy / dist * length) }
        });
        let progress = progress.min(1.0) as f32;
        self.x = leap.from.0 + leap.by.0 * progress;
        self.y = leap.from.1 + leap.by.1 * progress;
    }

    /// Mendekat ke barang di pointer, lalu menempel di situ sambil lari atau menggantung.
    fn follow(&mut self, input: &Input, dt: f32) {
        let carry = self.hold == Hold::Carry;
        let facing = |dir: u8| if dir > 8 { -1.0 } else { 1.0 };
        let turned = match &self.hang {
            // Menghadap barangnya. Gambarnya cuma ada untuk arah 3 dan cerminnya.
            None => {
                self.dir = if input.x < self.x { 13 } else { 3 };
                false
            }
            Some(hang) => carry && (hang.edge - input.x) * facing(self.dir) > CARRY_TURN,
        };
        if turned {
            self.dir = 16 - self.dir;
        }
        let side = facing(self.dir);
        let (x, y) = if carry { poses::BITE } else { poses::GRIP };
        let place = (input.x - side * (x as f32 - ANCHOR.0), input.y - (y as f32 - ANCHOR.1));
        let gap = (self.x - place.0, self.y - place.1);
        let pointer = (input.x, input.y);
        let hang = self.hang.get_or_insert(Hang { gap, pointer, edge: input.x, angle: 0.0, speed: 0.0 });
        if turned {
            hang.gap = gap;
            hang.edge = input.x;
        } else if (input.x - hang.edge) * side > 0.0 {
            hang.edge = input.x;
        }
        let left = (-dt / GRAB).exp();
        hang.gap = (hang.gap.0 * left, hang.gap.1 * left);
        (self.x, self.y) = (place.0 + hang.gap.0, place.1 + hang.gap.1);
        let old = std::mem::replace(&mut hang.pointer, pointer);
        let speed = ((input.x - old.0) / dt.max(0.001), (input.y - old.1) / dt.max(0.001));

        if carry {
            self.pace = speed.0.hypot(speed.1).max(self.pace * (-dt / CARRY_MEMORY).exp());
            self.step(dt);
            return;
        }
        // Badan tertinggal di belakang arah geser. Langkahnya dibatasi supaya ayunannya tidak meledak setelah macet.
        let most = SWING_STEP * (poses::SWINGS / 2) as f32;
        let lean = (-speed.0 * SWING_LEAN).clamp(-most, most);
        let dt = dt.min(0.05);
        hang.speed += (SWING_RATE * (lean - hang.angle) - 2.0 * SWING_FADE * hang.speed) * SWING_RATE * dt;
        hang.angle += hang.speed * dt;
    }

    /// Jatuh dari pointer ke jarak berhenti yang biasa, supaya pointernya tidak tertutup.
    fn fall(&mut self) {
        let from = (self.x, self.y);
        let leap = self.leap.get_or_insert(Leap { from, by: (0.0, STOP - ANCHOR.1 + poses::GRIP.1 as f32) });
        self.y = leap.from.1 + leap.by.1 * (self.age() / FALL_DOWN_TIME).min(1.0) as f32;
    }

    fn face(&mut self, dx: f32, dy: f32, dt: f32) {
        if dx.hypot(dy) < 1.0 {
            return;
        }
        let wanted = (dx.atan2(dy) / FRAC_PI_8).round() as i32;
        let away = (wanted - i32::from(self.dir) + 24).rem_euclid(16) - 8;
        self.turn = if away == 0 { 0.0 } else { self.turn + dt * TURN_RATE };
        let steps = self.turn as i32;
        self.turn -= steps as f32;
        self.dir = (i32::from(self.dir) + away.clamp(-steps, steps)).rem_euclid(16) as u8;
    }

    /// Bergerak, jadi perlu tick cepat.
    pub fn busy(&self) -> bool {
        self.mood <= Mood::Run || self.mood == Mood::Swat
    }

    /// Sedang memainkan tingkah bergambar jadi, sekali jalan atau selagi duduk.
    pub fn acting(&self) -> bool {
        act(self.mood).is_some()
    }

    pub fn view(&self) -> View {
        let age = self.age();
        // Berulang terus, atau sekali saja selama `time` detik.
        let cycle = |first: usize, count: usize, fps: f64| first + (age * fps) as usize % count;
        let once = |first: usize, count: usize, from: f64, time: f64| {
            first + (((age - from) / time * count as f64) as usize).min(count - 1)
        };
        let purr = age % (2.0 * PURR_TIME);
        let turned = match self.mood {
            Mood::Dizzy if age < SPIN_TIME => age / SPIN_TIME * SPIN_TURNS * 16.0,
            Mood::Pet if purr < PURR_TIME => purr / PURR_TIME * 16.0,
            _ => 0.0,
        };
        let (dir, flip) = mirror((self.dir + turned as u8) % 16);
        let facing = poses::STAND + usize::from(dir) * poses::PER_DIR;
        let gait = if self.pace < WALK_BELOW { poses::WALK } else { poses::RUN };
        let running = facing + gait + self.stride as usize % usize::from(RUN_FRAMES);
        let carry = self.mood == Mood::Drag && self.hold == Hold::Carry;
        let index = match self.mood {
            Mood::Drag if carry => if self.pace < CARRY_STILL { facing } else { running },
            Mood::Drag => {
                let angle = self.hang.as_ref().map_or(0.0, |hang| if flip { -hang.angle } else { hang.angle });
                let middle = (poses::SWINGS / 2) as f32;
                let step = ((angle / SWING_STEP).round() + middle).clamp(0.0, 2.0 * middle) as usize;
                let first = if self.hold == Hold::Paws { poses::HANG + 2 * poses::SWINGS } else { poses::HANG };
                cycle(0, 2, 4.0) * poses::SWINGS + first + step
            }
            // Dua gambar terakhir terkaman juga gambar mendarat.
            Mood::Land => once(poses::POUNCE + 6, 2, 0.0, DROP_TIME),
            Mood::Dizzy if age < SPIN_TIME => facing,
            Mood::Dizzy if age < SPIN_TIME + FALL_TIME => once(poses::FALL, 3, SPIN_TIME, FALL_TIME),
            Mood::Dizzy if self.dizzy_until - self.now > SIT_UP_TIME => cycle(poses::FLAT, 4, 6.0),
            Mood::Dizzy => cycle(poses::DIZZY, 4, 8.0),
            Mood::Meow => cycle(poses::MEOW, 3, 6.0),
            Mood::Roll => cycle(poses::ROLL, 8, 16.0),
            Mood::Pet if purr < PURR_TIME => poses::PURR + usize::from(dir),
            Mood::Pet => cycle(poses::PET, 4, 5.0),
            Mood::Stretch if age < WAKE_TIME => once(poses::WAKE, 3, 0.0, WAKE_TIME),
            Mood::Stretch => once(poses::STRETCH, 6, WAKE_TIME, STRETCH_TIME),
            Mood::Pounce if age < CROUCH_TIME => cycle(poses::POUNCE, 4, 12.0),
            Mood::Pounce => {
                let leap = (age - CROUCH_TIME) / LEAP_TIME;
                poses::POUNCE + 4 + ((leap * 3.0) as usize).min(3)
            }
            Mood::Run => running,
            Mood::Swat if self.both_paws => once(poses::PAWS, 4, 0.0, PAWS_TIME),
            Mood::Swat => once(poses::SWAT, 3, 0.0, SWAT_TIME),
            Mood::Hot => cycle(poses::HOT, 3, 5.0),
            Mood::Load => cycle(poses::LOAD, 8, 10.0),
            Mood::Type => cycle(poses::TYPE, 4, 8.0),
            Mood::Dance => cycle(poses::DANCE, 8, 5.0),
            Mood::Stand => facing + [0, poses::SWAY, 0, poses::SWAY + 1][cycle(0, 4, 3.0)],
            Mood::Groom => cycle(poses::GROOM, 6, 6.0),
            Mood::Curious => once(poses::CURIOUS, 4, 0.0, CURIOUS_TIME),
            Mood::Blink => once(poses::BLINK, 3, 0.0, BLINK_TIME),
            Mood::Sit => cycle(poses::SIT, 4, 3.0),
            Mood::Drowsy => cycle(poses::DROWSY, 4, 1.5),
            Mood::Sleep if age < LIE_TIME => once(poses::LIE, 4, 0.0, LIE_TIME),
            Mood::Sleep => cycle(poses::SLEEP, 2, 1.0),
            _ => act(self.mood).map_or(facing, |(first, count, _)| cycle(first, count, 10.0)),
        };
        View {
            index,
            flip: match self.mood {
                Mood::Swat => self.right_paw && !self.both_paws,
                // Gambarnya punya huruf atau tanda baca, atau bersambung dengan yang punya.
                Mood::Sleep | Mood::Stretch | Mood::Curious | Mood::Dance => false,
                _ => flip && !self.acting(),
            },
            overlay: match self.mood {
                Mood::Drag if carry => Some(poses::FOLDER),
                Mood::Meow => Some(cycle(poses::BALLOON, 2, 4.0)),
                Mood::Pet if purr < PURR_TIME => Some(cycle(poses::HEARTS, 4, 5.0)),
                _ => None,
            },
        }
    }
}

/// Gambar arah cuma ada untuk 0 sampai 8, sisanya hasil cermin.
fn mirror(dir: u8) -> (u8, bool) {
    if dir > 8 { (16 - dir, true) } else { (dir, false) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// Kucing di (0, 0) dengan pointer 70 px di kanannya.
    fn resting() -> Cat {
        Cat::new(0.0, 0.0, 1)
    }

    fn at(x: f32, y: f32) -> Input {
        Input { x, y, ..Input::default() }
    }

    const NEAR: Input =
        Input { x: 70.0, y: 0.0, left: false, right: false, wheel: false, volume: false, typed: false, waiting: false, held: false, cpu: 0.0, sound: 0.0, away: 0.0, low: false, plugged: false, closeups: false };

    fn run(cat: &mut Cat, input: Input, secs: f32) {
        for _ in 0..(secs / DT).round() as u32 {
            cat.update(&input, DT);
        }
    }

    /// Pointer bolak-balik `width` px di sekitar (cx, 0), `turns` kali balik arah per detik.
    fn wave(time: f32, cx: f32, width: f32, turns: f32) -> Input {
        let phase = (time * turns / 2.0).fract();
        let side = if phase < 0.5 { phase * 4.0 - 1.0 } else { 3.0 - phase * 4.0 };
        at(cx + side * width / 2.0, 0.0)
    }

    fn swing(cat: &mut Cat, cx: f32, width: f32, turns: f32, secs: f32) -> Vec<Mood> {
        (0..(secs / DT).round() as u32)
            .map(|i| {
                cat.update(&wave(i as f32 * DT, cx, width, turns), DT);
                cat.mood
            })
            .collect()
    }

    /// Berapa detik `cat` bertahan di tingkahnya sekarang.
    fn lasts(cat: &mut Cat, input: Input) -> f32 {
        let (mood, mut ticks) = (cat.mood, 0);
        while cat.mood == mood && ticks < 10_000 {
            cat.update(&input, DT);
            ticks += 1;
        }
        ticks as f32 * DT
    }

    fn dist(cat: &Cat, tx: f32, ty: f32) -> f32 {
        (cat.x - tx).hypot(cat.y - ty)
    }

    fn sitting(mood: Mood) -> bool {
        matches!(mood, Mood::Sit | Mood::Blink | Mood::Groom | Mood::Curious | Mood::Tail | Mood::Wink)
    }

    // Gerak

    #[test]
    fn stays_put_inside_start_distance() {
        let mut cat = resting();
        run(&mut cat, at(89.0, 0.0), 1.0);
        assert_eq!((cat.x, cat.y, cat.mood), (0.0, 0.0, Mood::Stand));
    }

    #[test]
    fn runs_past_start_and_stops_on_the_side_it_came_from() {
        let mut cat = resting();
        cat.update(&at(91.0, 0.0), DT);
        assert_eq!(cat.mood, Mood::Run);
        run(&mut cat, at(500.0, 0.0), 2.0);
        assert_eq!(cat.mood, Mood::Stand);
        assert!((cat.x - 430.0).abs() < 1.0 && cat.y.abs() < 0.01, "{} {}", cat.x, cat.y);
    }

    #[test]
    fn catches_up_from_500px_in_under_half_a_second() {
        let mut cat = resting();
        run(&mut cat, at(500.0, 0.0), 0.4);
        assert!(dist(&cat, 500.0, 0.0) < START);
    }

    #[test]
    fn never_exceeds_max_speed() {
        let mut cat = resting();
        cat.update(&at(100_000.0, 0.0), DT);
        assert!(cat.x > 0.0 && cat.x <= MAX_SPEED * DT + 0.01, "{}", cat.x);
    }

    #[test]
    fn long_tick_does_not_overshoot() {
        let mut cat = resting();
        for _ in 0..50 {
            cat.update(&at(300.0, 0.0), 1.0);
            assert!(cat.x <= 300.0 - STOP + 0.01, "{}", cat.x);
        }
        assert!(cat.x > 220.0);
    }

    #[test]
    fn target_on_top_of_cat_is_safe() {
        let mut cat = Cat::new(5.0, 5.0, 1);
        run(&mut cat, at(5.0, 5.0), 0.5);
        assert_eq!((cat.x, cat.y), (5.0, 5.0));
    }

    #[test]
    fn works_on_a_monitor_with_negative_coordinates() {
        let mut cat = Cat::new(100.0, 100.0, 1);
        run(&mut cat, at(-1500.0, -300.0), 3.0);
        assert!((dist(&cat, -1500.0, -300.0) - STOP).abs() < 1.0);
    }

    #[test]
    fn faces_the_target() {
        for (tx, ty, dir) in [(0.0, 80.0, 0), (80.0, 0.0, 4), (0.0, -80.0, 8), (-80.0, 0.0, 12), (56.0, 56.0, 2)] {
            let mut cat = resting();
            run(&mut cat, at(tx, ty), 1.0);
            assert_eq!(cat.dir, dir, "target {tx},{ty}");
        }
    }

    #[test]
    fn turns_through_the_shorter_side() {
        let mut cat = resting();
        cat.update(&at(-80.0, 80.0), 0.03);
        assert_eq!(cat.dir, 15);
    }

    #[test]
    fn left_directions_are_mirrored() {
        assert_eq!([mirror(0), mirror(8), mirror(9), mirror(15)], [(0, false), (8, false), (7, true), (1, true)]);
    }

    // Istirahat

    #[test]
    fn sits_after_3_seconds_gets_drowsy_after_45_and_sleeps_after_60() {
        let mut cat = resting();
        run(&mut cat, NEAR, 2.9);
        assert_eq!(cat.mood, Mood::Stand);
        run(&mut cat, NEAR, 0.2);
        assert!(sitting(cat.mood), "{:?}", cat.mood);
        // Kejar ekor dan kedip sebelah yang mulai sebelum detik 45 menunda ngantuk, jadi di sini tidak dijadwalkan.
        cat.next[..2].fill(f64::INFINITY);
        run(&mut cat, NEAR, 41.7);
        assert!(sitting(cat.mood), "{:?}", cat.mood);
        // Yang lain tidak menundanya, juga yang baru saja mulai.
        (cat.mood, cat.next[2]) = (Mood::Sit, cat.now);
        cat.update(&NEAR, DT);
        assert_eq!(cat.mood, Mood::Groom);
        run(&mut cat, NEAR, 0.4);
        assert_eq!(cat.mood, Mood::Drowsy);
        run(&mut cat, NEAR, 14.6);
        assert_eq!(cat.mood, Mood::Drowsy);
        run(&mut cat, NEAR, 0.4);
        assert_eq!(cat.mood, Mood::Sleep);
    }

    #[test]
    fn blinks_grooms_and_wonders_at_random_while_sitting() {
        let mut cat = resting();
        let (mut blinks, mut grooms, mut wonders, mut before) = (0, 0, 0, cat.mood);
        for _ in 0..(44.0 / DT) as u32 {
            cat.update(&NEAR, DT);
            blinks += u32::from(cat.mood == Mood::Blink && before != Mood::Blink);
            grooms += u32::from(cat.mood == Mood::Groom && before != Mood::Groom);
            wonders += u32::from(cat.mood == Mood::Curious && before != Mood::Curious);
            before = cat.mood;
        }
        assert!((4..=14).contains(&blinks), "{blinks} kedip");
        assert!((1..=4).contains(&grooms), "{grooms} mandi");
        assert!((1..=4).contains(&wonders), "{wonders} penasaran");
    }

    #[test]
    fn sitting_antics_last_their_own_time() {
        for (mood, secs) in [(Mood::Blink, 0.3), (Mood::Groom, 3.0), (Mood::Curious, 1.6)] {
            let mut cat = resting();
            while cat.mood != mood {
                cat.update(&NEAR, DT);
                assert!(cat.now < 60.0, "{mood:?} tidak muncul");
            }
            assert!((lasts(&mut cat, NEAR) - secs).abs() < 0.05, "{mood:?}");
        }
    }

    #[test]
    fn wakes_up_and_stretches_when_the_pointer_leaves_then_chases() {
        let mut cat = resting();
        run(&mut cat, NEAR, 61.0);
        cat.update(&at(400.0, 0.0), DT);
        assert_eq!((cat.mood, cat.x), (Mood::Stretch, 0.0));
        assert!((lasts(&mut cat, at(400.0, 0.0)) - 1.4).abs() < 0.05);
        assert!(matches!(cat.mood, Mood::Run | Mood::Pounce), "{:?}", cat.mood);
    }

    #[test]
    fn loud_wakeups_skip_the_stretch() {
        let mut cat = resting();
        run(&mut cat, NEAR, 61.0);
        cat.update(&Input { volume: true, ..NEAR }, DT);
        assert_eq!(cat.mood, Mood::Meow);
    }

    // Goyang dan elus

    #[test]
    fn fast_wide_shaking_makes_it_dizzy_for_three_seconds() {
        let (mut cat, mut time) = (resting(), 0.0);
        while cat.mood != Mood::Dizzy {
            cat.update(&wave(time, 70.0, 150.0, 8.0), DT);
            time += DT;
            assert!(time < 1.2, "tidak pusing");
        }
        assert!((lasts(&mut cat, NEAR) - 3.0).abs() < 0.05);
    }

    #[test]
    fn dizzy_cats_spin_then_fall_then_sit_up() {
        use poses::*;
        let mut cat = resting();
        (cat.mood, cat.dizzy_until) = (Mood::Dizzy, 3.0);
        let mut at = |now: f64| {
            cat.now = now;
            cat.view().index
        };
        let spin: std::collections::BTreeSet<_> = (0..80).map(|i| at(f64::from(i) * 0.01)).collect();
        assert_eq!(spin.into_iter().collect::<Vec<_>>(), (0..9).map(|dir| STAND + dir * PER_DIR).collect::<Vec<_>>());
        assert!((FALL..FLAT).contains(&at(0.9)));
        assert!((FLAT..PURR).contains(&at(1.5)));
        assert!((DIZZY..MEOW).contains(&at(2.6)));
    }

    #[test]
    fn slow_wide_swings_do_not_make_it_dizzy() {
        let mut cat = resting();
        assert!(!swing(&mut cat, 70.0, 150.0, 2.5, 6.0).contains(&Mood::Dizzy));
    }

    #[test]
    fn small_rubs_on_the_body_are_petting() {
        let mut cat = resting();
        let moods = swing(&mut cat, 10.0, 40.0, 3.0, 3.0);
        assert!(moods.contains(&Mood::Pet) && !moods.contains(&Mood::Dizzy));
        assert!(lasts(&mut cat, at(10.0, 0.0)) <= 2.05);
    }

    #[test]
    fn petted_cats_turn_a_full_circle_with_hearts() {
        use poses::*;
        let mut cat = resting();
        (cat.mood, cat.dir) = (Mood::Pet, 5);
        let views: Vec<_> = (0..160)
            .map(|i| {
                cat.now = f64::from(i) * 0.01;
                cat.view()
            })
            .collect();
        assert!(views.iter().all(|v| (PURR..HEARTS).contains(&v.index) && (HEARTS..SHOCK).contains(&v.overlay.unwrap())));
        let seen: std::collections::BTreeSet<_> = views.iter().map(|v| (v.index, v.flip)).collect();
        assert_eq!(seen.len(), 16, "harus lewat semua arah");
    }

    #[test]
    fn rubs_beside_the_body_are_not_petting() {
        let mut cat = resting();
        assert!(!swing(&mut cat, 72.0, 20.0, 3.0, 3.0).contains(&Mood::Pet));
    }

    #[test]
    fn hand_jitter_is_not_petting() {
        let mut cat = resting();
        assert!(!swing(&mut cat, 10.0, 3.0, 6.0, 3.0).contains(&Mood::Pet));
    }

    // Volume, scroll, klik

    #[test]
    fn holding_a_volume_key_is_not_typing() {
        let mut cat = resting();
        for i in 0..400 {
            // Windows melaporkan tombol volume sebagai ketikan, dan volumenya berubah berkali-kali.
            cat.update(&Input { typed: i % 5 == 0, volume: i % 10 == 0, ..NEAR }, DT);
        }
        for _ in 0..200 {
            cat.update(&NEAR, DT);
            assert!(cat.mood != Mood::Type);
        }
    }

    #[test]
    fn volume_makes_it_meow_with_a_balloon_until_1200ms_after_the_last_press() {
        let mut cat = resting();
        cat.update(&Input { volume: true, ..NEAR }, DT);
        assert_eq!(cat.mood, Mood::Meow);
        assert!(cat.view().overlay.is_some());
        run(&mut cat, NEAR, 1.0);
        cat.update(&Input { volume: true, ..NEAR }, DT);
        assert!((lasts(&mut cat, NEAR) - 1.2).abs() < 0.05);
        assert!(cat.view().overlay.is_none());
    }

    #[test]
    fn scrolling_rolls_until_400ms_after_the_last_notch() {
        let mut cat = resting();
        run(&mut cat, Input { wheel: true, ..NEAR }, 1.0);
        assert_eq!(cat.mood, Mood::Roll);
        assert!((lasts(&mut cat, NEAR) - 0.4).abs() < 0.05);
    }

    #[test]
    fn clicks_swat_for_300ms_with_the_matching_paw() {
        let mut cat = resting();
        cat.update(&Input { left: true, ..NEAR }, DT);
        assert_eq!((cat.mood, cat.view().flip), (Mood::Swat, false));
        assert!((lasts(&mut cat, NEAR) - 0.3).abs() < 0.05);
        run(&mut cat, NEAR, 0.3);
        cat.update(&Input { right: true, ..NEAR }, DT);
        assert_eq!((cat.mood, cat.view().flip), (Mood::Swat, true));
        assert!((poses::SWAT..poses::LOAD).contains(&cat.view().index));
    }

    #[test]
    fn double_clicks_and_both_buttons_use_both_paws() {
        let both = |cat: &mut Cat| {
            assert_eq!(cat.mood, Mood::Swat);
            assert!((poses::PAWS..poses::FALL).contains(&cat.view().index));
            assert!((lasts(cat, NEAR) - 0.45).abs() < 0.05);
        };
        let mut cat = resting();
        cat.update(&Input { left: true, ..NEAR }, DT);
        run(&mut cat, NEAR, 0.2);
        cat.update(&Input { left: true, ..NEAR }, DT);
        both(&mut cat);
        run(&mut cat, NEAR, 1.0);
        cat.update(&Input { left: true, right: true, ..NEAR }, DT);
        both(&mut cat);
    }

    #[test]
    fn a_click_startles_a_sleeping_cat() {
        let mut cat = resting();
        run(&mut cat, NEAR, 61.0);
        cat.update(&Input { left: true, ..NEAR }, DT);
        assert_eq!(cat.mood, Mood::Shock);
        assert!((lasts(&mut cat, NEAR) - 5.0).abs() < 0.05);
        assert_eq!(cat.mood, Mood::Stand);
    }

    // Pointer tunggu

    #[test]
    fn shows_loading_while_windows_shows_a_busy_pointer() {
        let mut cat = resting();
        let waiting = Input { waiting: true, ..NEAR };
        run(&mut cat, waiting, 0.25);
        assert_eq!(cat.mood, Mood::Stand);
        run(&mut cat, waiting, 0.1);
        assert_eq!(cat.mood, Mood::Load);
        assert!(lasts(&mut cat, NEAR) < 0.05);
    }

    #[test]
    fn a_busy_pointer_does_not_wake_it() {
        let mut cat = resting();
        run(&mut cat, NEAR, 61.0);
        run(&mut cat, Input { waiting: true, ..NEAR }, 3.0);
        assert_eq!(cat.mood, Mood::Sleep);
    }

    #[test]
    fn clicks_do_not_interrupt_running() {
        let mut cat = resting();
        run(&mut cat, at(900.0, 0.0), 0.05);
        cat.update(&Input { left: true, ..at(900.0, 0.0) }, DT);
        assert_eq!(cat.mood, Mood::Run);
    }

    // Ngetik dan CPU

    #[test]
    fn types_along_after_3_seconds_and_stops_2_seconds_after_the_last_key() {
        let mut cat = resting();
        let typing = Input { typed: true, ..NEAR };
        run(&mut cat, typing, 2.8);
        assert_ne!(cat.mood, Mood::Type);
        run(&mut cat, typing, 0.4);
        assert_eq!(cat.mood, Mood::Type);
        assert!((lasts(&mut cat, NEAR) - 2.0).abs() < 0.05);
    }

    #[test]
    fn a_single_key_now_and_then_is_not_typing() {
        let mut cat = resting();
        for _ in 0..5 {
            cat.update(&Input { typed: true, ..NEAR }, DT);
            run(&mut cat, NEAR, 2.5);
            assert_ne!(cat.mood, Mood::Type);
        }
    }

    #[test]
    fn moving_the_mouse_restarts_the_typing_count() {
        let mut cat = resting();
        run(&mut cat, Input { typed: true, ..NEAR }, 2.8);
        cat.update(&Input { typed: true, ..at(75.0, 0.0) }, DT);
        run(&mut cat, Input { typed: true, ..at(75.0, 0.0) }, 1.0);
        assert_ne!(cat.mood, Mood::Type);
    }

    #[test]
    fn overheats_after_10_busy_seconds_and_recovers_after_5_calm_ones() {
        let mut cat = resting();
        let load = |cpu| Input { cpu, ..NEAR };
        run(&mut cat, load(0.9), 9.8);
        assert_ne!(cat.mood, Mood::Hot);
        run(&mut cat, load(0.9), 0.4);
        assert_eq!(cat.mood, Mood::Hot);
        run(&mut cat, load(0.8), 20.0);
        assert_eq!(cat.mood, Mood::Hot);
        assert!((lasts(&mut cat, load(0.5)) - 5.0).abs() < 0.05);
    }

    #[test]
    fn a_short_cpu_spike_is_ignored() {
        let mut cat = resting();
        for _ in 0..4 {
            run(&mut cat, Input { cpu: 1.0, ..NEAR }, 6.0);
            run(&mut cat, NEAR, 0.1);
            assert_ne!(cat.mood, Mood::Hot);
        }
    }

    // Musik

    const SONG: Input = Input { sound: 0.2, ..NEAR };

    /// Suara yang nyala `on` detik lalu turun ke `low` selama `off` detik, berulang selama 30 detik.
    fn hears(on: f32, off: f32, low: f32) -> bool {
        let mut cat = resting();
        (0..(30.0 / DT) as u32).any(|i| {
            let loud = (i as f32 * DT) % (on + off) < on;
            cat.update(&Input { sound: if loud { 0.2 } else { low }, ..NEAR }, DT);
            cat.mood == Mood::Dance
        })
    }

    #[test]
    fn dances_after_5_seconds_of_music_and_stops_2_seconds_after_it_ends() {
        let mut cat = resting();
        run(&mut cat, SONG, 4.9);
        assert_ne!(cat.mood, Mood::Dance);
        run(&mut cat, SONG, 0.2);
        assert_eq!(cat.mood, Mood::Dance);
        assert!((lasts(&mut cat, NEAR) - 2.0).abs() < 0.05);
        assert_eq!(cat.mood, Mood::Stand);
    }

    #[test]
    fn a_song_may_have_short_breaks_and_may_be_quiet() {
        assert!(hears(0.5, 0.4, 0.0));
        let mut cat = resting();
        run(&mut cat, Input { sound: 0.002, ..NEAR }, 5.1);
        assert_eq!(cat.mood, Mood::Dance);
        run(&mut cat, NEAR, 1.5);
        run(&mut cat, SONG, 1.0);
        assert_eq!(cat.mood, Mood::Dance, "jeda di tengah lagu");
    }

    #[test]
    fn talking_and_notification_sounds_are_not_music() {
        assert!(!hears(2.0, 0.6, 0.0), "omongan");
        assert!(!hears(2.0, 0.6, 0.01), "omongan dengan suara latar pelan");
        assert!(!hears(4.0, 20.0, 0.0), "notifikasi");
        assert!(!hears(0.0, 1.0, 0.0002), "desis");
    }

    #[test]
    fn music_wakes_it_up_first() {
        let mut cat = resting();
        run(&mut cat, NEAR, 61.0);
        run(&mut cat, SONG, 5.1);
        assert_eq!(cat.mood, Mood::Stretch);
        run(&mut cat, SONG, 1.5);
        assert_eq!(cat.mood, Mood::Dance);
    }

    #[test]
    fn keeps_dancing_after_a_click_or_a_chase() {
        let mut cat = resting();
        run(&mut cat, SONG, 6.0);
        cat.update(&Input { left: true, ..SONG }, DT);
        assert_eq!(cat.mood, Mood::Swat);
        run(&mut cat, SONG, 0.4);
        assert_eq!(cat.mood, Mood::Dance);
        run(&mut cat, Input { sound: 0.2, ..at(50.0, -400.0) }, 2.0);
        assert_eq!(cat.mood, Mood::Dance);
        assert!((dist(&cat, 50.0, -400.0) - STOP).abs() < 1.0);
    }

    // Nerkam

    /// Kucing istirahat `still` detik lalu pointer pindah ke (x, y).
    fn provoke(seed: u32, still: f32, x: f32, y: f32) -> Cat {
        let mut cat = Cat::new(0.0, 0.0, seed);
        run(&mut cat, NEAR, still);
        cat.update(&at(x, y), DT);
        cat
    }

    #[test]
    fn pounces_about_one_time_in_three_after_a_rest() {
        let pounces = (1..=300).filter(|seed| provoke(*seed, 4.0, 400.0, 50.0).mood == Mood::Pounce).count();
        assert!((70..=130).contains(&pounces), "{pounces} dari 300");
    }

    #[test]
    fn never_pounces_upward_or_without_a_rest() {
        assert!((1..=100).all(|seed| provoke(seed, 4.0, 50.0, -400.0).mood == Mood::Run));
        assert!((1..=100).all(|seed| provoke(seed, 2.0, 400.0, 0.0).mood == Mood::Run));
    }

    #[test]
    fn pounce_crouches_then_leaps_at_most_300px() {
        let mut cat = (1..=100).map(|seed| provoke(seed, 4.0, 900.0, 0.0)).find(|c| c.mood == Mood::Pounce).unwrap();
        run(&mut cat, at(900.0, 0.0), 0.45);
        assert_eq!((cat.mood, cat.x), (Mood::Pounce, 0.0));
        lasts(&mut cat, at(900.0, 0.0));
        assert!((250.0..=370.0).contains(&cat.x), "{}", cat.x);
    }

    #[test]
    fn pounce_leaps_facing_the_pointer() {
        for x in [400.0, -400.0] {
            let mut cat = (1..=100).map(|seed| provoke(seed, 4.0, x, 0.0)).find(|c| c.mood == Mood::Pounce).unwrap();
            run(&mut cat, at(x, 0.0), 0.6);
            assert_eq!((cat.mood, cat.view().flip), (Mood::Pounce, x < 0.0));
        }
    }

    #[test]
    fn pounce_lands_beside_the_pointer() {
        let mut cat = (1..=100).map(|seed| provoke(seed, 4.0, 200.0, 0.0)).find(|c| c.mood == Mood::Pounce).unwrap();
        run(&mut cat, at(200.0, 0.0), 2.0);
        assert!((dist(&cat, 200.0, 0.0) - STOP).abs() < 1.0, "{}", cat.x);
    }

    // Drag

    /// Tahan tombol kiri di (70, 0), lalu geser mendatar dengan kecepatan `speed` px per detik.
    fn drag(cat: &mut Cat, speed: f32, secs: f32) -> Input {
        let mut input = Input { held: true, ..NEAR };
        cat.update(&input, DT);
        for _ in 0..(secs / DT).round() as u32 {
            input.x += speed * DT;
            cat.update(&input, DT);
        }
        input
    }

    /// Nomor ayunan yang tampil, 0 paling belakang dan `SWINGS - 1` paling depan.
    fn sway(cat: &Cat) -> usize {
        assert_eq!(cat.mood, Mood::Drag);
        (cat.view().index - poses::HANG) % poses::SWINGS
    }

    #[test]
    fn holding_still_is_not_a_drag() {
        let mut cat = resting();
        run(&mut cat, Input { held: true, ..NEAR }, 1.0);
        run(&mut cat, Input { held: true, x: 75.0, ..NEAR }, 1.0);
        assert!(cat.mood > Mood::Land, "{:?}", cat.mood);
    }

    #[test]
    fn dragging_hangs_the_cat_from_the_pointer() {
        for (start, flip) in [(0.0, false), (140.0, true)] {
            let mut cat = Cat::new(start, 0.0, 1);
            let end = drag(&mut cat, 400.0, 0.5);
            assert_eq!((cat.mood, cat.view().flip), (Mood::Drag, flip));
            let side = if flip { -1.0 } else { 1.0 };
            let grip = (cat.x + side * (poses::GRIP.0 as f32 - ANCHOR.0), cat.y + poses::GRIP.1 as f32 - ANCHOR.1);
            assert!((grip.0 - end.x).hypot(grip.1 - end.y) < 1.0, "{grip:?}, pointer {}", end.x);
        }
    }

    #[test]
    fn the_body_trails_behind_then_swings_until_it_rests() {
        for (start, speed, trails_back) in [(0.0, 900.0, true), (0.0, -900.0, false), (140.0, 900.0, false)] {
            let mut cat = Cat::new(start, 0.0, 1);
            let end = drag(&mut cat, speed, 0.6);
            let middle = poses::SWINGS / 2;
            assert_eq!(sway(&cat) < middle, trails_back, "{}", sway(&cat));
            assert_ne!(sway(&cat), middle);
            let mut crossed = false;
            for _ in 0..60 {
                cat.update(&end, DT);
                crossed |= sway(&cat) != middle && (sway(&cat) > middle) == trails_back;
            }
            assert!(crossed);
            run(&mut cat, end, 3.0);
            assert_eq!(sway(&cat), middle);
        }
    }

    #[test]
    fn swinging_never_leaves_its_pictures() {
        let mut cat = resting();
        let mut input = Input { held: true, ..NEAR };
        for tick in 0..600 {
            input.x = if tick / 7 % 2 == 0 { -3000.0 } else { 3000.0 };
            cat.update(&input, if tick % 50 == 0 { 1.0 } else { DT });
            assert!((poses::HANG..poses::FOLDER).contains(&cat.view().index) || cat.mood != Mood::Drag);
        }
        assert_eq!(cat.mood, Mood::Drag);
    }

    #[test]
    fn letting_go_drops_the_cat_beside_the_pointer() {
        let mut cat = resting();
        let end = Input { held: false, ..drag(&mut cat, 400.0, 0.5) };
        cat.update(&end, DT);
        assert_eq!(cat.mood, Mood::Land);
        assert!((lasts(&mut cat, end) - 0.3).abs() < 0.05);
        assert_eq!(cat.mood, Mood::Stand);
        assert!((dist(&cat, end.x, end.y) - STOP).abs() < 2.0, "{}", dist(&cat, end.x, end.y));
    }

    /// Kucing yang drag berikutnya adalah versi ke-`skip`.
    fn dragged_before(skip: usize) -> Cat {
        let mut cat = resting();
        for _ in 0..skip {
            let end = drag(&mut cat, 400.0, 0.3);
            run(&mut cat, Input { held: false, ..end }, 1.0);
            (cat.x, cat.y) = (0.0, 0.0);
            run(&mut cat, NEAR, 0.5);
        }
        cat
    }

    #[test]
    fn the_three_ways_to_hold_take_turns() {
        use poses::*;
        let seen: Vec<_> = (0..6)
            .map(|skip| {
                let mut cat = dragged_before(skip);
                drag(&mut cat, 400.0, 0.3);
                match (cat.view().index, cat.view().overlay) {
                    (index, None) if (HANG + 2 * SWINGS..FOLDER).contains(&index) => "gelantungan",
                    (index, Some(FOLDER)) if index < SIT => "gigit",
                    (index, None) if (HANG..HANG + 2 * SWINGS).contains(&index) => "gigit sambil gelantungan",
                    other => panic!("drag ke-{skip} menampilkan {other:?}"),
                }
            })
            .collect();
        assert_eq!(seen, ["gelantungan", "gigit", "gigit sambil gelantungan"].repeat(2));
    }

    #[test]
    fn a_carried_item_stays_at_the_pointer_while_the_cat_runs() {
        use poses::*;
        for (start, flip) in [(0.0, false), (140.0, true)] {
            let mut cat = dragged_before(1);
            cat.x = start;
            let mut end = drag(&mut cat, if flip { -600.0 } else { 600.0 }, 0.5);
            assert_eq!((cat.mood, cat.view().flip), (Mood::Drag, flip));
            let side = if flip { -1.0 } else { 1.0 };
            let bite = (cat.x + side * (BITE.0 as f32 - ANCHOR.0), cat.y + BITE.1 as f32 - ANCHOR.1);
            assert!((bite.0 - end.x).hypot(bite.1 - end.y) < 1.0, "{bite:?}, pointer {}", end.x);
            let mut steps = std::collections::BTreeSet::new();
            for _ in 0..60 {
                end.y += 600.0 * DT;
                cat.update(&end, DT);
                steps.insert(cat.view().index - 3 * PER_DIR);
            }
            assert_eq!(steps, (RUN..WALK).collect());
            run(&mut cat, end, 1.0);
            assert_eq!((cat.view().index, cat.view().overlay), (3 * PER_DIR, Some(FOLDER)));
        }
    }

    #[test]
    fn a_running_cat_turns_when_dragged_back_but_not_when_the_hand_shakes() {
        let mut cat = dragged_before(1);
        let mut end = drag(&mut cat, 600.0, 0.5);
        for tick in 0..60 {
            end.x += if tick / 5 % 2 == 0 { -2.0 } else { 2.0 };
            cat.update(&end, DT);
            assert!(!cat.view().flip);
        }
        let mut before = cat.x;
        for _ in 0..30 {
            end.x -= 600.0 * DT;
            cat.update(&end, DT);
            assert!((cat.x - before).abs() < 50.0, "loncat {}", cat.x - before);
            before = cat.x;
        }
        assert!(cat.view().flip);
    }

    #[test]
    fn letting_go_of_a_carried_item_leaves_the_cat_standing_there() {
        let mut cat = dragged_before(1);
        let end = Input { held: false, ..drag(&mut cat, 600.0, 0.5) };
        let at = (cat.x, cat.y);
        cat.update(&end, DT);
        assert_eq!((cat.mood, cat.view().overlay, (cat.x, cat.y)), (Mood::Stand, None, at));
    }

    #[test]
    fn nothing_interrupts_a_drag_and_shaking_it_is_not_dizzy() {
        let mut cat = resting();
        let mut end = drag(&mut cat, 400.0, 0.3);
        for tick in 0..120 {
            end.x += if tick / 10 % 2 == 0 { 20.0 } else { -20.0 };
            cat.update(&Input { wheel: true, volume: tick < 30, ..end }, DT);
            assert_eq!(cat.mood, Mood::Drag);
        }
        run(&mut cat, end, 1.0);
        end.held = false;
        cat.update(&end, DT);
        lasts(&mut cat, end);
        assert_eq!(cat.mood, Mood::Stand);
    }

    // Tingkah sekali jalan

    const ACTS: [(Mood, f32); 7] = [
        (Mood::Shock, 5.0),
        (Mood::Greet, 3.6),
        (Mood::Sulk, 7.2),
        (Mood::Eat, 4.8),
        (Mood::Smug, 4.8),
        (Mood::Goofy, 4.8),
        (Mood::Huh, 6.0),
    ];
    const BACK: Input = Input { away: 300.0, ..NEAR };
    const FAR: Input = Input { x: 900.0, ..NEAR };
    const LOW: Input = Input { low: true, ..NEAR };
    const CHARGING: Input = Input { plugged: true, ..LOW };
    const TYPING: Input = Input { typed: true, ..NEAR };
    const BANG: Input = Input { sound: 0.5, ..NEAR };
    const CLICK: Input = Input { left: true, ..NEAR };
    /// Klik di badannya.
    const POKE: Input = Input { x: 40.0, ..CLICK };

    fn poke(cat: &mut Cat, times: u32, input: Input) {
        for _ in 0..times {
            cat.update(&input, DT);
            run(cat, Input { left: false, ..input }, 0.4);
        }
    }

    /// Goyang sampai pusing, lalu tunggu sampai pusingnya selesai.
    fn recovered() -> Cat {
        let mut cat = resting();
        swing(&mut cat, 70.0, 150.0, 8.0, 1.2);
        assert_eq!(cat.mood, Mood::Dizzy);
        lasts(&mut cat, NEAR);
        cat
    }

    /// Kucing yang baru saja menerkam sampai ke pointer di (300, 0).
    fn pounced(seed: u32) -> Option<Cat> {
        let mut cat = provoke(seed, 4.0, 300.0, 0.0);
        (cat.mood == Mood::Pounce).then(|| {
            lasts(&mut cat, at(300.0, 0.0));
            cat
        })
    }

    /// Kucing yang baru mulai bertingkah karena kejadian aslinya, dan tempat pointernya.
    fn acting(mood: Mood) -> (Cat, Input) {
        let (mut cat, mut input) = (resting(), NEAR);
        match mood {
            Mood::Shock => {
                run(&mut cat, NEAR, 31.0);
                cat.update(&BANG, DT);
            }
            Mood::Greet => cat.update(&BACK, DT),
            Mood::Sulk => cat = recovered(),
            Mood::Eat => {
                cat.update(&LOW, DT);
                cat.update(&CHARGING, DT);
            }
            Mood::Smug => {
                cat = (1..=300).filter_map(pounced).find(|cat| cat.mood == Mood::Smug).expect("tidak pernah nyehehe");
                input = at(300.0, 0.0);
            }
            Mood::Goofy => {
                run(&mut cat, SONG, 26.1);
                run(&mut cat, NEAR, 2.0);
            }
            Mood::Huh => {
                run(&mut cat, TYPING, 21.0);
                run(&mut cat, NEAR, 2.0);
            }
            _ => unreachable!(),
        }
        assert_eq!(cat.mood, mood);
        (cat, input)
    }

    #[test]
    fn every_act_plays_once_for_its_own_time() {
        for (mood, secs) in ACTS {
            let (mut cat, input) = acting(mood);
            assert!(cat.acting() && cat.busy() == (mood == Mood::Shock), "{mood:?}");
            let time = lasts(&mut cat, input);
            assert!((time - secs).abs() < 0.05, "{mood:?} {time}");
            assert_eq!(cat.mood, Mood::Stand, "setelah {mood:?}");
            assert!(!cat.acting() && !cat.busy());
        }
    }

    #[test]
    fn greets_when_the_app_opens_and_after_five_minutes_away() {
        let mut cat = resting();
        cat.greet();
        cat.update(&NEAR, DT);
        assert_eq!(cat.mood, Mood::Greet);
        assert!((lasts(&mut cat, NEAR) - 3.6).abs() < 0.05);

        cat.update(&Input { away: 299.0, ..NEAR }, DT);
        assert_eq!(cat.mood, Mood::Stand);
        cat.update(&BACK, DT);
        assert_eq!(cat.mood, Mood::Greet);
    }

    #[test]
    fn a_far_pointer_comes_first_and_the_greeting_follows() {
        let mut cat = resting();
        cat.update(&Input { away: 300.0, ..FAR }, DT);
        assert_eq!(cat.mood, Mood::Run);
        lasts(&mut cat, FAR);
        assert_eq!(cat.mood, Mood::Greet);
        assert!((dist(&cat, 900.0, 0.0) - STOP).abs() < 1.0);
    }

    /// Lari terus `secs` detik setelah kembali, lalu pointernya berhenti dan kucingnya sampai.
    fn after_running(secs: f32) -> Mood {
        let mut cat = resting();
        let mut input = Input { away: 300.0, ..FAR };
        for _ in 0..(secs / DT) as u32 {
            cat.update(&input, DT);
            assert_eq!(cat.mood, Mood::Run);
            input.x += 1000.0 * DT;
            input.away = 0.0;
        }
        lasts(&mut cat, input);
        cat.mood
    }

    #[test]
    fn a_wish_is_dropped_after_ten_seconds() {
        assert_eq!(after_running(9.0), Mood::Greet);
        assert_eq!(after_running(10.1), Mood::Stand);
    }

    #[test]
    fn the_higher_wish_wins_and_an_expired_one_makes_room() {
        // Baterai dicas dan user kembali selagi kucing menggulung, dalam dua urutan.
        for wishes in [[CHARGING, BACK], [BACK, CHARGING]] {
            let mut cat = resting();
            cat.update(&LOW, DT);
            for input in wishes {
                cat.update(&Input { wheel: true, low: true, ..input }, DT);
            }
            assert_eq!(cat.mood, Mood::Roll);
            lasts(&mut cat, CHARGING);
            assert_eq!(cat.mood, Mood::Greet);
            lasts(&mut cat, CHARGING);
            assert_eq!(cat.mood, Mood::Stand, "yang menunggu cuma satu");
        }
        let mut cat = resting();
        let rolling = Input { wheel: true, ..LOW };
        cat.update(&Input { away: 300.0, ..rolling }, DT);
        run(&mut cat, rolling, 10.1);
        cat.update(&Input { plugged: true, ..rolling }, DT);
        lasts(&mut cat, CHARGING);
        assert_eq!(cat.mood, Mood::Eat);
    }

    #[test]
    fn returning_or_charging_wakes_the_cat_first() {
        for (before, wakes, mood) in [(NEAR, BACK, Mood::Greet), (LOW, CHARGING, Mood::Eat)] {
            let mut cat = resting();
            run(&mut cat, before, 61.0);
            assert_eq!(cat.mood, Mood::Sleep);
            cat.update(&wakes, DT);
            assert_eq!(cat.mood, Mood::Stretch);
            let after = Input { away: 0.0, ..wakes };
            assert!((lasts(&mut cat, after) - 1.4).abs() < 0.05);
            assert_eq!(cat.mood, mood);
        }
    }

    #[test]
    fn every_act_stops_when_the_pointer_runs_away() {
        for (mood, _) in ACTS {
            let (mut cat, input) = acting(mood);
            run(&mut cat, input, 1.25);
            assert_eq!(cat.mood, mood);
            // Ke atas, karena ke samping bisa jadi terkaman.
            let up = at(input.x, -900.0);
            cat.update(&up, DT);
            assert_eq!(cat.mood, Mood::Run, "{mood:?}");
            for _ in 0..600 {
                cat.update(&up, DT);
                assert_ne!(cat.mood, mood, "diulang");
            }
        }
    }

    #[test]
    fn the_first_part_of_the_flight_is_not_interrupted_by_the_pointer() {
        let (mut cat, _) = acting(Mood::Shock);
        run(&mut cat, FAR, 1.15);
        assert_eq!((cat.mood, cat.x), (Mood::Shock, 0.0));
        run(&mut cat, FAR, 0.1);
        assert!(matches!(cat.mood, Mood::Run | Mood::Pounce), "{:?}", cat.mood);
    }

    #[test]
    fn a_loud_sound_cuts_the_other_acts_short() {
        let mut cat = resting();
        run(&mut cat, NEAR, 31.0);
        cat.update(&BACK, DT);
        run(&mut cat, NEAR, 1.0);
        assert_eq!(cat.mood, Mood::Greet);
        cat.update(&BANG, DT);
        assert_eq!(cat.mood, Mood::Shock);
        lasts(&mut cat, NEAR);
        assert_eq!(cat.mood, Mood::Stand);
        // Juga sisa kaget karena klik.
        let mut cat = resting();
        run(&mut cat, NEAR, 61.0);
        cat.update(&CLICK, DT);
        run(&mut cat, NEAR, 2.0);
        cat.update(&BANG, DT);
        assert!((lasts(&mut cat, NEAR) - 5.0).abs() < 0.05);
    }

    #[test]
    fn an_interrupted_act_is_over() {
        for (mood, _) in ACTS {
            for (volume, by) in [(true, Mood::Meow), (false, Mood::Roll)] {
                let (mut cat, input) = acting(mood);
                cat.update(&Input { volume, wheel: !volume, ..input }, DT);
                assert_eq!(cat.mood, by, "{mood:?}");
                lasts(&mut cat, input);
                assert_eq!(cat.mood, Mood::Stand, "{mood:?}");
            }
        }
        let (mut cat, _) = acting(Mood::Greet);
        let end = drag(&mut cat, 400.0, 0.3);
        assert_eq!(cat.mood, Mood::Drag);
        run(&mut cat, Input { held: false, ..end }, 0.5);
        assert_eq!(cat.mood, Mood::Stand);
    }

    #[test]
    fn acts_come_before_everything_else_a_standing_cat_does() {
        let mut cat = resting();
        let busy = Input { cpu: 1.0, waiting: true, typed: true, sound: 0.2, ..NEAR };
        run(&mut cat, busy, 15.0);
        assert_eq!(cat.mood, Mood::Hot);
        cat.update(&Input { away: 300.0, ..busy }, DT);
        assert_eq!(cat.mood, Mood::Greet);
        assert!((lasts(&mut cat, busy) - 3.6).abs() < 0.05);
        assert_eq!(cat.mood, Mood::Hot);
    }

    #[test]
    fn clicks_do_not_cut_an_act_short() {
        for (mood, secs) in ACTS {
            let (mut cat, input) = acting(mood);
            run(&mut cat, input, 1.0);
            let time = 1.0 + lasts(&mut cat, Input { left: true, ..input });
            assert!((time - secs).abs() < 0.05, "{mood:?} {time}");
        }
    }

    #[test]
    fn a_click_during_an_act_is_not_answered_afterwards() {
        let (mut cat, _) = acting(Mood::Greet);
        run(&mut cat, NEAR, 3.5);
        cat.update(&CLICK, DT);
        assert_eq!(cat.mood, Mood::Greet);
        lasts(&mut cat, NEAR);
        assert_eq!(cat.mood, Mood::Stand);
        // Klik yang justru memulai tingkahnya, lalu pointernya langsung pergi dan sampai.
        let mut cat = resting();
        cat.update(&Input { away: 300.0, ..CLICK }, DT);
        assert_eq!(cat.mood, Mood::Greet);
        cat.update(&at(95.0, 0.0), DT);
        assert_eq!(cat.mood, Mood::Run);
        lasts(&mut cat, at(95.0, 0.0));
        assert_eq!(cat.mood, Mood::Stand);
    }

    #[test]
    fn a_dizzy_cat_sulks_until_petted() {
        let mut cat = recovered();
        assert_eq!(cat.mood, Mood::Sulk);
        assert!((lasts(&mut cat, NEAR) - 7.2).abs() < 0.05);

        let mut cat = recovered();
        run(&mut cat, NEAR, 1.0);
        assert!(swing(&mut cat, 10.0, 40.0, 3.0, 2.0).contains(&Mood::Pet));
        lasts(&mut cat, NEAR);
        assert_eq!(cat.mood, Mood::Stand);
    }

    #[test]
    fn petting_also_drops_a_sulk_that_is_still_waiting() {
        // Digosok selagi pusing, jadi pusingnya selesai waktu dia sedang dielus.
        let mut cat = resting();
        swing(&mut cat, 70.0, 150.0, 8.0, 1.2);
        assert_eq!(cat.mood, Mood::Dizzy);
        let moods = swing(&mut cat, 10.0, 40.0, 3.0, 4.0);
        assert!(moods.contains(&Mood::Pet) && !moods.contains(&Mood::Sulk));
        lasts(&mut cat, NEAR);
        assert_eq!(cat.mood, Mood::Stand);
    }

    #[test]
    fn five_clicks_on_the_body_make_it_sulk() {
        let sulks = |times, input| {
            let mut cat = resting();
            poke(&mut cat, times, input);
            cat.mood == Mood::Sulk
        };
        assert!(sulks(5, POKE));
        assert!(!sulks(4, POKE));
        assert!(!sulks(5, CLICK), "dari 70 px");
        let mut cat = resting();
        for _ in 0..8 {
            cat.update(&POKE, DT);
            run(&mut cat, at(40.0, 0.0), 0.8);
            assert_ne!(cat.mood, Mood::Sulk, "terlalu jarang");
        }
    }

    #[test]
    fn clicks_that_made_it_sulk_or_came_during_it_do_not_count_again() {
        let sulking = || {
            let mut cat = resting();
            poke(&mut cat, 5, POKE);
            assert_eq!(cat.mood, Mood::Sulk);
            cat
        };
        let clicked_again = |cat: &mut Cat| {
            let body = Input { x: cat.x + 40.0, y: cat.y, ..CLICK };
            for i in 1..5 {
                poke(cat, 1, body);
                assert_ne!(cat.mood, Mood::Sulk, "klik ke-{i}");
            }
            poke(cat, 1, body);
            assert_eq!(cat.mood, Mood::Sulk);
        };
        let mut cat = sulking();
        while cat.mood == Mood::Sulk {
            poke(&mut cat, 1, POKE);
        }
        clicked_again(&mut cat);
        // Ngambeknya terpotong, jadi lima klik yang tadi masih baru.
        let mut cat = sulking();
        run(&mut cat, FAR, 0.1);
        assert_eq!(cat.mood, Mood::Run);
        clicked_again(&mut cat);
    }

    #[test]
    fn eats_only_when_plugged_in_while_low() {
        let mut cat = resting();
        run(&mut cat, LOW, 1.0);
        assert_eq!(cat.mood, Mood::Stand);
        cat.update(&CHARGING, DT);
        assert_eq!(cat.mood, Mood::Eat);
        assert!((lasts(&mut cat, CHARGING) - 4.8).abs() < 0.05);

        let mut cat = resting();
        run(&mut cat, NEAR, 1.0);
        cat.update(&Input { plugged: true, ..NEAR }, DT);
        assert_eq!(cat.mood, Mood::Stand, "tidak lapar");
        let mut cat = resting();
        cat.update(&CHARGING, DT);
        assert_eq!(cat.mood, Mood::Stand, "sudah dicas sejak awal");
    }

    #[test]
    fn gloats_after_some_successful_pounces() {
        let cats: Vec<_> = (1..).filter_map(pounced).take(60).collect();
        let smug = cats.iter().filter(|cat| cat.mood == Mood::Smug).count();
        assert!((10..=30).contains(&smug), "{smug} dari 60");
        // Lompatannya paling jauh 300 px, jadi pointer sejauh ini tidak kena.
        for seed in 1..=300 {
            let mut cat = provoke(seed, 4.0, 900.0, 0.0);
            if cat.mood == Mood::Pounce {
                lasts(&mut cat, FAR);
                lasts(&mut cat, FAR);
                assert_eq!(cat.mood, Mood::Stand);
            }
        }
    }

    #[test]
    fn sticks_its_tongue_out_after_a_long_dance() {
        let after = |secs: f32, end: Input| {
            let mut cat = resting();
            run(&mut cat, SONG, 5.0 + secs);
            run(&mut cat, end, 2.1);
            cat.mood
        };
        assert_eq!(after(21.0, NEAR), Mood::Goofy);
        assert_eq!(after(10.0, NEAR), Mood::Stand);
        assert_eq!(after(21.0, SONG), Mood::Dance);
        // Lagunya panjang, tapi yang dilakukan kucing ikut ngetik.
        let mut cat = resting();
        run(&mut cat, Input { sound: 0.2, ..TYPING }, 30.0);
        run(&mut cat, TYPING, 2.1);
        assert_eq!(cat.mood, Mood::Type);
        // Dua joget pendek tidak dijumlahkan.
        let mut cat = resting();
        for _ in 0..2 {
            run(&mut cat, SONG, 17.0);
            run(&mut cat, NEAR, 5.0);
            assert!(cat.mood != Mood::Goofy);
        }
    }

    #[test]
    fn a_song_it_may_no_longer_hear_has_not_ended() {
        let mut cat = resting();
        run(&mut cat, SONG, 27.0);
        assert_eq!(cat.mood, Mood::Dance);
        cat.restart_hush();
        assert!(stays_calm(&mut cat, NEAR));
    }

    #[test]
    fn wonders_when_long_typing_stops() {
        let mut cat = resting();
        run(&mut cat, TYPING, 21.0);
        run(&mut cat, NEAR, 1.9);
        assert_eq!(cat.mood, Mood::Type);
        run(&mut cat, NEAR, 0.2);
        assert_eq!(cat.mood, Mood::Huh);
        assert!((lasts(&mut cat, NEAR) - 5.9).abs() < 0.1);

        let again = |cat: &mut Cat| {
            run(cat, TYPING, 21.0);
            run(cat, NEAR, 2.1);
            cat.mood
        };
        run(&mut cat, NEAR, 200.0);
        assert_eq!(again(&mut cat), Mood::Stand, "belum 5 menit");
        run(&mut cat, NEAR, 100.0);
        assert_eq!(again(&mut cat), Mood::Huh);

        let mut cat = resting();
        run(&mut cat, TYPING, 10.0);
        run(&mut cat, NEAR, 2.1);
        assert_eq!(cat.mood, Mood::Stand, "ngetiknya sebentar");
        for mouse in [at(75.0, 0.0), CLICK, Input { wheel: true, ..NEAR }] {
            let mut cat = resting();
            run(&mut cat, TYPING, 21.0);
            cat.update(&mouse, DT);
            for _ in 0..600 {
                cat.update(&Input { left: false, wheel: false, ..mouse }, DT);
                assert_ne!(cat.mood, Mood::Huh);
            }
        }
    }

    #[test]
    fn a_sudden_loud_sound_sends_it_flying() {
        let after = |quiet: f32, soft: f32| {
            let mut cat = resting();
            run(&mut cat, SONG, 0.1);
            run(&mut cat, NEAR, quiet);
            run(&mut cat, SONG, soft);
            cat.update(&BANG, DT);
            cat.mood
        };
        assert_eq!(after(31.0, 0.0), Mood::Shock);
        assert_eq!(after(31.0, 0.2), Mood::Shock);
        assert_ne!(after(31.0, 1.0), Mood::Shock, "pelan dulu");
        assert_ne!(after(10.0, 0.0), Mood::Shock, "belum hening");
        let mut cat = resting();
        run(&mut cat, NEAR, 29.0);
        run(&mut cat, BANG, 2.0);
        assert_ne!(cat.mood, Mood::Shock, "aplikasi baru dibuka");

        let (mut cat, _) = acting(Mood::Shock);
        run(&mut cat, NEAR, 60.0);
        run(&mut cat, BANG, 0.1);
        assert_ne!(cat.mood, Mood::Shock, "belum 2 menit");
        run(&mut cat, NEAR, 61.0);
        cat.update(&BANG, DT);
        assert_eq!(cat.mood, Mood::Shock);
    }

    #[test]
    fn a_loud_sound_is_dropped_when_something_more_important_is_showing() {
        let mut cat = resting();
        run(&mut cat, NEAR, 30.8);
        cat.update(&Input { wheel: true, ..NEAR }, DT);
        run(&mut cat, NEAR, 0.3);
        for _ in 0..60 {
            cat.update(&BANG, DT);
            assert_ne!(cat.mood, Mood::Shock);
        }
        // Yang tidak tampil tidak menghabiskan jatah 2 menitnya.
        run(&mut cat, NEAR, 31.0);
        cat.update(&BANG, DT);
        assert_eq!(cat.mood, Mood::Shock);
    }

    /// Tidak bertingkah sama sekali selama 15 detik.
    fn stays_calm(cat: &mut Cat, input: Input) -> bool {
        (0..(15.0 / DT) as u32).all(|_| {
            cat.update(&input, DT);
            !cat.acting()
        })
    }

    #[test]
    fn a_hidden_cat_does_not_finish_its_act_later() {
        for (mood, _) in ACTS {
            let (mut cat, input) = acting(mood);
            cat.forget();
            cat.update(&input, DT);
            assert_eq!(cat.mood, Mood::Stand);
            assert!(stays_calm(&mut cat, input), "{mood:?}");
        }
    }

    #[test]
    fn a_hidden_cat_forgets_what_would_have_caused_an_act() {
        let hour_ago: [(&str, fn(&mut Cat)); 4] = [
            ("sapaan yang menunggu", |cat| cat.update(&Input { away: 300.0, ..FAR }, DT)),
            ("pusing", |cat| drop(swing(cat, 70.0, 150.0, 8.0, 1.2))),
            ("joget", |cat| run(cat, SONG, 27.0)),
            ("ngetik", |cat| run(cat, TYPING, 21.0)),
        ];
        for (name, happened) in hour_ago {
            let mut cat = resting();
            happened(&mut cat);
            cat.forget();
            let input = at(cat.x + 70.0, cat.y);
            assert!(stays_calm(&mut cat, input), "{name}");
        }
    }

    #[test]
    fn locking_the_screen_during_a_greeting_does_not_spoil_the_next_one() {
        let (mut cat, _) = acting(Mood::Greet);
        run(&mut cat, NEAR, 2.0);
        cat.forget();
        cat.update(&BACK, DT);
        assert_eq!(cat.mood, Mood::Greet);
        assert!((lasts(&mut cat, NEAR) - 3.6).abs() < 0.05);
    }

    #[test]
    fn a_cat_that_was_never_shown_still_greets() {
        let mut cat = resting();
        cat.greet();
        cat.forget();
        cat.update(&NEAR, DT);
        assert_eq!(cat.mood, Mood::Greet);
    }

    #[test]
    fn a_cat_that_slept_behind_the_lock_screen_still_wakes_up_first() {
        let mut cat = resting();
        run(&mut cat, NEAR, 61.0);
        cat.forget();
        cat.update(&BACK, DT);
        assert_eq!(cat.mood, Mood::Stretch);
        lasts(&mut cat, NEAR);
        assert_eq!(cat.mood, Mood::Greet);
    }

    #[test]
    fn only_silence_it_really_heard_counts_as_a_hush() {
        for deaf in [Cat::forget, Cat::restart_hush] {
            let mut cat = resting();
            run(&mut cat, NEAR, 40.0);
            deaf(&mut cat);
            run(&mut cat, BANG, 0.5);
            assert_ne!(cat.mood, Mood::Shock);
            run(&mut cat, NEAR, 29.0);
            run(&mut cat, BANG, 0.5);
            assert_ne!(cat.mood, Mood::Shock);
            run(&mut cat, NEAR, 31.0);
            cat.update(&BANG, DT);
            assert_eq!(cat.mood, Mood::Shock);
        }
    }

    #[test]
    fn restarting_the_hush_leaves_acts_and_wishes_alone() {
        let (mut cat, _) = acting(Mood::Greet);
        cat.restart_hush();
        assert!((lasts(&mut cat, NEAR) - 3.6).abs() < 0.05);
        cat.update(&Input { away: 300.0, wheel: true, ..NEAR }, DT);
        cat.restart_hush();
        lasts(&mut cat, NEAR);
        assert_eq!(cat.mood, Mood::Greet);
    }

    #[test]
    fn acts_are_never_mirrored_and_use_all_their_pictures() {
        use poses::*;
        let pictures = [SHOCK..CURIOUS, GREET..SULK, SULK..HUNGRY, EAT..SMUG, SMUG..GOOFY, GOOFY..HUH, HUH..BEG];
        for ((mood, _), pictures) in ACTS.into_iter().zip(pictures) {
            let (mut cat, input) = acting(mood);
            // Pointer pindah ke kiri, jadi kucing yang berdiri di sini akan dicermin.
            let left = at(2.0 * cat.x - input.x, 0.0);
            let mut seen = Vec::new();
            while cat.mood == mood {
                let view = cat.view();
                assert!(!view.flip && view.overlay.is_none(), "{mood:?}");
                seen.push(view.index);
                cat.update(&left, DT);
            }
            run(&mut cat, left, 0.5);
            assert!(cat.view().flip);
            seen.dedup();
            assert_eq!(seen, pictures.collect::<Vec<_>>(), "{mood:?}");
        }
    }

    // Tingkah selagi duduk

    const SITTING: [(Mood, f32); 5] =
        [(Mood::Beg, 6.0), (Mood::Hungry, 4.8), (Mood::Close, 5.4), (Mood::Tail, 7.2), (Mood::Wink, 1.8)];
    const WATCHED: Input = Input { closeups: true, ..NEAR };

    /// Jalan `secs` detik dengan langkah 0,1 detik. Hasilnya tingkah yang baru mulai dan kapan.
    fn starts(cat: &mut Cat, input: Input, secs: f32) -> Vec<(Mood, f64)> {
        let mut seen = Vec::new();
        for _ in 0..(secs * 10.0).round() as u32 {
            let before = cat.mood;
            cat.update(&input, 0.1);
            if cat.mood != before {
                seen.push((cat.mood, cat.now));
            }
        }
        seen
    }

    fn times(seen: &[(Mood, f64)], mood: Mood) -> Vec<f64> {
        seen.iter().filter(|(m, _)| *m == mood).map(|(_, at)| *at).collect()
    }

    /// Satu klik, jadi duduknya mulai dari awal, lalu jalan `secs` detik.
    fn sit_again(cat: &mut Cat, input: Input, secs: f32) -> Vec<(Mood, f64)> {
        cat.update(&Input { left: true, ..input }, 0.1);
        starts(cat, input, secs)
    }

    /// Kucing duduk yang baru mulai `mood`, dan input yang membuatnya begitu.
    fn during(mood: Mood) -> (Cat, Input) {
        let mut cat = resting();
        let input = match mood {
            Mood::Hungry => LOW,
            Mood::Close => WATCHED,
            _ => NEAR,
        };
        run(&mut cat, NEAR, 3.1);
        match mood {
            Mood::Beg => cat.begged = f64::NEG_INFINITY,
            Mood::Close => cat.close_due = true,
            Mood::Tail => cat.next[0] = cat.now,
            Mood::Wink => cat.next[1] = cat.now,
            _ => {}
        }
        cat.update(&input, DT);
        assert_eq!(cat.mood, mood);
        (cat, input)
    }

    #[test]
    fn begs_after_half_an_hour_without_petting() {
        let mut cat = resting();
        assert!(times(&starts(&mut cat, NEAR, 1780.0), Mood::Beg).is_empty());
        let seen = sit_again(&mut cat, NEAR, 18.8);
        assert!(times(&seen, Mood::Beg).is_empty() && sitting(cat.mood), "1799 detik");
        let seen = starts(&mut cat, NEAR, 2.0);
        assert!((times(&seen, Mood::Beg)[0] - 1800.0).abs() < 0.2);
        // Diulang setengah jam kemudian.
        assert!(times(&starts(&mut cat, NEAR, 1770.0), Mood::Beg).is_empty());
        assert_eq!(times(&sit_again(&mut cat, NEAR, 40.0), Mood::Beg).len(), 1);

        // Dielus mengulang hitungan.
        let mut cat = resting();
        starts(&mut cat, NEAR, 1000.0);
        assert!(swing(&mut cat, 10.0, 40.0, 3.0, 3.0).contains(&Mood::Pet));
        let petted = cat.now;
        assert!(times(&starts(&mut cat, NEAR, 1700.0), Mood::Beg).is_empty());
        let mut seen = Vec::new();
        for _ in 0..5 {
            seen.extend(sit_again(&mut cat, NEAR, 40.0));
        }
        let begged = times(&seen, Mood::Beg);
        assert!(begged.len() == 1 && begged[0] - petted >= 1798.0, "{begged:?}");
    }

    #[test]
    fn a_low_battery_makes_it_hungry_every_two_minutes() {
        let mut cat = resting();
        run(&mut cat, LOW, 3.1);
        assert_eq!(cat.mood, Mood::Hungry);
        assert!((lasts(&mut cat, LOW) - 4.7).abs() < 0.05);
        let mut hungry = vec![3.0];
        for _ in 0..20 {
            hungry.extend(times(&sit_again(&mut cat, LOW, 30.0), Mood::Hungry));
        }
        assert!(hungry.len() >= 4, "{hungry:?}");
        assert!(hungry.windows(2).all(|w| (119.9..155.0).contains(&(w[1] - w[0]))), "{hungry:?}");

        let mut cat = resting();
        for _ in 0..10 {
            let seen = sit_again(&mut cat, CHARGING, 30.0);
            assert!(times(&seen, Mood::Hungry).is_empty());
        }
        // Dicas selagi lapar, langsung makan.
        let (mut cat, _) = during(Mood::Hungry);
        cat.update(&CHARGING, DT);
        assert_eq!(cat.mood, Mood::Eat);
    }

    #[test]
    fn comes_close_at_most_once_per_rest() {
        let (mut cat, mut total) = (resting(), 0);
        for _ in 0..60 {
            let from = cat.now;
            let close = times(&sit_again(&mut cat, WATCHED, 660.0), Mood::Close);
            assert!(close.len() <= 1, "{close:?}");
            assert!(close.iter().all(|at| at - from >= 20.0), "{close:?}");
            total += close.len();
        }
        assert!((10..=30).contains(&total), "{total} dari 60");
    }

    #[test]
    fn comes_close_at_most_every_ten_minutes() {
        let (mut cat, mut close) = (resting(), Vec::new());
        for _ in 0..200 {
            close.extend(times(&sit_again(&mut cat, WATCHED, 40.0), Mood::Close));
        }
        assert!(close.len() >= 5, "{close:?}");
        assert!(close.windows(2).all(|w| w[1] - w[0] >= 600.0), "{close:?}");
    }

    #[test]
    fn counts_its_20_seconds_from_the_last_input_of_any_kind() {
        // Gerakan kecil dan satu ketikan tidak mengulang duduknya, tapi mengulang hitungan 20 detik.
        for poke in [at(71.0, 0.0), Input { typed: true, ..NEAR }] {
            let mut tried = 0;
            for seed in 1..=60 {
                let mut cat = Cat::new(0.0, 0.0, seed);
                run(&mut cat, WATCHED, 15.0);
                let still = Input { closeups: true, typed: false, ..poke };
                cat.update(&Input { closeups: true, ..poke }, DT);
                let seen = starts(&mut cat, still, 45.0);
                if let Some(at) = times(&seen, Mood::Close).first() {
                    assert!(*at >= 34.9, "{at}");
                    tried += 1;
                }
            }
            assert!(tried > 5, "{tried}");
        }
    }

    #[test]
    fn any_input_ends_the_closeup_at_once() {
        let inputs = [
            at(71.0, 0.0),
            CLICK,
            Input { right: true, ..NEAR },
            Input { wheel: true, ..NEAR },
            Input { typed: true, ..NEAR },
            Input { volume: true, ..NEAR },
            Input { held: true, ..NEAR },
            // Tombol tengah dan semacamnya cuma ketahuan dari jam input Windows.
            Input { away: 25.0, ..NEAR },
        ];
        for (i, input) in inputs.into_iter().enumerate() {
            let (mut cat, _) = during(Mood::Close);
            run(&mut cat, WATCHED, 1.0);
            assert_eq!(cat.mood, Mood::Close);
            cat.update(&Input { closeups: true, ..input }, DT);
            assert_ne!(cat.mood, Mood::Close, "input {i}");
            assert!(times(&starts(&mut cat, WATCHED, 60.0), Mood::Close).is_empty(), "input {i}");
        }
    }

    #[test]
    fn closeups_can_be_turned_off() {
        let mut cat = resting();
        for _ in 0..60 {
            assert!(times(&sit_again(&mut cat, NEAR, 660.0), Mood::Close).is_empty());
        }
        let (mut cat, _) = during(Mood::Close);
        cat.update(&NEAR, DT);
        assert_ne!(cat.mood, Mood::Close);
    }

    #[test]
    fn a_lost_draw_is_not_repeated_after_an_input_in_the_same_rest() {
        let (mut lost, moved) = (0, Input { closeups: true, ..at(71.0, 0.0) });
        for seed in 1..=60 {
            let mut cat = Cat::new(0.0, 0.0, seed);
            if times(&starts(&mut cat, WATCHED, 23.0), Mood::Close).is_empty() && !cat.close_due {
                lost += 1;
                // Gerakan kecil tidak mengulang duduknya. Detik 43 sudah 20 detik lagi tanpa input.
                assert!(times(&starts(&mut cat, moved, 30.0), Mood::Close).is_empty(), "undian {seed}");
            }
        }
        assert!(lost > 20, "{lost}");
    }

    #[test]
    fn hiding_restarts_the_20_seconds() {
        let mut close = Vec::new();
        for seed in 1..=60 {
            let mut cat = Cat::new(0.0, 0.0, seed);
            starts(&mut cat, WATCHED, 15.0);
            // Tanpa tingkah, duduknya tidak mulai lagi, jadi yang diuji cuma hitungannya.
            cat.mood = Mood::Sit;
            cat.forget();
            assert_eq!(cat.mood, Mood::Sit);
            close.extend(times(&starts(&mut cat, WATCHED, 45.0), Mood::Close));
        }
        assert!(close.len() > 5 && close.iter().all(|at| *at >= 34.9), "{close:?}");
    }

    #[test]
    fn hiding_drops_a_draw_that_was_won() {
        // Mandi tidak diakhiri `forget`, jadi duduknya masih yang sama.
        let mut cat = busy_when_the_draw_wins(2);
        assert_eq!(cat.mood, Mood::Groom);
        cat.forget();
        assert_eq!(cat.mood, Mood::Groom);
        assert!(times(&starts(&mut cat, WATCHED, 60.0), Mood::Close).is_empty());
    }

    /// Duduk 20 detik dengan `ANTICS` nomor `antic` mulai tepat sebelumnya, di kucing yang undiannya menang.
    fn busy_when_the_draw_wins(antic: usize) -> Cat {
        (1..100)
            .find_map(|seed| {
                let mut cat = Cat::new(0.0, 0.0, seed);
                run(&mut cat, WATCHED, 18.0);
                (cat.next, cat.mood) = ([f64::INFINITY; 5], Mood::Sit);
                cat.next[antic] = cat.now;
                run(&mut cat, WATCHED, 2.5);
                (cat.mood == ANTICS[antic].0 && cat.close_due).then_some(cat)
            })
            .expect("undiannya tidak pernah menang")
    }

    #[test]
    fn a_draw_won_during_another_act_waits_for_it() {
        let mut cat = busy_when_the_draw_wins(0);
        lasts(&mut cat, WATCHED);
        assert_eq!(cat.mood, Mood::Close);
        // Ada input selagi menunggu, batal.
        let mut cat = busy_when_the_draw_wins(0);
        cat.update(&Input { closeups: true, ..at(71.0, 0.0) }, DT);
        assert_eq!(cat.mood, Mood::Tail);
        let seen = starts(&mut cat, Input { closeups: true, ..at(71.0, 0.0) }, 60.0);
        assert!(times(&seen, Mood::Close).is_empty());
    }

    #[test]
    fn a_new_size_does_not_restart_the_long_waits() {
        let mut cat = resting();
        starts(&mut cat, NEAR, 1000.0);
        let mut cat = cat.moved_to(0.0, 0.0);
        assert!(times(&starts(&mut cat, NEAR, 780.0), Mood::Beg).is_empty());
        assert_eq!(times(&sit_again(&mut cat, NEAR, 40.0), Mood::Beg).len(), 1);

        let mut cat = during(Mood::Hungry).0.moved_to(0.0, 0.0);
        assert!(times(&starts(&mut cat, LOW, 40.0), Mood::Hungry).is_empty());
        assert!(times(&sit_again(&mut cat, LOW, 70.0), Mood::Hungry).is_empty());
        assert_eq!(times(&sit_again(&mut cat, LOW, 40.0), Mood::Hungry).len(), 1);

        let mut cat = during(Mood::Close).0.moved_to(0.0, 0.0);
        let mut close = Vec::new();
        for _ in 0..40 {
            close.extend(times(&sit_again(&mut cat, WATCHED, 40.0), Mood::Close));
        }
        assert!(!close.is_empty() && close.iter().all(|at| *at >= 599.0), "{close:?}");

        let mut cat = acting(Mood::Shock).0.moved_to(0.0, 0.0);
        run(&mut cat, NEAR, 31.0);
        cat.update(&BANG, DT);
        assert_ne!(cat.mood, Mood::Shock);
        run(&mut cat, NEAR, 90.0);
        cat.update(&BANG, DT);
        assert_eq!(cat.mood, Mood::Shock);

        let mut cat = acting(Mood::Huh).0.moved_to(0.0, 0.0);
        run(&mut cat, TYPING, 21.0);
        assert!(times(&starts(&mut cat, NEAR, 5.0), Mood::Huh).is_empty());
    }

    #[test]
    fn a_new_size_leaves_the_cat_standing_without_a_greeting() {
        let (cat, _) = acting(Mood::Greet);
        let mut cat = cat.moved_to(5.0, 6.0);
        assert_eq!((cat.x, cat.y, cat.mood), (5.0, 6.0, Mood::Stand));
        let input = at(75.0, 6.0);
        run(&mut cat, input, 2.9);
        assert_eq!(cat.mood, Mood::Stand);
        run(&mut cat, input, 0.2);
        assert!(sitting(cat.mood), "{:?}", cat.mood);
        assert!(times(&starts(&mut cat, input, 15.0), Mood::Greet).is_empty());
    }

    #[test]
    fn chases_its_tail_and_winks_at_random() {
        let (mut cat, mut seen) = (resting(), Vec::new());
        for _ in 0..40 {
            seen.extend(sit_again(&mut cat, NEAR, 44.0));
        }
        assert!(!times(&seen, Mood::Tail).is_empty() && !times(&seen, Mood::Wink).is_empty());
    }

    #[test]
    fn a_resting_act_finishes_before_the_cat_gets_drowsy() {
        let mut cat = resting();
        run(&mut cat, NEAR, 10.0);
        cat.next = [f64::INFINITY; 5];
        run(&mut cat, NEAR, 33.9);
        cat.next[0] = cat.now;
        cat.update(&NEAR, DT);
        assert_eq!(cat.mood, Mood::Tail);
        assert!((lasts(&mut cat, NEAR) - 7.2).abs() < 0.05);
        assert_eq!(cat.mood, Mood::Drowsy);
        // Hitungan menuju tidur tidak diulang: 60 detik dari awal.
        run(&mut cat, NEAR, 8.7);
        assert_eq!(cat.mood, Mood::Drowsy);
        run(&mut cat, NEAR, 0.5);
        assert_eq!(cat.mood, Mood::Sleep);
    }

    #[test]
    fn resting_acts_play_their_own_time_without_being_cut_by_small_antics() {
        for (mood, secs) in SITTING {
            let (mut cat, input) = during(mood);
            assert!(cat.acting() && !cat.busy(), "{mood:?}");
            // Semua yang lain dibuat jatuh tempo.
            cat.next = [cat.now; 5];
            cat.begged = f64::NEG_INFINITY;
            let time = lasts(&mut cat, input);
            assert!((time - secs).abs() < 0.05, "{mood:?} {time}");
        }
    }

    #[test]
    fn resting_acts_due_together_start_in_priority_order() {
        let mut cat = resting();
        run(&mut cat, NEAR, 3.1);
        let input = Input { closeups: true, ..LOW };
        (cat.next, cat.begged, cat.close_due, cat.mood) = ([cat.now; 5], f64::NEG_INFINITY, true, Mood::Sit);
        let order: Vec<_> = starts(&mut cat, input, 26.0).into_iter().map(|(mood, _)| mood).take(5).collect();
        assert_eq!(order, SITTING.map(|(mood, _)| mood));
    }

    #[test]
    fn anything_from_standing_up_ends_a_resting_act_for_good() {
        for (mood, _) in SITTING {
            for by in [Input { wheel: true, ..NEAR }, FAR, Input { waiting: true, ..NEAR }] {
                let (mut cat, input) = during(mood);
                run(&mut cat, by, 0.5);
                assert!(cat.mood < Mood::Stand, "{mood:?} {:?}", cat.mood);
                run(&mut cat, by, 2.0);
                let near = Input { x: cat.x + 70.0, waiting: false, wheel: false, ..input };
                let seen = starts(&mut cat, near, 20.0);
                assert!(times(&seen, mood).is_empty(), "{mood:?} dilanjutkan");
            }
        }
    }

    #[test]
    fn a_click_during_a_resting_act_is_answered() {
        for (mood, _) in SITTING {
            let (mut cat, input) = during(mood);
            cat.update(&Input { left: true, ..input }, DT);
            assert_eq!(cat.mood, Mood::Swat, "{mood:?}");
            assert!((lasts(&mut cat, input) - 0.3).abs() < 0.05);
        }
    }

    #[test]
    fn a_hidden_cat_drops_its_resting_act() {
        for (mood, _) in SITTING {
            let (mut cat, input) = during(mood);
            cat.forget();
            cat.update(&input, DT);
            assert!(!cat.acting(), "{mood:?}");
            assert!(times(&starts(&mut cat, input, 10.0), mood).is_empty(), "{mood:?}");
        }
        // Hitungan menuju tidur tetap jalan, dan yang tidur tetap tidur.
        let (mut cat, _) = during(Mood::Tail);
        cat.forget();
        run(&mut cat, NEAR, 57.0);
        assert_eq!(cat.mood, Mood::Sleep);
        cat.forget();
        cat.update(&NEAR, DT);
        assert_eq!(cat.mood, Mood::Sleep);
    }

    #[test]
    fn resting_acts_use_all_their_pictures_and_are_never_mirrored() {
        use poses::*;
        let pictures = [BEG..TAIL, HUNGRY..EAT, CLOSE..COUNT, TAIL..WINK, WINK..CLOSE];
        for ((mood, _), pictures) in SITTING.into_iter().zip(pictures) {
            let (mut cat, input) = during(mood);
            cat.dir = 12;
            let mut seen = Vec::new();
            while cat.mood == mood {
                let view = cat.view();
                assert!(!view.flip && view.overlay.is_none(), "{mood:?}");
                seen.push(view.index);
                cat.update(&input, DT);
            }
            seen.dedup();
            // Lapar dua putaran.
            let rounds = if mood == Mood::Hungry { 2 } else { 1 };
            assert_eq!(seen, pictures.collect::<Vec<_>>().repeat(rounds), "{mood:?}");
        }
    }

    // Prioritas dan lainnya

    #[test]
    fn the_higher_priority_wins() {
        let mut cat = resting();
        cat.update(&Input { volume: true, wheel: true, left: true, ..NEAR }, DT);
        assert_eq!(cat.mood, Mood::Meow);
        let mut cat = resting();
        cat.update(&Input { wheel: true, left: true, ..at(900.0, 0.0) }, DT);
        assert_eq!(cat.mood, Mood::Roll);
    }

    #[test]
    fn only_running_and_pouncing_move_it() {
        let mut cat = resting();
        run(&mut cat, Input { volume: true, ..at(900.0, 0.0) }, 2.0);
        assert_eq!((cat.x, cat.y), (0.0, 0.0));
    }

    #[test]
    fn timers_still_work_after_a_month() {
        let mut cat = resting();
        cat.now = 30.0 * 86_400.0;
        cat.update(&Input { wheel: true, ..NEAR }, DT);
        assert_eq!(cat.mood, Mood::Roll);
        assert!((lasts(&mut cat, NEAR) - 0.4).abs() < 0.05);
    }

    #[test]
    fn every_mood_shows_frames_from_its_own_pose() {
        use poses::*;
        let ranges = [
            (Mood::Meow, MEOW, BALLOON),
            (Mood::Roll, ROLL, DIZZY),
            (Mood::Pounce, POUNCE, PET),
            (Mood::Swat, SWAT, LOAD),
            (Mood::Load, LOAD, LIE),
            (Mood::Shock, SHOCK, CURIOUS),
            (Mood::Curious, CURIOUS, DROWSY),
            (Mood::Drowsy, DROWSY, DANCE),
            (Mood::Dance, DANCE, HANG),
            (Mood::Hot, HOT, SWAT),
            (Mood::Type, TYPE, HOT),
            (Mood::Groom, GROOM, STRETCH),
            (Mood::Blink, BLINK, GROOM),
            (Mood::Sit, SIT, SLEEP),
        ];
        for (mood, from, to) in ranges {
            let mut cat = resting();
            cat.mood = mood;
            let mut seen = std::collections::BTreeSet::new();
            for tick in 0..500 {
                cat.now = f64::from(tick) * 0.01;
                let index = cat.view().index;
                assert!((from..to).contains(&index), "{mood:?} menampilkan {index}");
                seen.insert(index);
            }
            assert_eq!(seen.len(), to - from, "{mood:?} tidak memakai semua gambarnya");
        }
    }

    #[test]
    fn moods_with_an_intro_show_it_once_then_go_on() {
        use poses::*;
        for (mood, intro, rest) in [
            (Mood::Stretch, WAKE..PAWS, STRETCH..POUNCE),
            (Mood::Sleep, LIE..WAKE, SLEEP..ROLL),
            (Mood::Pet, PURR..HEARTS, PET..TYPE),
        ] {
            let mut cat = resting();
            cat.mood = mood;
            let mut seen: Vec<_> = (0..320)
                .map(|i| {
                    cat.now = f64::from(i) * 0.01;
                    cat.view().index
                })
                .collect();
            let first = seen.iter().position(|i| !intro.contains(i)).unwrap();
            assert!(first > 0 && seen[first..].iter().all(|i| rest.contains(i)), "{mood:?}");
            seen.sort_unstable();
            seen.dedup();
            assert_eq!(seen.len(), intro.len() + rest.len(), "{mood:?} tidak memakai semua gambarnya");
        }
    }

    #[test]
    fn zzz_and_other_marks_are_never_mirrored() {
        for mood in [Mood::Sleep, Mood::Stretch, Mood::Curious, Mood::Shock, Mood::Dance] {
            let mut cat = resting();
            (cat.mood, cat.dir) = (mood, 12);
            assert!(!cat.view().flip, "{mood:?}");
        }
    }

    /// Gambar mana saja yang tampil saat pointer bergerak `speed` px per detik, dihitung di dalam satu arah.
    fn strides(speed: f32) -> Vec<usize> {
        let mut cat = resting();
        let mut seen = std::collections::BTreeSet::new();
        for i in 0..240 {
            cat.update(&at(70.0 + i as f32 * DT * speed, 0.0), DT);
            if cat.mood == Mood::Run {
                seen.insert(cat.view().index % poses::PER_DIR);
            }
        }
        seen.into_iter().collect()
    }

    #[test]
    fn walks_after_a_slow_pointer_and_runs_after_a_fast_one() {
        assert_eq!(strides(150.0), (poses::WALK..poses::SWAY).collect::<Vec<_>>());
        assert_eq!(strides(3000.0), (poses::RUN..poses::WALK).collect::<Vec<_>>());
    }

    #[test]
    fn sways_its_tail_while_standing() {
        let mut cat = resting();
        let seen: std::collections::BTreeSet<_> = (0..170)
            .map(|_| {
                cat.update(&NEAR, DT);
                cat.view().index % poses::PER_DIR
            })
            .collect();
        assert_eq!((cat.mood, seen.into_iter().collect::<Vec<_>>()), (Mood::Stand, vec![0, poses::SWAY, poses::SWAY + 1]));
    }

    #[test]
    fn running_cycles_through_all_six_frames() {
        let mut cat = resting();
        let mut seen = std::collections::BTreeSet::new();
        for i in 0..120 {
            cat.update(&at(1000.0 + i as f32 * 30.0, 0.0), DT);
            seen.insert(cat.view().index % poses::PER_DIR);
        }
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), [1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn needs_fast_ticks_only_while_something_moves() {
        let mut cat = resting();
        run(&mut cat, NEAR, 4.0);
        assert!(!cat.busy());
        cat.update(&Input { wheel: true, ..NEAR }, DT);
        assert!(cat.busy());
    }
}
