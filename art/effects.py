"""Efek 2D dan urutan langkah tingkah yang satu gambar per langkah, 10 langkah per detik. Tanpa Blender.

Tiap tingkah satu fungsi yang mengembalikan daftar (nomor pose, efek). Posenya ada di `cat.py`, dan bentuk efeknya
sama dengan `props` di `bake()`. Letaknya dalam piksel gambar 160 x 160.
"""
from math import cos, pi, radians, sin, sqrt, tau

import numpy as np

from bake import BLUE, GREY, INK, ORANGE, PINK, RED, WHITE, YELLOW

# ---------------------------------------------------------------- bentuk


def edged(color, lines, rim):
    """Garis dengan tepi putih setebal `rim`. Garisnya dilebarkan di sini, karena `rim` di `bake()` lambat untuk efek sebanyak ini."""
    return [(WHITE, [(points, start + rim, end + rim) for points, start, end in lines], 0), (color, lines, 0)]


def dot(x, y, radius):
    return [(x, y)] * 2, radius, radius


def oval(x, y, wide, tall, right=None):
    """Baris-baris mendatar. `right` memotong sisi kanannya, bergelombang seperti bekas gigitan."""
    lines = []
    for down in np.arange(-tall, tall + 0.01, 0.5):
        half = wide * sqrt(max(0, 1 - (down / tall) ** 2))
        end = x + half if right is None else min(x + half, right - 2 * abs(cos(0.75 * down)))
        if right is None or x - half < right - 2:
            lines.append(([(x - half, y + down), (end, y + down)], 0.4, 0.4))
    return lines


def heart(x, y, size):
    return [([(x + s * size * 0.45, y - size * 0.25), (x, y + size * 0.8)], size * 0.5, 0.6) for s in (-1, 1)]


def note(x, y):
    return [dot(x, y, 3.2), ([(x + 2.4, y), (x + 2.4, y - 12)], 1, 1), ([(x + 2.4, y - 12), (x + 7, y - 8)], 1.5, 1)]


def shine(x, y, size, color=YELLOW):
    arms = [([(x, y), (x + dx * size, y + dy * size)], size * 0.3, 0.3) for dx, dy in ((0, -1), (0, 1), (-0.8, 0), (0.8, 0))]
    return edged(color, arms, 1.7) if size else []


def puffs(lumps, color=WHITE):
    """Gumpalan bergaris hitam dari bulatan (x, y, jari-jari)."""
    return edged(INK, [dot(x, y, r + 1.3) for x, y, r in lumps], 1.4) + [(color, [dot(*lump) for lump in lumps], 0)]


def cloud(x, y, size, side=1):
    """Asap yang condong ke kiri (-1) atau ke kanan (1)."""
    lumps = ((0, 0, 1), (1.1, -0.35, 0.8), (0.9, 0.6, 0.65), (-0.8, 0.3, 0.55))
    return puffs([(x + side * size * dx, y + size * dy, size * r) for dx, dy, r in lumps])


def vein(x, y, size):
    """Tanda marah."""
    bends = [([(x + sx * size * (1 - 0.7 * sin(a)), y + sy * size * (1 - 0.7 * cos(a))) for a in np.linspace(0, pi / 2, 7)],
              size * 0.17, size * 0.17) for sx in (-1, 1) for sy in (-1, 1)]
    return edged(RED, bends, 2)


def scribble(x, y, phase):
    """Benang kusut."""
    thread = [(x + 17 * cos(3 * a + phase) * (0.75 + 0.25 * sin(5 * a)), y + 9.5 * sin(4 * a + 1.7 * phase)) for a in np.linspace(0, tau, 90)]
    return edged(INK, [(thread, 1.05, 1.05)], 1.7)


def rays(x, y, near, far, angles):
    ways = [(cos(radians(a)), sin(radians(a))) for a in angles]
    return edged(INK, [([(x + near * c, y + near * s), (x + far * c, y + far * s)], 1.2, 0.84) for c, s in ways], 1.5)


