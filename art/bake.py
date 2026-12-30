"""Kecilkan render nomor bahan jadi gambar 1 byte per piksel, lalu padatkan. Cuma butuh numpy.

python art/bake.py padat target/gambar art/cat.bin
python art/bake.py buka art/cat.bin target/gambar
"""
import math
import os
import re
import struct
import sys
import zlib

import numpy as np

SIZE = 160
OUTLINE = 4.0

with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../src/poses.rs"), encoding="utf-8") as _file:
    _source = _file.read()
# Urutan pose dan nomor bahan, misalnya CODE["SIT"] dan CODE["WHITE"].
CODE = {name: int(value) for name, value in re.findall(r"pub const (\w+): \w+ = (\d+);", _source)}
CODE |= {name: (int(x), int(y)) for name, x, y in re.findall(r"(\w+): \(i32, i32\) = \((\d+), (\d+)\)", _source)}
PAIRS = [(CODE[a], CODE[b]) for a, b in re.findall(r"^    \((\w+), (\w+)\),", _source, re.M)]
CLEAR, WHITE, FUR, EYE, INK, YELLOW, PINK, GREY, BLUE, FOLD, RED, ORANGE = (
    CODE[n] for n in "CLEAR WHITE FUR EYE INK YELLOW PINK GREY BLUE FOLD RED ORANGE".split())
KINDS = 12
LOOKUP = {}
for _i, (_a, _b) in enumerate(PAIRS):
    LOOKUP[_a, _b] = (_i, False)
    LOOKUP[_b, _a] = (_i, True)
SOLID = {a: LOOKUP[a, b] for b, a in reversed([(b, a) for a, b in PAIRS] + PAIRS)}


def near(mask, radius):
    """Berapa piksel `mask` yang ada dalam jarak `radius` dari tiap piksel."""
    n = mask.shape[0]
    axis = np.minimum(np.arange(n), n - np.arange(n))
    disc = np.hypot(axis[:, None], axis[None, :]) <= radius
    return np.fft.irfft2(np.fft.rfft2(mask.astype(np.float32)) * np.fft.rfft2(disc.astype(np.float32)), s=mask.shape)


def grow(mask, radius):
    """Lebarkan `mask` sejauh `radius` piksel ke semua arah."""
    return near(mask, radius) > 0.5


def strokes(items, n):
    """Garis tebal di gambar n x n. Tiap garis: titik-titik, tebal awal, tebal akhir (satuan piksel akhir)."""
    mask = np.zeros((n, n), bool)
    zoom = n / SIZE
    for points, start, end in items:
        last = max(len(points) - 1, 1)
        for i in range(last):
            a, b = np.array(points[i], float), np.array(points[min(i + 1, len(points) - 1)], float)
            ra, rb = start + (end - start) * i / last, start + (end - start) * (i + 1) / last
            pad = max(ra, rb) + 1
            low = np.clip(((np.minimum(a, b) - pad) * zoom).astype(int), 0, n)
            high = np.clip(((np.maximum(a, b) + pad) * zoom).astype(int) + 1, 0, n)
            y, x = np.mgrid[low[1]:high[1], low[0]:high[0]]
            x, y = (x + 0.5) / zoom, (y + 0.5) / zoom
            along = b - a
            t = np.clip(((x - a[0]) * along[0] + (y - a[1]) * along[1]) / max(along @ along, 1e-9), 0, 1)
            near = np.hypot(x - a[0] - t * along[0], y - a[1] - t * along[1]) <= ra + (rb - ra) * t
            mask[low[1]:high[1], low[0]:high[0]] |= near
    return mask


