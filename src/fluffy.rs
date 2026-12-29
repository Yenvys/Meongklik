//! Bentuk empuk dengan tepi halus, digambar sendiri supaya tidak perlu pustaka gambar.

/// Kiri, atas, kanan, bawah.
pub type Area = [f32; 4];

/// Potongan jendela yang mulai di `left`, `top`. Warnanya 0xRRGGBB.
pub struct Canvas {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub pixels: Vec<u32>,
}

impl Canvas {
    /// `color` memberi warna dasar untuk tiap ketinggian.
    pub fn new(left: i32, top: i32, width: i32, height: i32, color: impl Fn(f32) -> u32) -> Self {
        let rows = (top..top + height).flat_map(|y| std::iter::repeat_n(color(y as f32), width as usize));
        Self { left, top, width, pixels: rows.collect() }
    }

    /// Isi bentuk yang `distance`-nya di bawah nol. Tepinya memudar sepanjang `soft` piksel.
    pub fn fill(&mut self, within: Area, color: u32, strength: f32, soft: f32, distance: impl Fn(f32, f32) -> f32) {
        let (left, top) = (self.left as f32, self.top as f32);
        for (y, row) in self.pixels.chunks_exact_mut(self.width as usize).enumerate() {
            let y = top + y as f32 + 0.5;
            if y < within[1] || y > within[3] {
                continue;
            }
            let from = (within[0] - left).max(0.0) as usize;
            let to = (within[2] - left).ceil().clamp(0.0, self.width as f32) as usize;
            for (x, pixel) in row.iter_mut().enumerate().take(to).skip(from) {
                let cover = (0.5 - distance(left + x as f32 + 0.5, y) / soft).clamp(0.0, 1.0);
                *pixel = mix(*pixel, color, cover * strength);
            }
        }
    }

    /// Bulatan dengan tengah di `x`, `y`.
    pub fn dot(&mut self, x: f32, y: f32, radius: f32, color: u32, strength: f32) {
        let within = grow([x, y, x, y], radius + 1.0);
        self.fill(within, color, strength, 1.0, |px, py| (px - x).hypot(py - y) - radius);
    }

    /// Tempel gambar persegi ARGB, dari `sprites::picture`.
    pub fn picture(&mut self, left: i32, top: i32, size: usize, colors: &[u32]) {
        let height = self.pixels.len() as i32 / self.width.max(1);
        for (i, color) in colors.iter().enumerate() {
            let (x, y) = (left - self.left + (i % size) as i32, top - self.top + (i / size) as i32);
            if (0..self.width).contains(&x) && (0..height).contains(&y) {
                let pixel = &mut self.pixels[(y * self.width + x) as usize];
                *pixel = mix(*pixel, color & 0xFF_FFFF, (color >> 24) as f32 / 255.0);
            }
        }
    }
}

pub fn mix(from: u32, to: u32, amount: f32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |color, shift| {
        let (from, to) = ((from >> shift & 255) as f32, (to >> shift & 255) as f32);
        color | ((from + (to - from) * amount).round() as u32) << shift
    })
}

pub fn grow(area: Area, by: f32) -> Area {
    [area[0] - by, area[1] - by, area[2] + by, area[3] + by]
}

/// Jarak ke kotak bersudut bulat, negatif di dalamnya.
pub fn rounded(area: Area, radius: f32) -> impl Fn(f32, f32) -> f32 {
    let (x0, y0) = ((area[0] + area[2]) / 2.0, (area[1] + area[3]) / 2.0);
    let (w, h) = (x0 - area[0] - radius, y0 - area[1] - radius);
    move |x, y| {
        let (x, y) = ((x - x0).abs() - w, (y - y0).abs() - h);
        x.max(0.0).hypot(y.max(0.0)) + x.max(y).min(0.0) - radius
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BACK: u32 = 0x102030;

    fn canvas() -> Canvas {
        Canvas::new(0, 0, 100, 60, |_| BACK)
    }

    #[test]
    fn mix_goes_from_one_color_to_the_other() {
        assert_eq!(mix(0x000000, 0xFF8040, 0.0), 0x000000);
        assert_eq!(mix(0x000000, 0xFF8040, 1.0), 0xFF8040);
        assert_eq!(mix(0x000000, 0xFF8040, 0.5), 0x804020);
    }

    #[test]
    fn shapes_are_solid_inside_smooth_at_the_edge_and_leave_the_rest_alone() {
        let mut canvas = canvas();
        canvas.fill([0.0, 0.0, 100.0, 60.0], 0xFFFFFF, 1.0, 1.0, |x, y| (x - 30.0).hypot(y - 30.0) - 20.3);
        let at = |x: usize, y: usize| canvas.pixels[y * 100 + x];
        assert_eq!((at(30, 30), at(80, 30)), (0xFFFFFF, BACK));
        assert!((0..100).any(|x| ![0xFFFFFF, BACK].contains(&at(x, 30))), "tepinya bergerigi");
    }

    #[test]
    fn see_through_pictures_show_the_background() {
        let mut canvas = canvas();
        // Sebagian di luar kanvas, dan itu dilewati.
        canvas.picture(-1, 0, 2, &[0xFFAA_BBCC, 0x00FF_FFFF, 0xFFAA_BBCC, 0xFF01_0203]);
        assert_eq!((canvas.pixels[0], canvas.pixels[100], canvas.pixels[1]), (BACK, 0x010203, BACK));
    }
}