def arc(x, y, wide, tall, start, stop, color=INK):
    """Garis gerak yang melengkung, sudutnya dalam derajat."""
    points = [(x + wide * cos(a), y + tall * sin(a)) for a in np.linspace(radians(start), radians(stop), 9)]
    return edged(color, [(points, 0.4, 1.4)], 1.5)


def tear(x, y, size):
    return edged(BLUE, [([(x, y - 2.2 * size), (x, y)], 0.5, size)], 1.3)


def rain(x, y, size, t):
    """Awan mendung. Hujannya turun setelah awannya sebesar 1."""
    lumps = ((-17, 3, 8), (-7, -3, 11), (6, -4, 12), (17, 2, 9), (0, 5, 9))
    drops = []
    for k, dx in enumerate((-16, -5, 6, 17)):
        fall = (t * 3 + k * 5) % 15
        drops.append(([(x + dx - 0.24 * fall, y + 12 + fall), (x + dx - 1 - 0.3 * fall, y + 16 + fall)], 0.8, 1.3))
    return (edged(BLUE, drops, 1.2) if size == 1 else []) + puffs([(x + dx * size, y + dy * size, r * size) for dx, dy, r in lumps], GREY)


def battery(x, y, level, bolt=False):
    box = [([(x - 15, y - 7), (x + 15, y - 7), (x + 15, y + 7), (x - 15, y + 7), (x - 15, y - 7)], 1.5, 1.5),
           ([(x + 19, y - 2.5), (x + 19, y + 2.5)], 1.5, 1.5)]
    inside = [([(x - 14, y + k), (x + 14, y + k)], 3.8, 3.8) for k in np.arange(-5.5, 6, 2)]
    fill = [([(x - 11 + k, y - 3), (x - 11 + k, y + 3)], 1.5, 1.5) for k in np.arange(0, 22 * level + 0.1, 1.5)]
    out = [(WHITE, inside, 0), *edged(INK, box, 2), (RED if level < 0.3 else YELLOW, fill, 0)]
    if bolt:
        zigzag = lambda half, thick: [([(x + 2, y - half), (x - 3, y + 1), (x + 3, y - 1), (x - 2, y + half)], thick, thick)]
        out += [(WHITE, zigzag(9, 2.6), 0), (ORANGE, zigzag(8, 1.4), 0)]
    return out


def fish(x, y, size=1.0, left=1.0, rim=1.4):
    """Ikan yang dagingnya tinggal `left`: 1 utuh, 0 tulang saja."""
    at = lambda u, v: (x + u * size, y + v * size)
    line = lambda points, start, end: ([at(*p) for p in points], start * size, end * size)
    bones = [line([(-6, 0), (13, 0)], 1, 1), *[line([(u, -4.2), (u + 1.5, 0), (u, 4.2)], 0.9, 0.9) for u in (-1, 3.5, 8)],
             *[line([(13, 0), (19, v)], 1, 1.3) for v in (-4.5, 4.5)]]
    flesh = oval(*at(-2, 0), 15 * size, 6.6 * size, None if left == 1 else at(20 * left - 6, 0)[0])
    if left == 1:
        flesh += [line([(11, 0), (19, -5)], 1.4, 2.6), line([(11, 0), (19, 5)], 1.4, 2.6), line([(-3, -6), (3, -8)], 1.6, 0.8)]
    eye = [dot(*at(-11.2, -1.4), 1.2 * size)] if left else [line([(-13, -3.2), (-9.4, 0.4)], 0.6, 0.6), line([(-9.4, -3.2), (-13, 0.4)], 0.6, 0.6)]
    gill = line([(-6.4, -3.6), (-5.2, 0), (-6.4, 3.6)], 0.6, 0.6)
    return [*([(GREY, bones, 0)] if left < 1 else []), *edged(ORANGE, flesh, rim if left == 1 else 0.6 * rim),
            (WHITE, [dot(*at(-11, -1.4), 2.3 * size), gill], 0), (INK, eye, 0)]


