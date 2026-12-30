//! Gambar kucing dan tabel warnanya.

use crate::{cat::View, poses};
use windows_sys::core::{PCWSTR, w};

pub const SIZE: usize = 160;
/// Sisi gambar kucing yang nempel ke layar.
pub const BIG: usize = 360;
/// Sisi gambar di layar untuk ukuran kecil, sedang, dan besar.
pub const SIDES: [usize; 3] = [120, SIZE, 240];

/// Hasil render `art/cat.py`, dipadatkan oleh `art/bake.py`: letak tiap gambar (u32), lalu pasangan (panjang, nilai).
static DATA: &[u8] = include_bytes!("../art/cat.bin");

pub struct Fur {
    pub name: PCWSTR,
    pub coat: u32,
    /// Garis lipatan.
    fold: u32,
    /// Cincin mata, harus kelihatan di atas bulunya.
    eye: u32,
}

pub const FURS: [Fur; 6] = [
    Fur { name: w!("Hitam"), coat: 0x0B0B0D, fold: 0x5A5A63, eye: 0xF2B430 },
    Fur { name: w!("Oranye"), coat: 0xE8873A, fold: 0xB05A1C, eye: 0x4A2410 },
    Fur { name: w!("Abu"), coat: 0x828C9D, fold: 0x59616F, eye: 0xFFD65A },
    Fur { name: w!("Putih"), coat: 0xE8E9F0, fold: 0xB0B3C2, eye: 0xC98A10 },
    Fur { name: w!("Krem"), coat: 0xF0D8B0, fold: 0xC9A673, eye: 0x7A4E1A },
    Fur { name: w!("Cokelat"), coat: 0x68432D, fold: 0x9C7355, eye: 0xFFC94A },
];

/// Bagian gambar yang dipakai jendela setting: kiri, atas, dan sisinya.
pub const ALL: (usize, usize, usize) = (0, 0, SIZE);
/// Kepala dan bahu, untuk gambar di dalam lingkaran.
pub const BUST: (usize, usize, usize) = (39, 38, 82);
pub const HEAD: (usize, usize, usize) = (52, 46, 55);

/// Pembuka satu gambar, sedikit demi sedikit supaya `paint` tidak perlu menyalin gambar penuh.
struct Rows {
    data: &'static [u8],
    left: u8,
    value: u8,
}

impl Rows {
    fn new(index: usize) -> Self {
        let offset = u32::from_le_bytes(*DATA[4 * index..].first_chunk().unwrap());
        Rows { data: &DATA[4 * poses::COUNT + offset as usize..], left: 0, value: 0 }
    }

    /// Isi `row` dengan piksel berikutnya. Satu deretan boleh bersambung ke baris berikutnya.
    fn read(&mut self, row: &mut [u8]) {
        let mut at = 0;
        while at < row.len() {
            if self.left == 0 {
                let (&[left, value], rest) = self.data.split_first_chunk().unwrap();
                (self.left, self.value, self.data) = (left, value, rest);
            }
            let run = (row.len() - at).min(self.left as usize);
            row[at..at + run].fill(self.value);
            self.left -= run as u8;
            at += run;
        }
    }
}

pub fn frame_side(index: usize) -> usize {
    if index < poses::CLOSE { SIZE } else { BIG }
}

/// Sisi jendela untuk satu gambar. Kucing besar yang nempel tidak ikut jadi 540 px, karena memorinya lewat 1 MB.
pub fn view_side(index: usize, size: usize) -> usize {
    if index < poses::CLOSE { SIDES[size] } else { [270, BIG, BIG][size] }
}

pub fn frame(index: usize) -> Vec<u8> {
    let mut cells = vec![0; frame_side(index).pow(2)];
    Rows::new(index).read(&mut cells);
    cells
}

