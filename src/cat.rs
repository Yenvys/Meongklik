//! Aturan gerak dan tingkah kucing. Tanpa panggilan Windows supaya bisa dites.

use crate::poses;
use std::f32::consts::FRAC_PI_8;

/// Tengah badan kucing di dalam gambar.
pub const ANCHOR: (f32, f32) = (80.0, 95.0);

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
const SHOCK_TIME: f64 = 0.8;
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
    Swat,
    Hot,
    Load,
    Type,
    Dance,
    Stand,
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
    next_blink: f64,
    next_groom: f64,
    next_curious: f64,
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
            next_blink: 0.0,
            next_groom: 0.0,
            next_curious: 0.0,
            random: seed.max(1),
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
        }
        if input.typed && !moved {
            self.typing = extend(self.typing, self.now, TYPING_GAP);
        }
        self.loudest = input.sound.max(self.loudest * (-dt / LOUD_MEMORY).exp());
        if input.sound > SILENCE && input.sound > self.loudest * QUIET_PART {
            self.sound = extend(self.sound, self.now, if self.music { MUSIC_STOP } else { MUSIC_GAP });
        }
        self.music =
            self.sound.is_some_and(|(first, last)| last - first >= MUSIC_AFTER && self.now - last < MUSIC_STOP);
        self.waiting_from = input.waiting.then(|| self.waiting_from.unwrap_or(self.now));
        let crossing = if self.hot { input.cpu < COOL_LOAD } else { input.cpu > HOT_LOAD };
        self.heat = if crossing { self.heat + dt } else { 0.0 };
        if self.heat >= if self.hot { COOL_AFTER } else { HOT_AFTER } {
            self.hot = !self.hot;
            self.heat = 0.0;
        }
    }

    fn sense_swings(&mut self, at: (f32, f32)) {
        let on_body = (at.0 - self.x).hypot(at.1 - self.y) < BODY_RADIUS;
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
        } else if self.still_in(Mood::Shock, SHOCK_TIME) || asleep && swatting {
            Mood::Shock
        } else if self.still_in(Mood::Stretch, WAKE_TIME + STRETCH_TIME)
            || asleep && (far || self.hot || typing || self.music)
        {
            Mood::Stretch
        } else if self.still_in(Mood::Pounce, CROUCH_TIME + LEAP_TIME + LAND_TIME) {
            Mood::Pounce
        } else if far {
            let rested = std::mem::take(&mut self.may_pounce);
            if rested && dx.abs() > dy.abs() && self.roll_dice() < POUNCE_CHANCE { Mood::Pounce } else { Mood::Run }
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
            self.rest()
        }
    }

    fn rest(&mut self) -> Mood {
        let resting = self.now - self.rest_from;
        if resting >= SLEEP_AFTER {
            return Mood::Sleep;
        }
        if resting >= DROWSY_AFTER {
            return Mood::Drowsy;
        }
        if resting < SIT_AFTER {
            return Mood::Stand;
        }
        if self.mood == Mood::Stand {
            self.next_blink = self.soon(BLINK_EVERY);
            self.next_groom = self.soon(GROOM_EVERY);
            self.next_curious = self.soon(CURIOUS_EVERY);
        }
        if self.still_in(Mood::Groom, GROOM_TIME) {
            Mood::Groom
        } else if self.still_in(Mood::Curious, CURIOUS_TIME) {
            Mood::Curious
        } else if self.still_in(Mood::Blink, BLINK_TIME) {
            Mood::Blink
        } else if self.now >= self.next_groom {
            self.next_groom = self.soon(GROOM_EVERY) + GROOM_TIME;
            Mood::Groom
        } else if self.now >= self.next_curious {
            self.next_curious = self.soon(CURIOUS_EVERY) + CURIOUS_TIME;
            Mood::Curious
        } else if self.now >= self.next_blink {
            self.next_blink = self.soon(BLINK_EVERY);
            Mood::Blink
        } else {
            Mood::Sit
        }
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

    /// Perlu tick cepat.
    pub fn busy(&self) -> bool {
        self.mood <= Mood::Swat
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
            Mood::Shock => once(poses::SHOCK, 4, 0.0, SHOCK_TIME),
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
        };
        View {
            index,
            flip: match self.mood {
                Mood::Swat => self.right_paw && !self.both_paws,
                // Gambarnya punya huruf atau tanda baca, atau bersambung dengan yang punya.
                Mood::Sleep | Mood::Stretch | Mood::Curious | Mood::Shock | Mood::Dance => false,
                _ => flip,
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
        Input { x: 70.0, y: 0.0, left: false, right: false, wheel: false, volume: false, typed: false, waiting: false, held: false, cpu: 0.0, sound: 0.0 };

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
        matches!(mood, Mood::Sit | Mood::Blink | Mood::Groom | Mood::Curious)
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
        run(&mut cat, NEAR, 41.7);
        assert!(sitting(cat.mood), "{:?}", cat.mood);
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
        assert!((lasts(&mut cat, NEAR) - 0.8).abs() < 0.05);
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
            for tick in 0..400 {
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