def bake(ids, fold, size=SIZE, props=(), outline=OUTLINE):
    """`ids` nomor bahan dan `fold` letak garis lipatan di bulu, keduanya persegi dan beberapa kali lebih besar dari `size`.

    `props` benda 2D di atas kucing: warna, garis-garisnya, dan tebal garis putih di sekelilingnya.
    """
    step = ids.shape[0] // size
    ids = np.where(grow(ids > 0, outline * ids.shape[0] / SIZE) & (ids == 0), WHITE, ids)
    for color, items, rim in props:
        shape = strokes(items, ids.shape[0])
        if rim:
            ids[grow(shape, rim * ids.shape[0] / SIZE)] = WHITE
        ids[shape] = color
    blocks = lambda a: a.reshape(size, step, size, step).swapaxes(1, 2).reshape(size, size, -1)
    ids, fold = blocks(ids), blocks(fold)
    share = np.stack([(ids == m).mean(-1) for m in range(KINDS)], -1)
    order = np.argsort(-share, -1, kind="stable")
    first, second = order[..., 0], order[..., 1]
    top, next_ = np.take_along_axis(share, order[..., :2], -1).transpose(2, 0, 1)
    out = np.zeros((size, size), np.uint8)
    for a in np.unique(first):
        for b in range(KINDS):
            where = (first == a) & (second == b) & (next_ > 0.02)
            if a != b and (a, b) in LOOKUP and where.any():
                pair, flipped = LOOKUP[a, b]
                mix = np.rint(15 * next_[where] / (top + next_)[where]).astype(np.uint8)
                out[where] = pair << 4 | (15 - mix if flipped else mix)
        # Satu bahan saja, atau pasangan yang tidak ada di daftar.
        known = np.isin(second, [b for b in range(KINDS) if (a, b) in LOOKUP]) & (next_ > 0.02)
        where = (first == a) & ~known
        pair, flipped = SOLID[a]
        out[where] = pair << 4 | (15 if flipped else 0)
        if a == FUR:
            part = ids == FUR
            tone = (fold * part).sum(-1) / np.maximum(part.sum(-1), 1)
            out[where] = (LOOKUP[FUR, FOLD][0] << 4 | np.rint(15 * tone).astype(np.uint8))[where]
    return out


def bake_close(ids, fold, props, distance):
    """Kucing yang nempel ke layar, dari render 1440 x 1440. `distance` jaraknya ke kamera. Hasilnya 360 x 360."""
    # Garis luarnya setebal kucing biasa waktu jauh, dan menebal pelan-pelan waktu mendekat.
    outline = (1.8 + 1.4 * (386 - distance) / 300) * 1440 / 1760
    # Tepi kosong 160 di render, yaitu 40 di hasilnya, supaya `grow` tidak menyambung dari pinggir ke pinggir seberang.
    whole = bake(np.pad(ids, 160), np.pad(fold, 160), 440, props, outline)
    picture = whole[40:400, 40:400]
    assert np.count_nonzero(picture) == np.count_nonzero(whole), "ada yang terpotong di tepi gambar"
    return picture


COLORS = {WHITE: 0xFFFFFF, INK: 0x101010, YELLOW: 0xFFD24A, PINK: 0xFF7A9C, GREY: 0x9AA3B2, BLUE: 0x5BB8FF, RED: 0xF2453D, ORANGE: 0xF08A3C}
FURS = {  # Bulu, garis lipatan, mata.
    "Hitam": (0x0B0B0D, 0x5A5A63, 0xF2B430),
    "Oranye": (0xE8873A, 0xB05A1C, 0x4A2410),
    "Abu": (0x828C9D, 0x59616F, 0xFFD65A),
    "Putih": (0xE8E9F0, 0xB0B3C2, 0xC98A10),
    "Krem": (0xF0D8B0, 0xC9A673, 0x7A4E1A),
    "Cokelat": (0x68432D, 0x9C7355, 0xFFC94A),
}


def paint(baked, fur, background):
    """Ubah hasil bake jadi gambar RGB di atas warna latar."""
    rgb = lambda c: np.array([c >> 16 & 255, c >> 8 & 255, c & 255], np.float32)
    coat, fold, eye = FURS[fur]
    colors = {k: rgb(v) for k, v in {**COLORS, FUR: coat, FOLD: fold, EYE: eye, CLEAR: background}.items()}
    table = np.stack([(colors[a] * (15 - m) + colors[b] * m) / 15 for a, b in PAIRS for m in range(16)])
    return np.rint(table[baked]).astype(np.uint8)


def png(image):
    """Isi file PNG dari gambar RGB atau RGBA."""
    height, width, channels = image.shape
    chunk = lambda t, b: struct.pack(">I", len(b)) + t + b + struct.pack(">I", zlib.crc32(t + b))
    rows = b"".join(b"\0" + row.tobytes() for row in image)
    header = struct.pack(">IIBBBBB", width, height, 8, {3: 2, 4: 6}[channels], 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b"")