/// Warna ARGB premultiplied untuk tiap nilai piksel.
pub fn palette(fur: &Fur) -> [u32; 256] {
    let mut colors = [0; 12];
    for (id, color) in [
        (poses::WHITE, 0xFFFFFF),
        (poses::FUR, fur.coat),
        (poses::EYE, fur.eye),
        (poses::INK, 0x101010),
        (poses::YELLOW, 0xFFD24A),
        (poses::PINK, 0xFF7A9C),
        (poses::GREY, 0x9AA3B2),
        (poses::BLUE, 0x5BB8FF),
        (poses::FOLD, fur.fold),
        (poses::RED, 0xF2453D),
        (poses::ORANGE, 0xF08A3C),
    ] {
        colors[id as usize] = 0xFF00_0000 | color;
    }
    let mut table = [0; 256];
    for (pair, (from, to)) in poses::PAIRS.into_iter().enumerate() {
        let (from, to) = (colors[from as usize], colors[to as usize]);
        for mix in 0..16 {
            table[pair << 4 | mix as usize] = join(|shift| ((from >> shift & 255) * (15 - mix) + (to >> shift & 255) * mix) / 15);
        }
    }
    table
}

fn join(channel: impl Fn(u32) -> u32) -> u32 {
    [24, 16, 8, 0].into_iter().fold(0, |color, shift| color | channel(shift) << shift)
}

/// Kepala kucing dalam `size` x `size` piksel, untuk ikon.
pub fn icon(size: usize, palette: &[u32; 256]) -> Vec<u32> {
    picture(poses::SIT, HEAD, size, palette)
}

/// Bagian `area` (kiri, atas, sisi) dari satu gambar, diubah ke `size` x `size` piksel.
/// Warnanya tidak premultiplied, sesuai format ikon.
pub fn picture(index: usize, area: (usize, usize, usize), size: usize, palette: &[u32; 256]) -> Vec<u32> {
    let frame = frame(index);
    // Piksel asal yang kena, dan seberapa lebar bagiannya.
    let span = |i: usize| {
        let (from, to) = (i * area.2, (i + 1) * area.2);
        (from / size..to.div_ceil(size)).map(move |at| (at, to.min((at + 1) * size) - from.max(at * size)))
    };
    let average = |x: usize, y: usize| {
        let pixels = span(y).flat_map(|(y, tall)| {
            span(x).map(move |(x, wide)| ((area.1 + y) * SIZE + area.0 + x, (tall * wide) as u32))
        });
        let (mut sum, mut count) = ([0; 4], 0);
        for (color, weight) in pixels.map(|(at, weight)| (palette[frame[at] as usize], weight)) {
            (0..4).for_each(|i| sum[i] += (color >> (i * 8) & 255) * weight);
            count += weight;
        }
        // Warnanya dibagi alpha supaya garis luar yang setengah transparan tetap putih.
        let alpha = sum[3].max(1);
        join(|shift| if shift == 24 { sum[3] / count } else { sum[shift as usize / 8] * 255 / alpha })
    };
    (0..size * size).map(|i| average(i % size, i / size)).collect()
}

/// Gambar `view` ke kanvas `side` x `side` piksel. Ukuran selain ukuran gambarnya dihaluskan.
pub fn paint(view: View, palette: &[u32; 256], side: usize, out: &mut [u32]) {
    // Folder di mulut ikut dicermin. Balon tidak, karena ada tulisannya.
    let mirror_last = view.overlay == Some(poses::FOLDER);
    let from = frame_side(view.index);
    let mut cat = Rows::new(view.index);
    let mut overlay = view.overlay.map(Rows::new);
    // Baris berikutnya dari gambar jadinya.
    let mut next_line = |cells: &mut [u8]| {
        cat.read(cells);
        if view.flip && !mirror_last {
            cells.reverse();
        }
        if let Some(overlay) = &mut overlay {
            let mut marks = [0; SIZE];
            overlay.read(&mut marks);
            for (cell, mark) in cells.iter_mut().zip(marks).filter(|(_, mark)| *mark != 0) {
                *cell = mark;
            }
        }
        if view.flip && mirror_last {
            cells.reverse();
        }
    };
    if side == from {
        let mut cells = [0; BIG];
        for row in out.chunks_exact_mut(from) {
            next_line(&mut cells[..from]);
            row.iter_mut().zip(cells).for_each(|(pixel, cell)| *pixel = palette[cell as usize]);
        }
        return;
    }
    // Dua sel yang mengapit satu piksel layar, dan bobot sel kedua dari 256.
    let between = |i: usize| {
        let at = ((2 * i + 1) * from * 128 / side).saturating_sub(128);
        (at >> 8, ((at >> 8) + 1).min(from - 1), (at & 255) as u32)
    };
    let spots: Vec<_> = (0..side).map(between).collect();
    // Baris sel ke-y ada di `lines[y % 2]`. `top` dan `bottom` berurutan dan tidak pernah mundur.
    let mut lines = [[0; BIG]; 2];
    let mut read = 0;
    for (row, &(top, bottom, down)) in out.chunks_exact_mut(side).zip(&spots) {
        while read <= bottom {
            next_line(&mut lines[read % 2][..from]);
            read += 1;
        }
        let (upper, lower) = (&lines[top % 2], &lines[bottom % 2]);
        for (pixel, &(left, right, along)) in row.iter_mut().zip(&spots) {
            let (a, b, c, d) = (upper[left], upper[right], lower[left], lower[right]);
            let color = |cell: u8| palette[cell as usize];
            // Kebanyakan piksel kosong atau satu warna.
            *pixel = if a == b && a == c && a == d {
                color(a)
            } else {
                blend(blend(color(a), color(b), along), blend(color(c), color(d), along), down)
            };
        }
    }
}