def plate():
    ring = [(80 + 22 * cos(a), 139.6 + 5.2 * sin(a)) for a in np.linspace(0, tau, 40)]
    return [*edged(BLUE, oval(80, 140, 34, 10.5), 2.4), (WHITE, oval(80, 139, 29, 7.8), 0), (GREY, [(ring, 0.45, 0.45)], 0)]


def crumbs(x, y, spread, seed):
    dice = np.random.default_rng(seed)
    angles, far = np.radians(dice.uniform(195, 345, 9)), spread * dice.uniform(0.6, 1.1, 9)
    return edged(ORANGE, [dot(x + 1.35 * d * cos(a), y + d * sin(a), r) for a, d, r in zip(angles, far, dice.uniform(1, 2.1, 9))], 1.3)


# Garis tiap huruf di kotak 1 x 1, atasnya 0.
GLYPHS = {
    "A": [[(0, 1), (0.5, 0), (1, 1)], [(0.24, 0.66), (0.76, 0.66)]],
    "E": [[(0.85, 0), (0, 0), (0, 1), (0.85, 1)], [(0, 0.5), (0.7, 0.5)]],
    "H": [[(0, 0), (0, 1)], [(1, 0), (1, 1)], [(0, 0.5), (1, 0.5)]],
    "I": [[(0.5, 0), (0.5, 1)]],
    "K": [[(0, 0), (0, 1)], [(0.95, 0), (0.05, 0.55), (1, 1)]],
    "M": [[(0, 1), (0.08, 0), (0.5, 0.65), (0.92, 0), (1, 1)]],
    "N": [[(0, 1), (0, 0), (1, 1), (1, 0)]],
    "T": [[(0, 0), (1, 0)], [(0.5, 0), (0.5, 1)]],
    "U": [[(0, 0), *[(0.5 - 0.5 * cos(k * pi / 8), 0.55 + 0.45 * sin(k * pi / 8)) for k in range(9)], (1, 0)]],
    "Y": [[(0, 0), (0.5, 0.5), (1, 0)], [(0.5, 0.5), (0.5, 1)]],
    "!": [[(0.5, 0), (0.5, 0.68)], [(0.5, 1.02)] * 2],
    "?": [[*[(0.5 - 0.42 * cos(k * 1.5 * pi / 8), 0.3 - 0.28 * sin(k * 1.5 * pi / 8)) for k in range(9)], (0.5, 0.72)], [(0.5, 1.02)] * 2],
}


def title(word, x, y, size, thick, colors, grow, shift=lambda n: (0, 0), lean=0.0):
    """Huruf gendut bergaris hitam dengan tengah di (x, y). `grow` dan `shift`: besar dan geseran huruf ke-n."""
    widths = [size * {"I": 0.12, "!": 0.12, "?": 0.62}.get(c, 0.78) for c in word]
    gap = 2 * thick + 3.4
    left, letters = x - (sum(widths) + gap * (len(word) - 1)) / 2, []
    for n, (c, width) in enumerate(zip(word, widths)):
        scale, (dx, dy), angle = grow(n), shift(n), lean + 0.13 * (-1) ** n
        middle = left + width / 2 + dx, y + dy
        left += width + gap

        def place(u, v):
            u, v = scale * (u - 0.5) * size * 0.78, scale * (v - 0.5) * size
            return middle[0] + u * cos(angle) - v * sin(angle), middle[1] + u * sin(angle) + v * cos(angle)

        if scale:
            letters.append((colors[n % len(colors)], [[place(*p) for p in line] for line in GLYPHS[c]], thick * scale))
    layer = lambda extra: [(line, r + extra, r + extra) for _, lines, r in letters for line in lines]
    return edged(INK, layer(2.5), 1.5) + [(WHITE, layer(1.3), 0)] + [(color, [(line, r, r) for line in lines], 0) for color, lines, r in letters]