def save_png(path, image):
    with open(path, "wb") as file:
        file.write(png(image))


def shrink(baked, fur, size):
    """Ubah hasil bake yang persegi jadi `size` x `size` piksel RGBA dengan latar transparan."""
    black, white = (paint(baked, fur, c).astype(np.float64) for c in (0, 0xFFFFFF))
    alpha = 255 - (white - black).mean(-1, keepdims=True)
    # Seberapa banyak tiap piksel asal ikut di satu piksel hasil.
    n = baked.shape[0]
    edges = np.arange(size + 1) * n / size
    cover = np.clip(np.minimum(edges[1:, None], np.arange(n) + 1) - np.maximum(edges[:-1, None], np.arange(n)), 0, 1) * size / n
    full = np.einsum("yi,xj,ijc->yxc", cover, cover, np.concatenate([black, alpha], -1), optimize=True)
    # Warnanya dibagi alpha supaya garis luar yang setengah transparan tetap putih.
    full[..., :3] *= 255 / np.maximum(full[..., 3:], 1)
    return np.rint(np.clip(full, 0, 255)).astype(np.uint8)


def pack(pictures):
    """Isi `cat.bin`: letak tiap gambar (u32), dihitung dari akhir tabel, lalu pasangan (panjang, nilai).

    Gambar yang sama persis memakai letak yang sama.
    """
    places, offsets, body = {}, [], bytearray()
    for picture in pictures:
        flat = np.asarray(picture, np.uint8).ravel()
        key = flat.tobytes()
        if key not in places:
            places[key] = len(body)
            at = np.arange(flat.size)
            new = np.r_[True, flat[1:] != flat[:-1]]
            # Panjangnya 1 byte, jadi deretan dipotong tiap 255.
            starts = np.flatnonzero((at - np.maximum.accumulate(np.where(new, at, 0))) % 255 == 0)
            body += np.stack([np.diff(starts, append=flat.size), flat[starts]], 1).astype(np.uint8).tobytes()
        offsets.append(places[key])
    return struct.pack(f"<{len(offsets)}I", *offsets) + bytes(body)


def unpack(data, count):
    """Kebalikan `pack`: `count` gambar persegi."""
    offsets = struct.unpack_from(f"<{count}I", data)
    body = np.frombuffer(data, np.uint8, offset=4 * count)
    # Tiap gambar berakhir di awal gambar berikutnya.
    starts = sorted(set(offsets))
    ends = dict(zip(starts, starts[1:] + [body.size]))
    pictures = []
    for start in offsets:
        lengths, values = body[start:ends[start]].reshape(-1, 2).T
        flat = np.repeat(values, lengths)
        side = math.isqrt(flat.size)
        pictures.append(flat.reshape(side, side))
    return pictures


def save_ico(path, images):
    pictures = [png(image) for image in images]
    data, at = struct.pack("<HHH", 0, 1, len(images)), 6 + 16 * len(images)
    for image, picture in zip(images, pictures):
        side = image.shape[0] % 256  # 0 berarti 256.
        data += struct.pack("<BBBBHHII", side, side, 0, 0, 1, 32, len(picture), at)
        at += len(picture)
    with open(path, "wb") as file:
        file.write(data + b"".join(pictures))


if __name__ == "__main__":
    mode, source, target = sys.argv[1:]
    names = [f"{i:03}.npy" for i in range(CODE["COUNT"])]
    if mode == "padat":
        pictures = [np.load(os.path.join(source, name)) for name in names]
        data = pack(pictures)
        assert all(map(np.array_equal, unpack(data, len(pictures)), pictures)), "hasil buka beda dari aslinya"
        with open(target, "wb") as file:
            file.write(data)
    elif mode == "buka":
        os.makedirs(target, exist_ok=True)
        with open(source, "rb") as file:
            for name, picture in zip(names, unpack(file.read(), len(names))):
                np.save(os.path.join(target, name), picture)
    else:
        sys.exit(f"perintah tidak dikenal: {mode}")