/// Campur dua warna, dua kanal sekaligus. `weight` 0 berarti `from`, 256 berarti `to`.
fn blend(from: u32, to: u32, weight: u32) -> u32 {
    let half = |shift: u32| {
        let (from, to) = (from >> shift & 0xFF00FF, to >> shift & 0xFF00FF);
        (from * (256 - weight) + to * weight) >> 8 & 0xFF00FF
    };
    half(0) | half(8) << 8
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEN: usize = SIZE * SIZE;

    fn painted(view: View, side: usize) -> Vec<u32> {
        let mut out = vec![0x1234_5678; side * side];
        paint(view, &palette(&FURS[1]), side, &mut out);
        out
    }

    #[test]
    fn the_middle_size_shows_the_picture_as_it_is() {
        let palette = palette(&FURS[1]);
        let plain = View { index: poses::MEOW, flip: false, overlay: None };
        let expected: Vec<u32> = frame(poses::MEOW).iter().map(|i| palette[*i as usize]).collect();
        assert!(painted(plain, SIZE) == expected);
        let mirrored = painted(View { flip: true, ..plain }, SIZE);
        assert!((0..LEN).all(|i| mirrored[i] == expected[i / SIZE * SIZE + SIZE - 1 - i % SIZE]));
        // Balon menutupi kucing, dan tidak ikut dicermin.
        let both = painted(View { overlay: Some(poses::BALLOON), flip: true, ..plain }, SIZE);
        let balloon = frame(poses::BALLOON);
        assert!((0..LEN).all(|i| both[i] == if balloon[i] == 0 { mirrored[i] } else { palette[balloon[i] as usize] }));
    }

    #[test]
    fn a_folder_in_the_mouth_is_mirrored_with_the_cat() {
        let view = View { index: 3 * poses::PER_DIR, flip: false, overlay: Some(poses::FOLDER) };
        let (right, left) = (painted(view, SIZE), painted(View { flip: true, ..view }, SIZE));
        assert!((0..LEN).all(|i| left[i] == right[i / SIZE * SIZE + SIZE - 1 - i % SIZE]));
    }

    #[test]
    fn every_size_shows_the_same_cat() {
        let covered = |pixels: &[u32]| pixels.iter().map(|color| (color >> 24) as f32 / 255.0).sum::<f32>();
        for index in [poses::STAND, poses::SIT, poses::SLEEP, poses::DANCE] {
            let view = View { index, flip: true, overlay: None };
            let normal = covered(&painted(view, SIZE));
            for side in SIDES {
                let pixels = painted(view, side);
                let scale = side as f32 / SIZE as f32;
                let ratio = covered(&pixels) / normal / scale.powi(2);
                assert!((0.98..1.02).contains(&ratio), "luas kucing di sisi {side} meleset: {ratio}");
                assert!(pixels.iter().copied().all(is_premultiplied));
                assert!(pixels.contains(&(0xFF00_0000 | FURS[1].coat)) && pixels[0] == 0);
            }
        }
    }

    #[test]
    fn the_close_up_is_painted_from_its_bigger_picture() {
        let view = View { index: poses::CLOSE, flip: false, overlay: None };
        let palette = palette(&FURS[1]);
        let expected: Vec<u32> = frame(poses::CLOSE).iter().map(|i| palette[*i as usize]).collect();
        assert!(painted(view, BIG) == expected);
        // Ukuran kecil memakai 270 px. Kucingnya sama, cuma tiga perempatnya.
        let small = painted(view, 270);
        let middle = |pixels: &[u32], side: usize| pixels[side / 2 * side + side / 2];
        let covered = |pixels: &[u32]| pixels.iter().map(|color| (color >> 24) as f32 / 255.0).sum::<f32>();
        let ratio = covered(&small) / covered(&expected) / 0.75_f32.powi(2);
        assert!((0.98..1.02).contains(&ratio), "luas kucing dekat meleset: {ratio}");
        assert_eq!(middle(&small, 270), middle(&expected, BIG));
    }

    #[test]
    fn scaled_pictures_show_the_whole_cat() {
        for (index, area) in [(poses::SIT, ALL), (poses::SLEEP + 1, ALL)] {
            for size in [64, 76, 114, 152] {
                for fur in &FURS {
                    let picture = picture(index, area, size, &palette(fur));
                    assert_eq!(picture.len(), size * size);
                    let edge = |i: usize| i < size || i >= size * (size - 1) || matches!(i % size, 0) || i % size == size - 1;
                    assert!((0..size * size).filter(|i| edge(*i)).all(|i| picture[i] >> 24 == 0), "kucingnya terpotong");
                    assert!(picture.contains(&(0xFF00_0000 | fur.coat)));
                }
            }
        }
    }

    #[test]
    fn scaling_counts_every_part_of_the_picture_equally() {
        let palette = palette(&FURS[0]);
        let covered = |size: usize| {
            let picture = picture(poses::SIT, ALL, size, &palette);
            // Titik berat mendatar, dalam bagian dari lebar gambar.
            let weights = picture.iter().enumerate().map(|(i, color)| ((i % size) as f64 + 0.5, (color >> 24) as f64));
            let (sum, all) = weights.fold((0.0, 0.0), |(sum, all), (x, alpha)| (sum + x * alpha, all + alpha));
            (sum / all / size as f64, all / (size * size) as f64)
        };
        let whole = covered(SIZE);
        for size in [90, 100, 120, 150, 200, 240, 300] {
            let scaled = covered(size);
            assert!((scaled.1 / whole.1 - 1.0).abs() < 0.004, "luas di {size}: {}", scaled.1 / whole.1);
            assert!((scaled.0 - whole.0).abs() < 0.0008, "bergeser di {size}: {}", scaled.0 - whole.0);
        }
    }

    fn is_overlay(index: usize) -> bool {
        (poses::BALLOON..poses::BLINK).contains(&index)
            || (poses::HEARTS..poses::SHOCK).contains(&index)
            || index == poses::FOLDER
    }

    fn is_premultiplied(color: u32) -> bool {
        [16, 8, 0].iter().all(|s| color >> s & 255 <= color >> 24)
    }

    #[test]
    fn every_picture_unpacks_to_its_full_size() {
        let (table, body) = DATA.split_at(4 * poses::COUNT);
        let offsets: Vec<_> = table.chunks_exact(4).map(|at| u32::from_le_bytes(at.try_into().unwrap()) as usize).collect();
        // Tiap gambar berakhir tepat di awal gambar berikutnya, yang terakhir di ujung data.
        let mut bounds = offsets.clone();
        bounds.sort();
        assert_eq!(bounds[0], 0, "ada data sebelum gambar pertama");
        assert!(bounds.last() < Some(&body.len()), "tabel letaknya tidak cocok dengan datanya");
        bounds.push(body.len());
        for (index, &start) in offsets.iter().enumerate() {
            let end = bounds.iter().copied().find(|&at| at > start).unwrap();
            let runs = body[start..end].chunks(2);
            assert!(runs.clone().all(|run| run.len() == 2 && run[0] > 0), "gambar {index}: deretannya rusak");
            let pixels: usize = runs.map(|run| run[0] as usize).sum();
            assert_eq!(pixels, frame_side(index).pow(2), "gambar {index}: jumlah pikselnya salah");
        }
    }

    #[test]
    fn index_zero_is_fully_transparent() {
        assert!(FURS.iter().all(|fur| palette(fur)[0] == 0));
    }

    #[test]
    fn every_color_is_valid_premultiplied_argb() {
        assert!(FURS.iter().flat_map(palette).all(is_premultiplied));
    }

    #[test]
    fn furs_look_different_but_share_the_outline() {
        let at = |fur: &Fur, from: u8, to: u8, mix: usize| {
            palette(fur)[poses::PAIRS.iter().position(|p| *p == (from, to)).unwrap() << 4 | mix]
        };
        for (i, fur) in FURS.iter().enumerate() {
            assert_eq!(at(fur, poses::CLEAR, poses::WHITE, 15), 0xFFFF_FFFF);
            let (coat, eye) = (at(fur, poses::FUR, poses::EYE, 0), at(fur, poses::FUR, poses::EYE, 15));
            let contrast: u32 = [0, 8, 16].iter().map(|s| (coat >> s & 255).abs_diff(eye >> s & 255)).sum();
            assert!(contrast > 150, "mata tenggelam di bulunya: {contrast}");
            for other in &FURS[i + 1..] {
                assert_ne!(at(fur, poses::FUR, poses::FOLD, 0), at(other, poses::FUR, poses::FOLD, 0));
            }
        }
    }

    #[test]
    fn every_pose_shows_a_cat() {
        let fur = poses::PAIRS.iter().position(|p| *p == (poses::FUR, poses::FOLD)).unwrap() as u8;
        for index in (0..poses::COUNT).filter(|i| !is_overlay(*i)) {
            let area = frame(index).iter().filter(|p| **p >> 4 == fur).count();
            assert!(area > 1500, "gambar {index} cuma {area} piksel bulu");
        }
    }

    #[test]
    fn nothing_is_cut_off_at_the_edges() {
        for index in 0..poses::COUNT {
            let side = frame_side(index);
            let edge = |i: usize| i < side || i >= side * (side - 1) || i % side == 0 || i % side == side - 1;
            // Garis putih kaki yang menepuk kaca berakhir di kolom terluar. Di bawah 15 berarti belum penuh, jadi belum terpotong.
            let taps = [39, 41, 43, 45].map(|step| poses::CLOSE + step);
            let most = if taps.contains(&index) { 14 } else { 0 };
            assert!(!frame(index).iter().enumerate().any(|(i, p)| edge(i) && *p > most), "gambar {index} terpotong");
        }
    }

    #[test]
    fn balloons_stay_above_the_head() {
        for index in poses::BALLOON..poses::BALLOON + 2 {
            let lowest = frame(index).iter().rposition(|p| *p != 0).expect("balon kosong") / SIZE;
            assert!(lowest < 45, "balon {index} sampai baris {lowest}");
        }
    }

    #[test]
    fn animated_poses_actually_move() {
        // Tingkah yang gambarnya satu per langkah boleh diam sebentar.
        for index in (0..poses::GREET - 1).filter(|i| !(poses::SHOCK - 1..poses::CURIOUS).contains(i)) {
            let starts = [
                poses::SIT, poses::SLEEP, poses::ROLL, poses::DIZZY, poses::MEOW, poses::BALLOON, poses::BLINK,
                poses::GROOM, poses::STRETCH, poses::POUNCE, poses::PET, poses::TYPE, poses::HOT, poses::SWAT,
                poses::LOAD, poses::LIE, poses::WAKE, poses::PAWS, poses::FALL, poses::FLAT, poses::PURR,
                poses::HEARTS, poses::DROWSY, poses::DANCE,
            ];
            if !starts.contains(&(index + 1)) {
                assert!(frame(index) != frame(index + 1), "gambar {index} dan berikutnya sama");
            }
        }
    }

    #[test]
    fn icon_is_a_head_on_a_clear_background_at_every_tray_size() {
        for size in [16, 20, 24, 32, 48] {
            let icon = icon(size, &palette(&FURS[0]));
            assert_eq!(icon.len(), size * size);
            let faint = icon.iter().filter(|color| (1..128).contains(&(*color >> 24)));
            assert!(faint.clone().all(|color| color & 255 > 200), "garis luar harus tetap putih di {size} px");
            assert_eq!(icon[0], 0, "pojok harus transparan");
            assert_eq!(icon[size * size / 2 + size / 2] >> 24, 255, "tengah harus terisi");
        }
    }
}