def pop(age):
    """Besar sesuatu yang muncul membal: belum ada, kebesaran, lalu pas."""
    return 0 if age < 0 else (0.55, 1.35, 0.9, 1.06)[age] if age < 4 else 1


# ---------------------------------------------------------------- urutan langkah


def shock():
    out = []
    for t in range(50):
        if t < 3:
            pose, fx = 0, title("!", 128, 40, 20, 3, (RED,), lambda n: pop(t))
        elif t < 26:  # Melayang, kakinya kelabakan.
            k = t - 3
            pose = 1 + k if k < 2 else 3 + (k - 2) % 4 if k < 22 else 7
            shadow = 24 if k in (0, 22) else 17
            fx = [(GREY, oval(80, 134, shadow, shadow / 5), 0)] if k < 3 or k > 20 else []
            if k < 4:
                size = (5, 6, 4.5, 2.5)[k]
                fx += edged(INK, [([(x, 126 - 2 * k), (x, 134 - k)], 1.3, 0.7) for x in (56, 68, 92, 104)], 1.5)
                fx += cloud(50 - 5 * k, 133, size, -1) + cloud(110 + 5 * k, 133, size, 1)
            if 2 <= k < 21:
                fx += title("NYAAA!!", 78, 141.4, 13, 2.2, (YELLOW, PINK, RED, YELLOW, PINK, RED, RED), lambda n: pop(k - 3 - n // 2),
                            lambda n: (3.6 * (min(n, 5) - 2.6) + 0.6 * (-1) ** (k + n), (-1) ** (k // 2 + n)))
                fx += rays(80, 76, 63, 73, (170, 187, 204, 24, 8) if k % 2 else (162, 179, 196, 16, 0))
        else:  # Mendarat, membeku, berkedip sekali, lalu melirik.
            k, fx = t - 26, []
            pose = 8 if k < 2 else 10 if k in (9, 10) else 9 if k < 14 else 11
            if k < 6:
                size = (4, 6.5, 6, 5, 3.5, 2)[k]
                fx += cloud(26 - 2.5 * k, 132 - k, size, -1) + cloud(134 + 2.5 * k, 132 - k, size, 1)
            if k < 2:
                fx += rays(80, 128, 62, 72, (172, 190, -10, 8))
            if 4 <= k < 14:
                fx += tear(48, 46 + 2.5 * k, 3.2)
            if k > 14:
                fx += edged(INK, [dot(60 + 13 * n, 36, 3.1 * pop(k - 15 - 2 * n)) for n in range(3) if k >= 15 + 2 * n], 1.8)
        out.append((pose, fx))
    return out


def greet():
    out = []
    for t in range(36):
        pose = t if t < 3 else 3 + (t - 3) % 4
        fx = title("HAI!", 80, 21.6, 17, 2.7, (PINK, YELLOW, BLUE, RED), lambda n: pop(t - 2 - 2 * n),
                   lambda n: (0, -4.5 * max(0, sin(t * tau / 8 - n * 0.9)) if t > 11 else 0))
        if t > 3:
            x = 108 + 6 * sin(pose * tau / 4)
            fx += arc(x, 71, 14, 14, -55, -5) + arc(x, 71, 19, 19, -48, -12)
        for x, late, size in ((140, 5, 6.5), (24, 10, 5.5), (131, 14, 4.5)):
            up = (t - late) % 14
            if t >= late and up < 9:
                fx += edged(PINK, heart(x + 2.5 * sin(up), 88 - 5.5 * up, size * min(1, up / 3 + 0.3) * (1 if up < 7 else 0.6)), 2)
        for k, (x, y) in enumerate(((30, 34), (133, 30), (20, 62))):
            if t > 8 and (t // 4 + k) % 3 == 0:
                fx += shine(x, y, (0, 4, 7, 4)[(t + k * 2) % 4])
        out.append((pose, fx))
    return out


def sulk():
    out = []
    for t in range(72):
        if t < 26:  # Melotot dan gemetar, asap keluar dari kuping.
            pose = t // 2 if t < 6 else 2 + t % 4
            fx = vein(103, 34, 2.2 * (t - 2) if t < 6 else (7, 9.5, 11, 9.5)[t % 4]) if t > 3 else []
            for late in (8, 11, 14):
                up = (t - late) % 9
                if t >= late:
                    for side in (-1, 1):
                        fx += cloud(80 + side * (46 + 2.6 * up), 57 - 3.4 * up, (2, 4, 5.5, 6.5, 6.5, 5.5, 4, 2.5, 1)[up], side)
            if t > 14:
                fx += rays(80, 84, 47, 53, (168, 180, 192, -12, 0, 12) if t % 2 else (174, 186, -6, 6))
        elif t < 32:  # Balik badan.
            turn = -30 * (t - 26)
            pose, fx = 6 + (t - 26) // 2, vein(103, 34, 9) + arc(80, 122, 44, 13, 200 + turn, 260 + turn, GREY)
        elif 44 <= t < 56:  # Melirik.
            k = t - 44
            pose = 13 + k // 2 % 2
            fx = title("HUH!", 44, 29, 13, 2.1, (RED,), lambda n: pop(k - 1 - n), lambda n: ((-1) ** k * 0.5, 0)) + vein(116, 38, (7, 9)[k % 2])
        else:  # Memunggungi, ekornya menghentak.
            pose, fx = 9 + t // 2 % 4, scribble(80, 31, (t - 32) // 2 * 0.9)
            if pose == 12:
                fx += rays(38, 126, 7, 13, (120, 165, 210, 255)) + (cloud(26, 134, 3.5, -1) if t % 2 else [])
        out.append((pose, fx))
    return out


def hungry():
    out = []
    for t in range(24):
        fx = plate()
        if t < 10:  # Baterainya tipis dan perutnya bunyi.
            pose = 0
            fx += battery(80, 24, 0.08) if t % 4 < 3 else []
            fx += edged(INK, [([(x + s * 1.8 * sin(u * 2.2 + t), 100 + 4 * u) for u in np.arange(0, 6.1, 0.5)], 0.9, 0.9) for x, s in ((43, 1), (36, -1))], 1.5)
        else:  # Kebayang ikan sampai ngiler.
            k = t - 10
            pose = 1 + k // 3 % 3
            fx += battery(34, 36, 0.08) if k % 4 < 3 else []
            if k > 1:
                fx += puffs([(97, 51, 3.2), (93, 58, 2)])
            if k > 2:
                fx += puffs([(93, 29, 11), (108, 22, 14), (124, 27, 12), (112, 33, 12), (136, 32, 7.5)]) + fish(110, 27 + 1.5 * sin(k), 0.95, rim=0)
            if k > 3:
                y = 100 + 3 * (k % 7)
                fx += edged(BLUE, [([(89, y - 5), (89, y)], 0.5, 2.3)], 1.4)
        out.append((pose, fx))
    return out


def eat():
    out = []
    for t in range(48):
        fx = plate()
        if t < 8:  # Dicas, dan ikannya jatuh ke piring.
            pose = t // 2 % 2
            fx += fish(80, 137 - (22, 11, 3, 0, 0, 0, 0, 0)[t]) + battery(80, 22, min(1, 0.15 + t * 0.14), True)
            for n, (x, y) in enumerate(((36, 74), (126, 66), (28, 104), (133, 96))):
                fx += shine(x, y, (3, 8, 6, 0)[(t + n) % 4])
        elif t < 38:  # Tiga gigitan.
            bite, k = divmod(t - 8, 10)
            pose = 2 + 3 * bite + (0 if k < 3 else 1 + k // 2 % 2)
            fx += fish(80, 137, left=(1, 0.72, 0.36, 0)[bite + (k > 0)])
            if k < 5:
                fx += crumbs(80, 127, 11 + 9 * k, bite * 10 + 3)
            if k < 2:
                fx += rays(80, 124, 36, 45, (182, 200, 340, 358))
            if k > 2:
                (x, y), colors = (((58, 26), (PINK, YELLOW)), ((102, 26), (BLUE, PINK)), ((62, 25), (YELLOW, BLUE)))[bite]
                fx += title("NYAM", x, y, 14, 2.3, colors, lambda n: pop(k - 3 - n), lambda n: (0, -2.5 * ((k + n) % 2)), -0.12 if x < 80 else 0.12)
                fx += arc(80, 88, 40, 26, 160, 176) + arc(80, 88, 40, 26, 4, 20) if k % 2 else []
        else:  # Jilat bibir.
            k = t - 38
            pose = 11 + (0, 1, 1, 2)[k // 2 % 4]
            fx += fish(80, 137, left=0) + shine(107, 131, (2, 6, 8, 5)[k % 4])
            for x, late in ((34, 0), (127, 2), (46, 5), (118, 6)):
                up = k - late
                if up >= 0:
                    fx += edged(PINK, heart(x + 2 * sin(up), 74 - 5 * up, (3, 5, 6.5, 6.5, 6, 6, 5, 4, 3, 2)[up]), 2)
        out.append((pose, fx))
    return out


def smug():
    out = []
    for t in range(48):
        pose = (0, 0, 0, 0, 0, 1, 1, 1, 2, 2, 2)[t] if t < 11 else 3 + (t - 11) // 2 % 4
        fx = shine(60, 60, (3, 8, 11, 7, 3)[t - 6]) if 6 <= t < 11 else []
        if t > 11:
            k = t - 12
            fx = title("NYEHEHE", 80, 24, 11, 2, (YELLOW, PINK, YELLOW, BLUE, YELLOW, PINK, YELLOW), lambda n: pop(k - 2 * n),
                       lambda n: (0.8 * (-1) ** (k + n), -3 * max(0, sin(k * 1.57 - n))))
            if k % 2:  # Bahunya terguncang.
                fx += arc(80, 104, 38, 16, 158, 178) + arc(80, 104, 38, 16, 2, 22) + arc(80, 104, 43, 19, 160, 176) + arc(80, 104, 43, 19, 4, 20)
        out.append((pose, fx))
    return out


def goofy():
    out = []
    for t in range(48):
        pose, fx = 0 if t < 4 else 1 + (t - 4) // 2 % 5, []
        if t > 5:
            if t % 4 < 2:  # Cakarnya digoyang.
                fx += arc(121, 88, 25, 24, -100, -70) + arc(121, 88, 25, 24, 20, 48) + arc(121, 88, 30, 29, -96, -74) + arc(121, 88, 30, 29, 24, 44)
            for n, (x, y, color) in enumerate(((30, 40, YELLOW), (134, 42, PINK), (26, 82, BLUE))):
                if (t // 4 + n) % 3 == 0:
                    fx += shine(x, y, (0, 5, 9, 6)[(t + n) % 4], color)
            for x, late, color in ((104, 6, BLUE), (44, 15, PINK)):
                up = (t - late) % 18
                if t >= late and up < 13:
                    fx += edged(color, note(x + 3 * sin(up * 0.8), 44 - 2.28 * up), 2)
        out.append((pose, fx))
    return out


def huh():
    out = []
    for t in range(60):
        k = t - 14
        if k < 0:
            pose = 1 if t in (6, 7) else 0
        else:
            pose = 2 if k < 2 else (3, 4, 3)[k // 2 % 3] if k < 26 else 5 if k < 28 else 6
        fx = []
        if k >= 2:
            fx = title("HUH?", 80, 24, 18, 2.8, (BLUE, YELLOW, PINK, RED), lambda n: pop(k - 2 - n), lambda n: (0, -3.5 * max(0, sin(t * 0.9 - n))))
        if 2 <= k < 7:
            fx += rays(80, 86, 45 + 2 * k, 53 + 3 * k, (165, 182, 199, -19, -2, 15))
        out.append((pose, fx))
    return out


def beg():
    out = []
    for t in range(60):
        pose = t // 4 if t < 12 else 3 + (t - 12) // 2 % 4
        fx = rain(80, 25, min(1, pop(t - 16)), t) if t > 15 else []
        for x, late in ((60, 10), (100, 15)):  # Air matanya menggenang, lalu jatuh.
            k = (t - late) % 14
            if t >= late and k < 12:
                fx += tear(x, 100 + max(0, k - 5) * 4.5, min(3.4, 0.8 + 0.6 * k))
        out.append((pose, fx))
    return out


def tail():
    out = []
    for t in range(72):
        if t < 48:
            pose, turn = t % 8, -t * 45
            fx = arc(80, 134, 50, 14, turn, turn + 70, WHITE) + arc(80, 134, 50, 14, turn + 180, turn + 250, WHITE)
            for late in range(3):  # Debu di belakang kaki.
                up = (t - late * 2) % 6
                a = radians(turn + 240 + up * 45)
                fx += cloud(80 + 52 * cos(a), 137 + 12 * sin(a) - 2 * up, (2.5, 4.2, 4.6, 3.6, 2.4, 1)[up], 1 if cos(a) > 0 else -1)
        else:  # Pusing sebentar, lalu bengong.
            k = t - 48
            pose = 8 + min(3, k // 5)
            if k < 13:
                swirl = [(80 + (2 + 1.1 * a) * cos(a + k * 0.7), 27 + 0.55 * (2 + 1.1 * a) * sin(a + k * 0.7)) for a in np.arange(0, 13, 0.3)]
                fx = edged(INK, [(swirl, 1.2, 1.2)], 1.6)
            else:
                fx = title("?", 118, 36, 18, 2.6, (PINK,), lambda n: pop(k - 13), lambda n: (0, -2 * sin(k * 0.8)))
        out.append((pose, fx))
    return out


def wink():
    out = []
    for t in range(18):
        fx = shine(122, 56, (3, 8, 10.5, 9, 7, 4, 2)[t - 1]) if 1 <= t < 8 else []
        if t > 2:
            up = t - 3
            size = (2, 4.5, 7.5, 7, 7, 7, 7, 7, 6.5, 6, 5.5, 5, 4, 3, 2)[up]
            fx += edged(PINK, heart(114 + 1.6 * up + 2 * sin(up * 0.8), 74 - 3.4 * up, size), 2)
        out.append(((1, 2, 3, 3, 3, 3, 3, 3, 3, 4, 4, 5, 0, 0, 0, 0, 0, 0)[t], fx))
    return out


def close():
    # Titik di gambar 360 px yang dipanggang di 440 px, dalam satuan 160 px milik `bake()`.
    at = lambda x, y: ((x + 40) / 2.75, (y + 40) / 2.75)
    poses = [*range(10), 9, 9, *[10, 11, 12] * 4, 13, 14, 13, 15, 16, *[17] * 8, 18, 19, 20, 21, 20, 21, 20, 21, 20, 19, 9, 9, *range(22, 27)]
    out = []
    for t, pose in enumerate(poses):
        fx = []
        if 10 <= pose < 13:  # Napasnya waktu mengendus.
            size, far = (2.5, 4.5, 6)[t % 3], 7 * (t % 3)
            fx = cloud(*at(96 - far, 318), size, -1) + cloud(*at(262 + far, 318), size, 1)
        elif 15 <= pose < 19:
            fx = title("?", *at(48, 64), 21, 3.2, (YELLOW,), lambda n: pop(t - poses.index(15)), lambda n: (0, -2 * sin(t)))
        elif 19 <= pose < 22:
            fx = title("TUK", *at(74, 314), 10, 1.9, (PINK, YELLOW, BLUE), lambda n: pop(t - poses.index(20) - n), lambda n: (0, -2 * ((t + n) % 2)))
            if pose == 20:
                fx += rays(*at(312, 300), 20, 24, (-100, -78, -56, 130, 148))
        out.append((pose, fx))
    return out
