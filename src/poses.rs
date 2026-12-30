//! Urutan gambar dan warnanya. Dibaca juga oleh `art/bake.py`. Tiap angka adalah gambar pertama pose itu.

/// 9 arah, masing-masing `PER_DIR` gambar: berdiri, lalu `RUN`, `WALK`, dan `SWAY`.
pub const STAND: usize = 0;
pub const PER_DIR: usize = 15;
/// Letaknya di dalam satu arah: 6 gambar lari, 6 gambar jalan, 2 gambar ekor goyang.
pub const RUN: usize = 1;
pub const WALK: usize = 7;
pub const SWAY: usize = 13;
pub const SIT: usize = 135;
pub const SLEEP: usize = 139;
pub const ROLL: usize = 141;
/// Duduk oleng, setelah `FALL` dan `FLAT`.
pub const DIZZY: usize = 149;
pub const MEOW: usize = 153;
/// Ditempel di atas gambar lain, sama seperti `HEARTS`.
pub const BALLOON: usize = 156;
pub const BLINK: usize = 158;
pub const GROOM: usize = 161;
pub const STRETCH: usize = 167;
pub const POUNCE: usize = 173;
pub const PET: usize = 181;
pub const TYPE: usize = 185;
pub const HOT: usize = 189;
pub const SWAT: usize = 192;
pub const LOAD: usize = 195;
/// Dari duduk ke tidur.
pub const LIE: usize = 203;
pub const WAKE: usize = 207;
/// Dua kaki depan sekaligus.
pub const PAWS: usize = 210;
pub const FALL: usize = 214;
pub const FLAT: usize = 217;
/// Berdiri keenakan, 9 arah.
pub const PURR: usize = 221;
pub const HEARTS: usize = 230;
/// Terbang karena kaget. Seperti semua tingkah mulai dari `GREET`, tiap gambar satu langkah, 10 per detik.
pub const SHOCK: usize = 234;
pub const CURIOUS: usize = 284;
pub const DROWSY: usize = 288;
pub const DANCE: usize = 292;
/// Menggantung di folder: `SWINGS` ayunan dari belakang ke depan, dua kali untuk kaki yang menendang.
/// Yang pertama digigit, lalu sebanyak itu lagi yang dipegang.
pub const HANG: usize = 300;
pub const SWINGS: usize = 9;
/// Folder di mulut kucing yang berdiri, jalan, atau lari ke arah 3. Ditempel di atasnya seperti `HEARTS`.
pub const FOLDER: usize = 336;
pub const GREET: usize = 337;
pub const SULK: usize = 373;
/// Lapar sampai dicas, lalu `EAT`.
pub const HUNGRY: usize = 445;
pub const EAT: usize = 469;
pub const SMUG: usize = 517;
pub const GOOFY: usize = 565;
pub const HUH: usize = 613;
pub const BEG: usize = 673;
pub const TAIL: usize = 733;
pub const WINK: usize = 805;
/// Nempel ke layar. Mulai dari sini sisi gambarnya 360, bukan 160.
pub const CLOSE: usize = 823;
pub const COUNT: usize = 877;
/// Titik di gambar `HANG` dan `FOLDER` yang menempel ke pointer.
pub const GRIP: (i32, i32) = (88, 43);
pub const BITE: (i32, i32) = (124, 92);

/// Warna di dalam gambar. `FUR`, `EYE`, dan `FOLD` mengikuti pilihan user.
pub const CLEAR: u8 = 0;
pub const WHITE: u8 = 1;
pub const FUR: u8 = 2;
/// Cincin mata, juga garis mata tertutup.
pub const EYE: u8 = 3;
pub const INK: u8 = 4;
pub const YELLOW: u8 = 5;
pub const PINK: u8 = 6;
pub const GREY: u8 = 7;
pub const BLUE: u8 = 8;
/// Garis tipis di tempat bagian badan saling menumpuk.
pub const FOLD: u8 = 9;
/// Merah dan oranye selalu diberi tepi putih, karena tidak berpasangan dengan bulu.
pub const RED: u8 = 10;
pub const ORANGE: u8 = 11;

/// Tiap piksel: 4 bit atas memilih pasangan, 4 bit bawah campurannya (0 warna pertama, 15 warna kedua).
pub const PAIRS: [(u8, u8); 15] = [
    (CLEAR, WHITE),
    (WHITE, FUR),
    (FUR, EYE),
    (WHITE, EYE),
    (WHITE, INK),
    (WHITE, YELLOW),
    (WHITE, PINK),
    (WHITE, GREY),
    (WHITE, BLUE),
    (FUR, PINK),
    (FUR, FOLD),
    (FUR, INK),
    (PINK, INK),
    (WHITE, RED),
    (WHITE, ORANGE),
];
