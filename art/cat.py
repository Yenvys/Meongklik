"""Model kucing dan rendernya.

blender -b --factory-startup -P art/cat.py -- contoh art/contoh.png
blender -b --factory-startup -P art/cat.py -- gambar target/gambar [awal] [akhir]
blender -b --factory-startup -P art/cat.py -- ikon art/meongklik.ico

`gambar` menulis satu .npy per gambar. Padatkan jadi `art/cat.bin` dengan `python art/bake.py padat target/gambar art/cat.bin`.
Kalau yang dirender cuma sebagian, isi dulu foldernya dengan `python art/bake.py buka art/cat.bin target/gambar`, karena `padat`
membaca semua gambar dari sana.
"""
import math
import os
import sys
import tempfile
from dataclasses import dataclass, replace
from functools import cache
from itertools import groupby

import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import effects
from bake import BLUE, CODE, EYE, FOLD, FUR, FURS, GREY, INK, PINK, SIZE, WHITE, YELLOW, bake, bake_close, grow, near, paint, save_ico, save_png, shrink
from effects import heart, note

SCALE = 6  # Piksel render per piksel gambar.
TILT = math.asin(0.3)  # Kamera melihat sedikit dari atas.
GROUND = (80, 130)  # Letak titik (0, 0, 0) di gambar.


def P(side, up, front):
    """Titik di badan kucing. Satuan piksel gambar, kucing menghadap kamera di arah 0."""
    return Vector((side, -front, up))


@dataclass
class Rig:
    rear: tuple = (0, 25, -20)
    chest: tuple = (0, 26, 7)
    fat: float = 12
    hips: float = 6  # Pelebaran pinggul ke kiri dan kanan.
    slim: float = 13  # Tebal dada.
    head: tuple = (0, 50, 13)
    nod: tuple = (0, 0, 0)  # Putaran kepala dalam derajat: menunduk, menoleh, miring.
    paws: tuple = ((-7.5, 5, 11), (7.5, 5, 11), (-8, 5, -22), (8, 5, -22))
    tail: tuple = ((0, 30, -28), (0, 38, -39), (0, 54, -45), (0, 74, -42))
    # Salah satu dari `EYES`, atau tidur, senang, pusing, marah, sayu, licik. Kalau kiri dan kanan beda: dua nama.
    eyes: str | tuple = "buka"
    pupil: tuple = (0, 0, 0, 0)  # Geseran bola mata kiri lalu kanan. Untuk mata memelas, geseran kilaunya.
    mouth: float = 0
    tongue: float = 0  # Lidah menjulur keluar mulut.
    grin: float = 0  # Seringai dengan gigi.
    pout: float = 0  # Bibir melengkung ke bawah.
    nose: float = 0  # Hidung dan garis mulut, cuma kelihatan dari dekat.
    cheek: float = 0  # Pipi menggembung.
    blush: float = 0  # Rona di pipi.
    ear: float = 0  # Kedutan telinga kanan.
    droop: float = 0  # Telinga turun ke samping.
    spin: tuple = (0, 0)  # Jungkir dalam derajat, dan tinggi porosnya.
    lift: float = 0
    dir: int = 0
    puff: float = 1  # Tebal ekor.
    spikes: float = 0  # Bulu berdiri di punggung dan ekor.
    free: tuple = ()  # Kaki yang terangkat dekat muka. Tidak dilebur supaya tidak lengket.
    pads: tuple = ()  # Kaki yang bantalannya kelihatan.
    aim: float = 0  # Arah bantalan itu ke atas, dalam derajat.
    shaka: float | None = None  # Putaran cakar 🤙 di kaki kanan depan, dalam radian.


# Ekor berdiri yang miring ke samping, untuk kucing yang menghadap atau membelakangi kamera.
SIDE_TAIL = ((5, 30, -26), (16, 34, -36), (30, 43, -38), (34, 61, -36))
SITTING = Rig(rear=(0, 15, -6), chest=(0, 30, 2), fat=14, hips=9, slim=13, head=(0, 51, 8),
              paws=((-6, 5, 12), (6, 5, 12), (-15, 5, 5), (15, 5, 5)), tail=((10, 10, -12), (25, 6, -13), (37, 9, -11), (42, 19, -9)))
LYING = Rig(rear=(0, 14, -17), chest=(0, 13, 4), fat=14, head=(0, 22, 18), paws=((-8, 5, 25), (8, 5, 25), (-11, 5, -16), (11, 5, -16)),
            tail=((0, 10, -28), (-20, 5, -33), (-30, 4, -17), (-26, 4, 3)), eyes="tidur", dir=3)
# Ekor duduk di sisi lain, supaya kaki kanan yang terangkat kelihatan.
AWAY = tuple((-x, up, z) for x, up, z in SITTING.tail)
# Mata terbuka: lebar, tinggi, dan jarak cincinnya dari bulu.
EYES = {"buka": (5, 5.4, 0.3), "bulat": (6.4, 7, 0.3), "setengah": (5, 2.2, 0.3), "memelas": (7.4, 8, 0.6), "kosong": (4.6, 6.2, 1.0),
        "kaget": (6.4, 7, 0.6), "juling": (6, 6.6, 0.6)}


# ---------------------------------------------------------------- bentuk dasar

@cache
def ball(detail=3):
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=detail, radius=1)
    obj = bpy.context.object
    found = np.array([v.co for v in obj.data.vertices]), np.array([p.vertices for p in obj.data.polygons])
    bpy.data.objects.remove(obj)
    return found


@cache
def material(number):
    """Memancarkan nomor bahan di kanal merah dan jarak dari kamera di kanal hijau."""
    mat = bpy.data.materials.new(f"bahan{number}")
    mat.use_nodes = True
    nodes, links = mat.node_tree.nodes, mat.node_tree.links
    nodes.clear()
    out, glow = nodes.new("ShaderNodeOutputMaterial"), nodes.new("ShaderNodeEmission")
    mix = nodes.new("ShaderNodeCombineXYZ")
    mix.inputs[0].default_value = number / 16
    links.new(nodes.new("ShaderNodeCameraData").outputs["View Z Depth"], mix.inputs[1])
    links.new(mix.outputs[0], glow.inputs["Color"])
    links.new(glow.outputs[0], out.inputs["Surface"])
    return mat


def add(vertices, faces, number, parent, smooth=0, voxel=0):
    mesh = bpy.data.meshes.new("bagian")
    mesh.from_pydata(np.asarray(vertices).tolist(), [], np.asarray(faces).tolist())
    mesh.shade_smooth()
    mesh.materials.append(material(number))
    obj = bpy.data.objects.new("bagian", mesh)
    bpy.context.collection.objects.link(obj)
    obj.parent = parent
    if voxel:
        fuse = obj.modifiers.new("satukan", "REMESH")
        fuse.mode, fuse.voxel_size, fuse.use_smooth_shade = "VOXEL", voxel, True
    if smooth:
        soft = obj.modifiers.new("haluskan", "SMOOTH")
        soft.factor, soft.iterations = 0.5, smooth
    return obj


def blobs(items, number, parent, smooth=6, voxel=0.9):
    """Gabungkan bola (titik, jari-jari) jadi satu bentuk halus. Jari-jari boleh tiga angka."""
    unit, faces = ball()
    vertices = [unit * np.array(r if isinstance(r, (tuple, list)) else (r,) * 3) + np.array(at) for at, r in items]
    faces = [faces + i * len(unit) for i in range(len(items))]
    return add(np.concatenate(vertices), np.concatenate(faces), number, parent, smooth, voxel)


def tube(points, radii, gap=1.0):
    """Bola berjajar di sepanjang kurva halus lewat semua titik."""
    points = [Vector(p) for p in points]
    ends = [points[0] * 2 - points[1], *points, points[-1] * 2 - points[-2]]
    out = []
    for i in range(len(points) - 1):
        a, b, c, d = ends[i:i + 4]
        steps = max(2, int((c - b).length / gap))
        for k in range(steps + (i == len(points) - 2)):
            t = k / steps
            at = 0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3)
            along = (i + t) / (len(points) - 1) * (len(radii) - 1)
            j = min(int(along), len(radii) - 2)
            out.append((at, radii[j] + (radii[j + 1] - radii[j]) * (along - j)))
    return out


# ---------------------------------------------------------------- peleburan


def fuse(items, smooth, extra=None):
    """Lebur semua bola jadi satu permukaan mulus: titik dan sisinya. `extra` hasil lebur sebelumnya."""
    unit, faces = ball(2)  # Cukup kasar, karena hasilnya dihaluskan lagi.
    unit = unit * 1.03  # Bola kasar lebih kecil dari bola aslinya.
    vertices = np.concatenate([unit * r + np.array(at) for at, r in items])
    faces = np.concatenate([faces + i * len(unit) for i in range(len(items))])
    if extra:
        halves = np.concatenate([extra[1][:, [0, 1, 2]], extra[1][:, [0, 2, 3]]])
        faces = np.concatenate([faces, halves + len(vertices)])
        vertices = np.concatenate([vertices, extra[0]])
    obj = add(vertices, faces, FUR, None, smooth, 1.0)
    bpy.context.view_layer.update()
    mesh = obj.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
    points, quads = np.empty(len(mesh.vertices) * 3), np.empty(len(mesh.loops), np.int32)
    mesh.vertices.foreach_get("co", points)
    mesh.loops.foreach_get("vertex_index", quads)
    assert len(quads) == 4 * len(mesh.polygons)
    bpy.data.objects.remove(obj)
    return points.reshape(-1, 3), quads.reshape(-1, 4)


# ---------------------------------------------------------------- bagian kucing


def build(rig):
    root = bpy.data.objects.new("kucing", None)
    bpy.context.collection.objects.link(root)
    pivot = Matrix.Translation((0, 0, rig.spin[1]))
    root.matrix_world = (Matrix.Translation((0, 0, rig.lift)) @ Matrix.Rotation(math.radians(rig.dir * 22.5), 4, "Z")
                         @ pivot @ Matrix.Rotation(math.radians(rig.spin[0]), 4, "X") @ pivot.inverted())
    head = bpy.data.objects.new("kepala", None)
    bpy.context.collection.objects.link(head)
    head.parent = root
    down, turn, lean = (math.radians(a) for a in rig.nod)
    # Dari samping, kepala menoleh sedikit ke kamera supaya mukanya kelihatan.
    turn -= math.radians(8) * math.sin(math.radians(rig.dir * 22.5))
    pose = (Matrix.Translation(P(*rig.head)) @ Matrix.Rotation(turn, 4, "Z") @ Matrix.Rotation(down, 4, "X")
            @ Matrix.Rotation(lean, 4, "Y"))
    head.matrix_local = pose

    # Badan, leher, dan kepala dilebur dulu dengan lekukan lebar, baru ditambah telinga, kaki, dan ekor.
    rear, chest = P(*rig.rear), P(*rig.chest)
    core = tube([chest, P(*rig.head)], [rig.slim, 14.5], 2) + tube([rear.lerp(chest, 0.6) + P(0, 3, 0), P(*rig.head)], [rig.slim, 14], 2)
    for wide in np.linspace(-1, 1, 5):
        # Badan lebar, sedikit menyempit ke dada.
        core += tube([rear + P(wide * rig.hips, 0, 0), chest + P(wide * rig.hips * 0.5, 0, 0)], [rig.fat, rig.slim], 2)
    core += [(pose @ P(x, 0, 0), 18.5) for x in (-3, 0, 3)]
    core += [(pose @ P(x, -7, 11), 8.5) for x in (-3, 0, 3)]  # Moncong kecil.
    if rig.cheek:
        core += [(pose @ P(x, -7, 7), 7 + rig.cheek) for x in (-12, -9, 9, 12)]
    core = fuse(core, 30)

    parts, loose = tube([P(*p) for p in rig.tail], [r * rig.puff for r in (6.5, 4.8, 3.9, 3.1)]), []
    for side in (-1, 1):
        tip, down = rig.ear if side > 0 else 0, rig.droop
        ear = tube([P(side * 11, 7, -2), P(side * (15 + 6 * down), 19 - 5 * down, -2 - 2 * down),
                    P(side * (18 + 12 * down) + tip, 31 - 14 * down, -2 - 5 * down)], [11, 6.6, 2], 0.7)
        parts += [(pose @ at, r) for at, r in ear]
    for i, paw in enumerate(rig.paws):
        side = -1 if i % 2 == 0 else 1
        hip = P(side * 6, rig.chest[1] - 3, rig.chest[2] + 2) if i < 2 else P(side * 7, rig.rear[1] - 3, rig.rear[2] - 1)
        leg = tube([hip, hip.lerp(P(*paw), 0.5), P(*paw), P(*paw) + P(0, 0, 1.5)], [9, 7.5, 6.2, 6])
        if i == 1 and rig.shaka is not None:
            leg += shaka(P(*paw), rig.shaka, root)
        if i in rig.free:
            loose.append(leg)
        else:
            parts += leg
    surface = fuse(parts, 9, core)
    surface[0][:, 2] = np.maximum(surface[0][:, 2], 0)  # Telapak rata di tanah.
    add(*surface, FUR, root)
    for leg in loose:
        add(*fuse(leg, 6), FUR, root)
    if rig.spikes:
        bristle(rig, root)
    for i in rig.pads:
        side, up, front = rig.paws[i]
        c, s = math.cos(math.radians(rig.aim)), math.sin(math.radians(rig.aim))
        pad = lambda x, y, out: P(side + x, up + y * c + out * s, front + out * c - y * s)
        toes = [(pad(4.1 * math.sin(a), 4.1 * math.cos(a) - 0.6, 5.7), 1.7) for a in (-1.05, -0.36, 0.36, 1.05)]
        blobs([(pad(0, -1.8, 6), 2.9), *toes], PINK, root, 0, 0)
    build_face(rig, head, pose, BVHTree.FromPolygons(surface[0].tolist(), surface[1].tolist()))


def shaka(at, turn, root):
    """Cakar 🤙: kepalan dengan jempol dan kelingking keluar. Bantalannya langsung dipasang, sisanya dilebur dengan kakinya."""
    c, s = math.cos(turn), math.sin(turn)
    on = lambda x, y, out=1: at + P(x * c - y * s, x * s + y * c, out)
    blobs([(on(0, -2.4, 9), (4.6, 1.5, 3.3))], PINK, root, 0, 0)
    for x in (-4.6, 0, 4.6):
        blobs([(on(x, 4.4, 8.2), (1.9, 1.5, 2.1))], PINK, root, 0, 0)
    return ([(on(x, 0.5), 7.4) for x in (-3, 0, 3)] + tube([on(-4.5, 1), on(-10, 7.5), on(-12.5, 15)], [4.8, 4, 3.3], 0.7)
            + tube([on(4.5, 1), on(12, 4.5), on(17.5, 9.5)], [4.8, 3.9, 3.2], 0.7))


def bristle(rig, root):
    spike = lambda start, end, thick: blobs(tube([start, end], [thick, 0.6], 0.5), FUR, root, 0, 0.6)
    way = [P(*p) for p in rig.tail]
    along = (way[-1] - way[0]).normalized()
    for at, thick in tube(way, [r * rig.puff for r in (6, 4.8, 3.9, 3.1)], 8.5):
        for side in (-1, 1):
            out = (P(side, 0, 0) - along * P(side, 0, 0).dot(along)).normalized()
            spike(at + out * thick * 0.5, at + out * (thick + 6.5 * rig.spikes) + along * 5, 4.2)
    for t in np.linspace(0.05, 0.8, 3):
        at = P(*rig.rear).lerp(P(*rig.chest), t)
        for angle in (-0.55, 0, 0.55):
            out = P(math.sin(angle), math.cos(angle), -0.35).normalized()
            spike(at + out * (rig.fat - 2), at + out * (rig.fat + 7 * rig.spikes), 4.4)


def build_face(rig, head, pose, tree):
    local = pose.inverted()

    def face(side, up, out=0.0):
        """Titik dan arah permukaan wajah, dilihat dari depan."""
        at, normal, _, _ = tree.ray_cast(pose @ P(side, up, 40), pose.to_3x3() @ P(0, 0, -1))
        assert at, (side, up)
        normal = local.to_3x3() @ normal
        return local @ at + normal * out, normal

    def line(points, radius, number, out=0.3):
        blobs(tube([face(x, y, out)[0] for x, y in points], [radius, radius], 0.4), number, head, smooth=1, voxel=0.35)

    def disc(side, up, width, height, number, out):
        """Bulatan pipih di permukaan wajah."""
        blobs([(face(side, up, out)[0], (width, 1.1, height))], number, head, 0, 0)

    to_eye = (head.parent.matrix_world @ pose).to_3x3().transposed() @ Vector((0, -math.cos(TILT), math.sin(TILT)))
    for side, eye in zip((-1, 1), rig.eyes if isinstance(rig.eyes, tuple) else (rig.eyes,) * 2):
        x = side * 9.8
        if face(x, 0)[1].dot(to_eye) < 0.3:
            continue  # Hampir menyamping, cuma jadi garis tipis di tepi kepala.
        if eye in EYES:
            width, height, out = EYES[eye]
            line([(x + width * math.cos(a), height * math.sin(a)) for a in np.linspace(0, math.tau, 25)], 1.05, EYE, out)
            if eye == "kosong":
                disc(x, 0, width, height, WHITE, 0.5)
            elif eye == "memelas":  # Penuh hitam, dengan dua kilau yang bergoyang.
                wet = rig.pupil[0]
                disc(x, 0, width - 0.6, height - 0.6, INK, 0.2)
                disc(x - 1.6 + wet, 2.4, 3.1, 3.3, WHITE, 1.7)
                disc(x + 2.4 - wet, -3, 1.8, 1.8, WHITE, 1.7)
            elif eye in ("kaget", "juling"):
                dx, dy = rig.pupil[:2] if side < 0 else rig.pupil[2:]
                disc(x + dx, dy, 1.9, 2.1, EYE, 0.5)
        elif eye == "pusing":
            line([(x + side * (0.5 + 0.43 * a) * math.cos(a), (0.5 + 0.43 * a) * math.sin(a)) for a in np.arange(0, 12.6, 0.5)], 0.8, EYE)
        elif eye in ("marah", "sayu"):
            # Setengah lingkaran di bawah kelopak lurus, yang miring ke hidung kalau marah dan ke luar kalau sayu.
            out = side if eye == "marah" else -side
            arc = [(x + out * 5.2 * math.cos(a), 5.4 * math.sin(a) - 0.5) for a in np.linspace(math.pi + 0.15, math.tau + 0.7, 16)]
            middle = arc[0][0] * 0.5 + arc[-1][0] * 0.5, arc[0][1] * 0.5 + arc[-1][1] * 0.5
            line([*arc, middle, arc[0]], 1.05, EYE)
        elif eye == "licik":
            line([(x + side * 5.6, 1.6), (x + side * 0.6, -0.2), (x - side * 5.2, -2.6)], 1.15, EYE)
            line([(x + side * 5.0, 1.2), (x + side * 2.6, -2.6), (x - side * 1.6, -3.6), (x - side * 5.0, -2.8)], 0.9, EYE)
        else:
            curve = 2.8 if eye == "senang" else -2.6
            line([(x - 5, 0), (x, curve), (x + 5, 0)], 1.2, EYE)
    if rig.blush:
        for side in (-14.5, 14.5):
            if face(side, -7.5)[1].dot(to_eye) > 0.25:
                disc(side, -7.5, 3.1 * rig.blush, 1.7 * rig.blush, PINK, 0.1)
    if rig.nose:
        size = rig.nose
        blobs([(face(0, -5.2, 0.2)[0], (2.3 * size, 1.2, 1.5 * size)), (face(0, -6.3, 0.2)[0], (1.1 * size, 1.2, 1.1 * size))], PINK, head, 2, 0.3)
        for side in (-1, 1):
            line([(0, -7.6), (side * 1.9, -10), (side * 4.6, -9)], 0.42, FOLD, 0.2)
    if rig.grin:
        size = rig.grin
        lip = lambda u, down: (u * 8.6 * size, -8.4 + 2.6 * u * u + 1.2 * u - down * (1 - u * u))
        curve = lambda down: [lip(u, down) for u in np.linspace(-1, 1, 13)]
        for down in np.linspace(0.3, 4.4 * size, 7):
            line(curve(down), 0.75, WHITE, 0.2)
        for down in (0, 4.7 * size):
            line(curve(down), 0.8, INK, 0.7)
        for u in (-0.6, -0.2, 0.2, 0.6):  # Sela gigi.
            line([lip(u, 0), lip(u, 4.7 * size)], 0.42, INK, 0.8)
    if rig.pout:
        corner = -10.6 - rig.pout * 0.3
        line([(-3.4, corner), (-1.2, -9.0), (1.2, -9.0), (3.4, corner)], 0.6, FOLD, 0.4)
    if rig.mouth:
        # Rongga mulut dengan lidah di dalamnya. Selalu menghadap depan.
        size, front = rig.mouth, -face(0, -9)[0].y
        egg = lambda up, out, width, thick, height, number: blobs([(P(0, up, front + out), (width, thick, height))], number, head, 0, 0)
        egg(-8 - size * 0.3, 0, size * 0.8, 3.5, size, INK)
        egg(-8 - size * 0.55 - rig.tongue * 0.5, 1.6, size * 0.62, 3.2, size * 0.66 + rig.tongue * 0.6, PINK)


# ---------------------------------------------------------------- render


def set_up():
    for obj in list(bpy.data.objects):
        bpy.data.objects.remove(obj)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 1
    scene.cycles.use_denoising = False
    scene.cycles.use_adaptive_sampling = False
    scene.cycles.pixel_filter_type = "BOX"
    scene.cycles.filter_width = 0.01
    scene.cycles.max_bounces = 0
    scene.render.resolution_percentage = 100
    scene.render.use_persistent_data = False
    scene.view_settings.view_transform = "Raw"
    scene.render.image_settings.file_format = "OPEN_EXR"
    scene.render.image_settings.color_depth = "32"
    scene.render.film_transparent = True
    camera = bpy.data.cameras.new("kamera")
    camera.ortho_scale, camera.angle, camera.clip_end = SIZE, math.radians(50), 2000
    scene.camera = bpy.data.objects.new("kamera", camera)
    scene.collection.objects.link(scene.camera)


def render(rig, camera=None):
    """Nomor bahan dan garis lipatan dari satu pose.

    `camera` untuk kucing yang nempel ke layar: jaraknya, tinggi titik yang dilihat, dan kemiringannya dalam derajat.
    """
    build(rig)
    scene, scale = bpy.context.scene, 9 if camera else SCALE  # Yang dekat 1440 piksel, sesuai `bake_close`.
    if camera:
        distance, height, tilt = camera
        tilt, target = math.radians(tilt), Vector((0, 0, height))
    else:
        distance, tilt, target = 500, TILT, Vector((SIZE / 2 - GROUND[0], 0, (GROUND[1] - SIZE / 2) / math.cos(TILT)))
    scene.camera.data.type = "PERSP" if camera else "ORTHO"
    scene.camera.location = target + Vector((0, -math.cos(tilt), math.sin(tilt))) * distance
    scene.camera.rotation_euler = (math.pi / 2 - tilt, 0, 0)
    scene.render.resolution_x = scene.render.resolution_y = SIZE * scale
    path = os.path.join(tempfile.gettempdir(), f"kucing_{os.getpid()}.exr")
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)
    image = bpy.data.images.load(path)
    image.colorspace_settings.name = "Non-Color"
    pixels = np.empty(len(image.pixels), np.float32)
    image.pixels.foreach_get(pixels)
    pixels = pixels.reshape(SIZE * scale, SIZE * scale, -1)[::-1]
    bpy.data.images.remove(image)
    os.remove(path)
    for obj in [o for o in bpy.data.objects if o.type != "CAMERA"]:
        bpy.data.objects.remove(obj)
    for mesh in list(bpy.data.meshes):
        bpy.data.meshes.remove(mesh)
    ids = np.where(pixels[..., 3] > 0.5, np.rint(pixels[..., 0] * 16), 0)
    # Lipatan ada di tempat jarak bulu ke kamera meloncat, yaitu saat satu bagian badan menutupi bagian lain.
    fur, fold = ids == FUR, np.zeros(ids.shape, bool)
    fold[1:] |= (np.abs(np.diff(pixels[..., 1], axis=0)) > 1.5) & fur[1:] & fur[:-1]
    fold[:, 1:] |= (np.abs(np.diff(pixels[..., 1], axis=1)) > 1.5) & fur[:, 1:] & fur[:, :-1]
    # Buang yang menempel di tepi luar kucing dan serpihan yang terlalu pendek.
    fold &= ~grow(ids == 0, 1.2 * scale)
    fold &= grow(fold & (near(fold, 4 * scale) > 7 * scale), 4 * scale)
    return ids.astype(np.uint8), grow(fold, 0.45 * scale)


# ---------------------------------------------------------------- pose


def wave(i, count, phase=0.0):
    return math.sin(i / count * math.tau + phase)


def tail_at(dir):
    """Ekor berdiri: tegak di belakang kalau kucing menyamping, miring ke samping kalau dia menghadap atau membelakangi kamera."""
    aside = math.cos(math.radians(dir * 22.5))
    sign = 1 if dir in (0, 8) else -1  # Kucing yang menoleh ke kanan ekornya di kiri.
    return [tuple(np.array(back) * (1 - abs(aside)) + np.array(beside) * (sign * aside, abs(aside), abs(aside)))
            for back, beside in zip(Rig.tail, SIDE_TAIL)]


def running(dir, step):
    if step == 0:
        return Rig(dir=dir, tail=tail_at(dir))
    phase = (step - 1) / 6 * math.tau
    paws = []
    for (side, up, front), offset in zip(Rig.paws, (0, math.pi, math.pi, 0)):
        # Kaki maju di udara, mundur di tanah.
        paws.append((side, up + 5 * max(0, math.cos(phase + offset)), front + 9 * math.sin(phase + offset)))
    bounce = 2 * abs(math.cos(phase))
    # Ekornya terseret ke belakang.
    tail = [(x, up + k * (math.cos(phase) - 7), z + k * (math.sin(phase) - 6)) for k, (x, up, z) in enumerate(tail_at(dir))]
    return Rig(dir=dir, paws=paws, lift=bounce, tail=tail)


def walking(dir, step):
    phase = step / 6 * math.tau
    paws = []
    # Kaki melangkah bergantian satu per satu, tidak berpasangan seperti saat lari.
    for (side, up, front), offset in zip(Rig.paws, (0.5 * math.pi, 1.5 * math.pi, 0, math.pi)):
        paws.append((side, up + 3.5 * max(0, math.cos(phase + offset)), front + 6 * math.sin(phase + offset)))
    tail = [(x + k * math.sin(phase), up, z + k * 0.8 * math.cos(phase)) for k, (x, up, z) in enumerate(tail_at(dir))]
    return Rig(dir=dir, paws=paws, lift=0.8 * abs(math.sin(phase)), nod=(3 + 2 * math.sin(2 * phase), 0, 0), tail=tail)


def standing(i):
    dir, step = divmod(i, CODE["PER_DIR"])
    if step < CODE["WALK"]:
        return running(dir, step), []
    if step < CODE["SWAY"]:
        return walking(dir, step - CODE["WALK"]), []
    way = 1 if step == CODE["SWAY"] else -1
    tail = [(x + way * k * 2.2, up, z + way * k * 2.2) for k, (x, up, z) in enumerate(tail_at(dir))]
    return Rig(dir=dir, tail=tail), []


def blend(a, b, t):
    """Pose di antara dua pose. Yang bukan angka ikut `a`."""
    mix = lambda x, y: tuple(mix(p, q) for p, q in zip(x, y)) if isinstance(x, (tuple, list)) else x + (y - x) * t
    return replace(a, **{k: mix(getattr(a, k), getattr(b, k)) for k in ("rear", "chest", "fat", "hips", "slim", "head", "nod", "paws", "tail")})


def star(x, y):
    spikes = [(a * math.tau / 5) for a in range(5)]
    return [([(x, y), (x + 5.5 * math.sin(a), y - 5.5 * math.cos(a))], 2.3, 0.6) for a in spikes]


def snooze(x, y, size):
    return [([(x - size, y - size), (x + size, y - size), (x - size, y + size), (x + size, y + size)], 1.3, 1.3)]


def drop(x, y):
    return [([(x, y - 7), (x, y)], 0.6, 3.4)]


def sleeping(i):
    zs = [(INK, snooze(127, 66 - 3 * i, 3.5), 2), (INK, snooze(139, 50 - 4 * i, 5), 2)]
    return replace(LYING, fat=14 + 1.4 * i, nod=(8, 0, 0)), zs


def rolling(i):
    return Rig(rear=(0, 29, -8), chest=(0, 26, 2), fat=20, slim=17, head=(0, 38, 10), paws=((-9, 13, 21), (9, 13, 21), (-10, 9, 8), (10, 9, 8)),
               tail=((0, 16, -25), (0, 6, -14), (0, 4, 2)), eyes="tidur", spin=(i * 45, 36), dir=4), []


def dizzy(i):
    sway = wave(i, 4)
    stars = []
    for k in range(3):
        angle = (i / 4 + k) * math.tau / 3
        stars.append((YELLOW, star(80 + 5 * sway + 30 * math.cos(angle), 46 + 8 * math.sin(angle)), 2))
    return replace(SITTING, head=(4 * sway, 52, 8 + 2 * wave(i, 4, 1.5)), nod=(4, 0, 12 * sway), eyes="pusing", mouth=2.5), stars


def meowing(i):
    return replace(running(2, 0), nod=((-4, -10, -14)[i], 0, 0), mouth=(2.5, 4.5, 6)[i], eyes=("buka", "buka", "senang")[i]), []


def balloon(i):
    y = 20 - 3 * i
    shape = lambda r: [([(48, y), (112, y)], r, r), ([(80, y + 10), (80, y + 16)], r - 10, r - 11.5)]
    letters = [
        [[(0, 1), (0, 0), (0.5, 0.6), (1, 0), (1, 1)]],
        [[(1, 0), (0, 0), (0, 1), (1, 1)], [(0, 0.5), (0.8, 0.5)]],
        [[(0.5 + 0.5 * math.cos(a / 8 * math.pi), 0.5 + 0.5 * math.sin(a / 8 * math.pi)) for a in range(17)]],
        [[(0, 0), (0.2, 1), (0.5, 0.4), (0.8, 1), (1, 0)]],
    ]
    text = [([(50 + n * 17 + x * 10, y - 6 + z * 12) for x, z in line], 1.4, 1.4) for n, lines in enumerate(letters) for line in lines]
    return None, [(INK, shape(14), 1.5), (WHITE, shape(12.5), 0), (INK, text, 0)]


def grooming(i):
    lick = wave(i, 6, 0.3)  # Geseran ini mencegah dua gambar yang sama persis.
    paws = (SITTING.paws[0], (5, 32 + 4 * lick, 31), *SITTING.paws[2:])
    return replace(SITTING, head=(1, 52, 9), nod=(8 + 5 * lick, 0, 8), paws=paws, eyes="tidur", free=(1,)), []


def stretching(i):
    a = (0.3, 0.7, 1.0, 0.9, 0.6, 0.2)[i]
    front = [(x, up, z + 17 * a) for x, up, z in Rig.paws[:2]]
    return Rig(rear=(0, 25 + 4 * a, -20), chest=(0, 26 - 9 * a, 7 + 8 * a), head=(0, 50 - 19 * a, 13 + 12 * a), nod=(-12 * a, 0, 0),
               paws=(*front, *Rig.paws[2:]), tail=((0, 29 + 4 * a, -29), (0, 38 + 3 * a, -40), (0, 55, -46), (0, 74, -42)),
               eyes="tidur" if a > 0.8 else "setengah" if a > 0.5 else "buka", mouth=6 if a > 0.8 else 3 if a > 0.5 else 0, dir=3), []


def pouncing(i):
    paws = lambda front, back: ((-7.5, *front), (7.5, *front), (-8, *back), (8, *back))
    if i < 4:
        sway = (0, 3, 0, -3)[i]
        return Rig(rear=(0, 24 + sway, -19), chest=(0, 16, 7), head=(0, 33, 20), paws=paws((5, 23), (5, -22)),
                   tail=((0, 28 + sway, -28), (0, 36, -39), (0, 48, -47 - sway), (0, 61, -48 + 3 * sway)), dir=4), []
    pose = [
        dict(rear=(0, 20, -19), chest=(0, 31, 7), head=(0, 54, 18), nod=(-8, 0, 0), paws=paws((29, 28), (6, -31)), lift=4),
        dict(rear=(0, 29, -21), chest=(0, 30, 8), head=(0, 46, 25), paws=paws((22, 36), (19, -42)),
             tail=((0, 33, -31), (0, 37, -42), (0, 38, -53), (0, 37, -63)), lift=14),
        dict(rear=(0, 32, -19), chest=(0, 25, 8), head=(0, 41, 23), nod=(8, 0, 0), paws=paws((8, 29), (20, -37)), lift=6),
        dict(rear=(0, 21, -18), chest=(0, 20, 7), head=(0, 42, 15), nod=(6, 0, 0), paws=paws((5, 16), (5, -22))),
    ][i - 4]
    return Rig(dir=4, **pose), []


def petted(i):
    lean = wave(i, 4)
    return (replace(SITTING, head=(3 * lean, 52, 7), nod=(6, 0, 9 * lean), eyes="senang"),
            [(PINK, heart(125, 64 - 7 * i, 5 + i), 2)])


def typing(i):
    tap = (0, 5, 0, 5)
    paws = ((-12, 23 + tap[i], 26), (12, 23 + tap[(i + 1) % 4], 26), *SITTING.paws[2:])
    screen = [([(58, y), (102, y)], 3, 3) for y in np.arange(119, 134, 2)]
    tail = (*SITTING.tail[:3], (42, 19 if i < 2 else 25, -9))
    return replace(SITTING, nod=(10, 0, 0), paws=paws, tail=tail, free=(0, 1)), [(GREY, screen, 3), (WHITE, heart(80, 125, 4), 0)]


def overheated(i):
    sweat = [(BLUE, drop(62, 68 + 5 * i), 2), (BLUE, drop(136, 72 + 6 * ((i + 1) % 3)), 2)]
    return replace(LYING, head=(0, 26, 18), paws=((-13, 5.5, 26), (13, 5.5, 26), (-15, 5, -14), (15, 5, -14)), tail=((0, 11, -26), (16, 6, -33), (29, 8, -31), (32, 19, -27)),
                   nod=(2 * i, 0, 6), eyes="setengah", mouth=3.5, tongue=(2, 5, 3.5)[i], dir=2), sweat


def loading(i):
    # Lingkaran titik yang berputar, titik depannya paling besar.
    dots = lambda ks: [([(80 + 11 * math.sin(k * math.tau / 8), 26 - 11 * math.cos(k * math.tau / 8))] * 2, r, r)
                       for k, r in ((i - age, 3 - 0.27 * age) for age in ks)]
    angle = i / 8 * math.tau
    rig = replace(SITTING, nod=(-7 - 2 * math.cos(angle), 7 * math.sin(angle), 0), tail=(*SITTING.tail[:3], (42, 19 + 3 * math.sin(angle), -9)))
    return rig, [(GREY, dots(range(3, 8)), 1.5), (YELLOW, dots(range(3)), 1.5)]


def lying_down(i):
    return replace(blend(SITTING, LYING, (0.25, 0.55, 0.85, 1)[i]), dir=(1, 2, 3, 3)[i], eyes=("setengah", "setengah", "setengah", "tidur")[i]), []


def waking(i):
    return replace(LYING, head=(0, (26, 33, 37)[i], 17), chest=(0, (14, 17, 19)[i], 4), nod=(0, 0, (0, 8, -4)[i]),
                   eyes=("tidur", "setengah", "buka")[i], ear=(0, 4, 0)[i]), []


def both_paws(i):
    paws = lambda side, up, front: ((-side, up, front), (side, up, front), *SITTING.paws[2:])
    pose = [
        dict(paws=paws(17, 30, 22), nod=(-4, 0, 0)),
        dict(paws=paws(29, 48, 14), chest=(0, 33, 2), head=(0, 54, 7), nod=(-8, 0, 0), mouth=2.5),
        dict(paws=paws(13, 7, 30), chest=(0, 26, 6), head=(0, 44, 15), nod=(10, 0, 0), eyes="setengah"),
        dict(paws=paws(12, 5, 27), chest=(0, 28, 4), head=(0, 47, 12), nod=(6, 0, 0)),
    ][i]
    # Garis hentakan di samping kaki.
    far = 3 * (i - 2)
    hit = [([(80 + s * (28 + far), 139 + 5 * k), (80 + s * (35 + far), 140 + 8 * k)], 1.2, 1.2) for s in (-1, 1) for k in (-1, 0, 1)]
    return replace(SITTING, free=(0, 1) if i < 2 else (), **pose), [(INK, hit, 1.5)] if i > 1 else []


SPLAT = Rig(rear=(0, 13, -20), chest=(0, 12, 4), fat=13, hips=8, slim=13, head=(0, 21, 20), paws=((-25, 5, 17), (25, 5, 17), (-25, 5, -27), (25, 5, -27)),
            tail=((0, 14, -30), (9, 7, -43), (22, 5, -48), (36, 6, -44)), eyes="pusing", mouth=3, tongue=4, dir=1)


def falling(i):
    return replace(blend(replace(SPLAT, **{k: getattr(Rig(), k) for k in ("rear", "chest", "fat", "hips", "slim", "head", "paws", "tail")}), SPLAT, (0.25, 0.7, 1)[i]),
                   nod=(0, 0, (14, -10, 0)[i]), lift=(3, 5, 2)[i], tongue=0), []


def flat(i):
    stars = []
    for k in range(3):
        angle = (i / 4 + k) * math.tau / 3
        stars.append((YELLOW, star(86 + 30 * math.cos(angle), 66 + 7 * math.sin(angle)), 2))
    return replace(SPLAT, head=(1.5 * wave(i, 4), 21, 20), nod=(0, 0, 6 * wave(i, 4)), tongue=4 + wave(i, 4, 1)), stars


def purring(dir):
    return replace(running(dir, 0), eyes="senang", nod=(-6, 0, 7)), []


def hearts(i):
    # Tiap hati naik lalu mengecil, bergantian kiri dan kanan.
    items = []
    for x, late in ((36, 0), (122, 2), (52, 3)):
        up = (i + late) % 4
        items.append((PINK, heart(x + 2 * (-1) ** up, 50 - 9 * up, (3.5, 5, 5.5, 4)[up]), 2))
    return None, items


def curious(i):
    lean = (8, 18, 19, 9)[i]
    arc = [(127 + 5.5 * math.cos(a), 33 + 5.5 * math.sin(a)) for a in np.linspace(-math.pi, 0.5 * math.pi, 9)]
    mark = [([*arc, (127, 43)], 1.7, 1.7), ([(127, 50)] * 2, 2, 2)]
    return (replace(SITTING, head=(2, 51, 9), nod=(0, 4, lean), ear=(0, 0, 5, 0)[i], tail=(*SITTING.tail[:3], (42, (19, 24, 28, 22)[i], -9))),
            [(INK, mark, 2)] if 0 < i < 3 else [])


def drowsy(i):
    return replace(SITTING, head=(0, (49, 46, 42, 51)[i], (10, 13, 16, 8)[i]), nod=((6, 14, 22, -4)[i], 0, (2, 5, 8, -3)[i]),
                   eyes=("setengah", "setengah", "tidur", "buka")[i]), []


def dancing(i):
    phase = i / 8 * math.tau
    s, c = math.sin(phase), math.cos(phase)
    # Berdiri di kaki belakang, pinggul dan kepala berlawanan arah.
    rig = Rig(rear=(5 * s, 17, -2), chest=(0, 36 - abs(s), 1), fat=13.5, hips=7, slim=12.5, head=(-3 * s, 57 - 2 * abs(s), 6), nod=(-4, 0, -13 * s),
              paws=((-21, 40 + 9 * s, 13), (21, 40 - 9 * s, 13), (-9, 5 + 5 * max(0, -s), 4), (9, 5 + 5 * max(0, s), 4)),
              tail=((9, 13, -9), (23, 9, -12), (35, 13 + 2 * c, -11), (41 + 3 * s, 25 + 3 * c, -9)), eyes="senang", free=(0, 1))
    notes = []
    for color, x, late in ((BLUE, 30, 0), (PINK, 126, 4)):
        up = (i + late) % 8
        notes.append((color, note(x + 3 * math.sin(up / 8 * math.tau), 58 - 4 * up), 2))
    return rig, notes


def swatting(i):
    paw = ((28, 28, 18), (37, 42, 18), (27, 12, 27))[i]
    return replace(SITTING, nod=(0, (0, 8, 14)[i], (0, -6, 4)[i]), paws=(SITTING.paws[0], paw, *SITTING.paws[2:]), tail=AWAY), []


def folder(x, y, angle):
    c, s = math.cos(angle), math.sin(angle)
    at = lambda side, down: (x + side * c - down * s, y + side * s + down * c)
    sheet = [([at(-11, down), at(11, down)], 3, 3) for down in range(-5, 9)]
    return [*sheet, ([at(-11, -8), at(-3, -8)], 3, 3)]


def hanging(i):
    """Menggantung di folder: digigit, lalu dipegang. Masing-masing 9 ayunan dari belakang ke depan, dua kali untuk kaki yang menendang."""
    kick, step = divmod(i, CODE["SWINGS"])
    held, kick = kick > 1, 1 - 2 * (kick % 2)
    # Yang dipegang badannya lebih panjang, jadi ayunannya dikurangi supaya tidak keluar gambar.
    swing = math.radians((6 if held else 9) * (step - CODE["SWINGS"] // 2))
    mouth, nod = (104, -6), math.radians(28) + 0.5 * swing

    def at(side, up, front, loose=1.0):
        # Makin jauh dari mulut makin terayun.
        c, s = math.cos(loose * swing), math.sin(loose * swing)
        return side, mouth[0] + up * c + front * s, mouth[1] + front * c - up * s

    head = (0, mouth[0] - 19 * math.sin(nod) + 7 * math.cos(nod), mouth[1] - 19 * math.cos(nod) - 7 * math.sin(nod))
    neck = lambda side, up, front, loose: at(side, up - 5, front, loose)
    eyes = "bulat" if abs(step - 4) > 2 else "buka"
    if held:
        # Kepalanya mundur dan menoleh ke kamera, supaya mukanya tidak tertutup lengan.
        rig = Rig(head=at(0, -24, -24, 0.8), chest=at(0, -44, -22, 0.9), rear=at(0, -65, -21), fat=12.5, hips=5, slim=12,
                  nod=(-2 - math.degrees(0.6 * swing), -25, 0),
                  paws=(at(1, -1, 6, 0), at(7, -1, 6, 0), at(-8, -84, -14 - 6 * kick, 1.1), at(8, -84, -14 + 6 * kick, 1.1)),
                  tail=(at(0, -67, -28), at(0, -77, -35), at(0, -87, -33, 1.1), at(0, -93, -26, 1.1)),
                  eyes=eyes, dir=3, lift=-26, free=(0, 1, 2, 3))
        return rig, [(YELLOW, folder(*CODE["GRIP"], -0.3 * swing), 2)]
    rig = Rig(head=head, chest=neck(0, -20, -13, 0.8), rear=neck(0, -42, -7, 1), fat=12.5, hips=5, slim=12, nod=(-math.degrees(nod), 0, 0),
              paws=(neck(-8, -34, 7 + 3 * kick, 1), neck(8, -34, 7 - 3 * kick, 1),
                    neck(-8, -61, 2 - 6 * kick, 1.15), neck(8, -61, 2 + 6 * kick, 1.15)),
              tail=(neck(0, -45, -15, 1), neck(0, -57, -23, 1.15), neck(0, -69, -21, 1.3), neck(0, -78, -12, 1.4)),
              eyes=eyes, mouth=2, dir=3, lift=-24, free=(0, 1, 2, 3))
    return rig, [(YELLOW, folder(*CODE["GRIP"], -0.12 - 0.3 * swing), 2)]


# ---------------------------------------------------------------- pose untuk tingkah di `effects.py`


def startled(i):
    """Menciut, loncat ke udara dan kelabakan, lalu mendarat membeku. Bulunya berdiri."""
    def ground(wide, eyes, squash, spikes=1, look=0):
        paws = ((-7.5 - 21 * wide, 5, 11 + 9 * wide), (7.5 + 21 * wide, 5, 11 + 7 * wide), (-8 - 18 * wide, 5, -22 - 10 * wide), (8 + 18 * wide, 5, -22 - 10 * wide))
        return Rig(rear=(0, 27 - squash, -20), chest=(0, 27 - 1.4 * squash, 7), fat=11.5, head=(0, 49 - 1.6 * squash, 15), nod=(-2, 24 + look, 0), paws=paws,
                   tail=((0, 32 - squash, -26), (3, 45 - squash, -35), (7, 59 - squash, -38), (12, 72 - squash, -36)),
                   puff=1 + 0.8 * wide, spikes=spikes * wide, eyes=eyes, dir=14)

    def air(wide, lift, flail=0, shake=0):
        f = 6 * flail
        paws = ((-15 - 20 * wide, 24 + 19 * wide + f, 12), (15 + 20 * wide, 24 + 16 * wide - f, 12), (-10 - 17 * wide, 6 - 4 * wide - f, 2), (10 + 17 * wide, 6 - 4 * wide + f, 2))
        return Rig(rear=(0, 22, -6), chest=(0, 34, 2), slim=12, head=(shake, 57, 8), nod=(-10, 0, 5 * flail), paws=paws,
                   tail=((6, 24, -14), (22, 30, -22), (34, 46, -26), (37 + shake, 68, -26)), puff=1.7, spikes=wide, eyes="kosong",
                   mouth=5.5 * wide, tongue=2 * wide, lift=lift, free=(0, 1, 2, 3))

    if i == 0:
        return ground(0.25, "kaget", 6)
    if i < 8:
        return air(*((0.4, 6), (0.8, 16), (1, 22, 1), (1, 23, -1, 0.8), (1, 22, 0.35, -0.8), (1, 23, -0.35, 0.8), (0.8, 10))[i - 1])
    return ground(1, *(("kosong", 7), ("kosong", 4, 0.6), ("tidur", 4, 0.6), ("kosong", 4, 0.3, 26))[i - 8])


def greeting(i):
    sway, up = wave(i, 4), min(1, i / 2)
    paw = (12 + (15 + 6 * sway) * up, 12 + (48 - abs(sway) * 2) * up, 13)
    return replace(SITTING, head=(-1.5, 52, 8), nod=(-5, 0, (-7 + 4 * sway) * up), paws=(SITTING.paws[0], paw, *SITTING.paws[2:]), tail=AWAY,
                   eyes="bulat" if i < 3 else "senang", mouth=4.5, blush=1, lift=(0, 8, 3)[i] if i < 3 else 2.5 * abs(sway),
                   free=(1,), pads=(1,) if i else ())


def sulking(i):
    """Pipinya gembung dan gemetar, balik badan, lalu memunggungi dan melirik."""
    angry = replace(SITTING, head=(0, 49, 9), nod=(2, 0, 0), eyes="marah", droop=0.6, cheek=2.4)
    if i < 6:
        shake = (-1) ** i * (0.4 + 0.2 * i)
        return replace(angry, head=(shake, 49, 10), nod=(5, 0, shake * 1.5), droop=(0.2, 0.4, 0.6, 0.6, 0.6, 0.6)[i],
                       cheek=(0.5, 1.8, 2.8, 2.4, 2.8, 2.4)[i], blush=1.1)
    if i < 9:
        return replace(angry, dir=(2, 5, 8)[i - 6])
    flick, peek = wave(i - 9, 4), i > 12
    return replace(angry, nod=(2, 108 if peek else 0, 0), blush=1 if peek else 0, dir=8,
                   tail=((10, 10, -12), (25, 6, -13), (37, 9 + 3 * flick, -11), (43, 17 + 9 * flick, -9)))


def starving(i):
    hungry = replace(SITTING, head=(0, 47, 9), nod=(15, 0, 0), eyes="setengah", droop=0.55, tail=(*SITTING.tail[:3], (42, 12, -9)))
    if i == 0:
        return hungry
    return replace(hungry, head=(0, 50, 9), nod=(-10, 0, (5, 8, 8)[i - 1]), eyes="sayu", mouth=(0, 3, 0)[i - 1])


def eating(i):
    """Girang lihat ikan, tiga gigitan yang masing-masing dikunyah dua kali, lalu jilat bibir."""
    wag = lambda k: (*SITTING.tail[:3], (42, 19 + 7 * (k % 2), -9))
    if i < 2:
        return replace(SITTING, head=(0, 52, 9), nod=(3, 0, 0), eyes="bulat", mouth=4.5, blush=1, lift=5 * i, tail=wag(i))
    if i > 10:
        k = i - 11
        return replace(SITTING, head=(0, 51 + k % 2, 9), nod=(-5, 0, (0, 5, 8)[k]), eyes="senang", mouth=4.5, tongue=(1, 5, 3)[k], blush=1.1, tail=wag(k))
    bite, k = divmod(i - 2, 3)
    if k == 0:
        return replace(SITTING, chest=(0, 27, 6), head=(0, 36, 19), nod=(30, 0, 0), eyes="senang", blush=1, tail=wag(bite))
    lean = 6 * (-1) ** (k - 1 + bite)
    return replace(SITTING, head=(lean / 5, 51 - 2 * k, 10), nod=(3, 0, lean), eyes="senang", cheek=(2.6, 1.2)[k - 1], blush=1.1, tail=wag(k - 1))


def snickering(i):
    """Mengintip ke samping sambil senyumnya melebar, lalu terkekeh sampai bahunya naik turun."""
    if i < 3:
        return replace(SITTING, head=(0, 50, 10), nod=(4, (18, 10, 0)[i], (0, 5, 9)[i]), eyes="licik", grin=(0, 0.6, 0.9)[i], blush=1, tail=AWAY)
    up, side = (0, 1, 0.3, 1)[i - 3], (-1) ** (i - 3)
    return replace(SITTING, chest=(0, 30 + 2 * up, 2), head=(1.2 * side, 50 + 3 * up, 12), nod=(-8 + 5 * up, 0, 10 + 3 * side), eyes="licik", grin=1.22, blush=1.1,
                   paws=(SITTING.paws[0], (13, 34 + 2 * up, 27), *SITTING.paws[2:]), free=(1,), pads=(1,), aim=20,
                   tail=(*AWAY[:3], (-42, 19 + 7 * up, -9)), lift=2 * up)


def goofing(i):
    """Matanya ke mana-mana, lidahnya keluar, dan cakarnya bikin tanda 🤙."""
    sway, up = wave(i, 6), 1 if i else 0.5
    look = ((-2, 1.5, 2, -1), (-2.6, 2, 2.6, -2), (-2.6, 0, 2.6, 0), (-2, -2, 2.2, 2), (-2.6, 1, 2.6, -1.4), (-1, 2.4, 1.4, -2.4))[i]
    return replace(SITTING, head=(-4, 51 + abs(sway), 9), nod=(-9, 0, -9 + 4 * sway), eyes="juling", pupil=look, mouth=(3, 4.6, 5, 4.6, 5, 4.6)[i],
                   tongue=(0, 4, 6, 5, 6, 4.5)[i], blush=1, paws=(SITTING.paws[0], (26 + 14 * up, 16 + 33 * up + sway, 19), *SITTING.paws[2:]), free=(1,),
                   shaka=0.05 + (0, 0.28, 0.1, -0.2, -0.28, 0.02)[i], tail=(*AWAY[:3], (-42, 19 + 5 * sway, -9)))


def baffled(i):
    """Kucing bulat yang kepalanya maju dan mulutnya mangap."""
    step, lean, mouth, near = ((0, 0, 0, 0), (0, 0, 0, 0), (0.6, 4, 2, 2), (1, 9, 5, 6), (1, 10, 5.6, 7), (0.8, 9, 2.4, 4), (0.8, 9, 0, 4))[i]
    return replace(SITTING, fat=18.5, hips=11, slim=15.5, rear=(0, 19, -4), paws=((-8, 5, 15), (8, 5, 15), (-20, 5, 8), (20, 5, 8)),
                   head=(0, 52 - 1.5 * step, 9 + near), nod=(-3 - 4 * step, -38 * (1 - step) if i < 3 else 0, lean),
                   eyes="tidur" if i == 1 else "kaget", pupil=(0, 0.4, 0, 0.4), mouth=mouth, ear=(0, 0, 5, 0, 0, 4, 0)[i],
                   tail=((12, 10, -14), (30, 6, -14), (43, 9, -11), (47, 19, -9)))


def begging(i):
    """Kepalanya menunduk, matanya berkaca-kaca, dan bibirnya gemetar."""
    if i < 3:
        a = (0.3, 0.7, 1)[i]
        return replace(SITTING, head=(0, 51 - 4 * a, 9 + 3 * a), nod=(2 + 6 * a, 0, 0), eyes="memelas" if i else "bulat", droop=0.45 * a, pout=1, blush=a)
    sway, odd = wave(i - 3, 4), (i - 3) % 2
    return replace(SITTING, head=(0.5 - odd, 47, 12), nod=(8, 0, 5 + 1.5 * sway), eyes="memelas", pupil=(0.5 * sway, 0, 0, 0), droop=0.5, pout=1 + 2 * odd, blush=1.2,
                   paws=((-4, 5, 13), (4, 5, 13), *SITTING.paws[2:]), tail=(*SITTING.tail[:3], (40, 9 + 2 * sway, -4)))


def chasing(i):
    """Satu putaran mengejar ekor, lalu duduk bengong."""
    if i < 8:
        return replace(running(2 * i, 1 + i % 6), chest=(5, 25, 4), rear=(-2, 25, -17), head=(15, 45, 6), nod=(8, 52, 0), eyes="bulat",
                       tail=((2, 30, -26), (16, 33, -34), (32, 34, -30), (39, 36, -14)))
    return replace(SITTING, nod=(0, 0, (6, 7, 7, 5)[i - 8]), eyes="bulat")


def winking(i):
    eye, lean, ear = (("buka", 0, 0), ("setengah", 4, 3), ("senang", 10, 6), ("senang", 12, 6), ("senang", 11, 3), ("setengah", 5, 0))[i]
    return replace(SITTING, head=(lean / 6, 51, 9), nod=(-2, 0, lean), eyes=("buka", eye), ear=ear, blush=1)


def approaching(i):
    """Mendekat, mengendus, berkedip, miring, menepuk kaca, lalu mundur. Hasilnya pose dan kameranya.

    Makin dekat makin dilihat dari atas, jadi kepalanya besar dan badannya tetap utuh.
    """
    t = (i / 9) ** 0.8 if i < 10 else 1 - (i - 21) / 5 if i > 21 else 1
    camera = 386 * (92 / 386) ** t, 50 - 9 * t, 17.5 + 30.5 * t
    if i < 10 or i > 21:
        return replace(walking(0, i % 6 if i < 10 else 27 - i), nose=1, nod=(-44 * t, 0, 0), eyes="buka" if i < 10 else "senang"), camera
    if i < 13:
        sniff = wave(i - 10, 3, 0.4)
        change = dict(head=(0, 50 + 1.6 * sniff, 13 + sniff), nod=(-44 + 4 * sniff, 0, 0), nose=1 + 0.12 * sniff)
    elif i < 15:
        change = dict(eyes=("setengah", "tidur")[i - 13])
    elif i < 19:
        change = dict(nod=(-44, 0, (8, 15, 16, 9)[i - 15]), eyes="bulat")
    else:
        reach = (0.5, 1, 0.8)[i - 19]
        paw = (15 + 4 * reach, 24 + 29 * reach, 27 + 7 * reach)
        change = dict(nod=(-44, 4, 6), paws=(Rig.paws[0], paw, *Rig.paws[2:]), free=(1,), pads=(1,), aim=48, mouth=2.5 if reach == 1 else 0)
    return replace(Rig(tail=tail_at(0), nose=1, nod=(-44, 0, 0)), **change), camera


def act(pose, steps):
    """Tingkah yang satu gambar per langkah. `steps` berisi nomor pose dan efek tiap langkahnya."""
    return lambda i: (pose(steps[i][0]), steps[i][1])


def close_up(steps):
    """Seperti `act`, ditambah kameranya."""
    def shot(i):
        rig, camera = approaching(steps[i][0])
        return rig, steps[i][1], camera
    return shot


# Isinya fungsi dari nomor gambar ke pose dan efeknya, dan untuk `CLOSE` juga kameranya. Pose `None` berarti tanpa kucing.
POSES = {
    "STAND": standing,
    "SIT": lambda i: (replace(SITTING, tail=(*SITTING.tail[:3], (42 - (0, 1, 3, 1.5)[i], 19 + (0, 4, 8, 5)[i], -9))), []),
    "SLEEP": sleeping,
    "ROLL": rolling,
    "DIZZY": dizzy,
    "MEOW": meowing,
    "BALLOON": balloon,
    "BLINK": lambda i: (replace(SITTING, eyes=("setengah", "tidur", "setengah")[i], ear=(2, 6, 3)[i]), []),
    "GROOM": grooming,
    "STRETCH": stretching,
    "POUNCE": pouncing,
    "PET": petted,
    "TYPE": typing,
    "HOT": overheated,
    "SWAT": swatting,
    "LOAD": loading,
    "LIE": lying_down,
    "WAKE": waking,
    "PAWS": both_paws,
    "FALL": falling,
    "FLAT": flat,
    "PURR": purring,
    "HEARTS": hearts,
    "SHOCK": act(startled, effects.shock()),
    "CURIOUS": curious,
    "DROWSY": drowsy,
    "DANCE": dancing,
    "HANG": hanging,
    "FOLDER": lambda i: (None, [(YELLOW, folder(*CODE["BITE"], -0.1), 2)]),
    "GREET": act(greeting, effects.greet()),
    "SULK": act(sulking, effects.sulk()),
    "HUNGRY": act(starving, effects.hungry()),
    "EAT": act(eating, effects.eat()),
    "SMUG": act(snickering, effects.smug()),
    "GOOFY": act(goofing, effects.goofy()),
    "HUH": act(baffled, effects.huh()),
    "BEG": act(begging, effects.beg()),
    "TAIL": act(chasing, effects.tail()),
    "WINK": act(winking, effects.wink()),
    "CLOSE": close_up(effects.close()),
}


def frames(folder, first=0, last=CODE["COUNT"]):
    """Render gambar `first` sampai sebelum `last`, masing-masing ke satu .npy di `folder`."""
    os.makedirs(folder, exist_ok=True)
    empty = np.zeros((SIZE * SCALE,) * 2, np.uint8)
    for name, group in groupby(range(int(first), int(last)), lambda index: max((n for n in POSES if CODE[n] <= index), key=CODE.get)):
        shots = {}  # Satu pose dipakai di banyak langkah, jadi cukup dirender sekali.
        for index in group:
            rig, props, *camera = POSES[name](index - CODE[name])
            key = repr((rig, camera))
            if key not in shots:
                shots[key] = render(rig, *camera) if rig else (empty, empty)
            picture = bake_close(*shots[key], props, camera[0][0]) if camera else bake(*shots[key], props=props)
            np.save(os.path.join(folder, f"{index:03}.npy"), picture)


def sample(path):
    """Lembar contoh untuk disetujui: besar dari lima arah, lalu ukuran asli dengan semua warna."""
    sky, big = 0x7896BE, SIZE * SCALE // 2
    views = [render(running(d, 0)) for d in (0, 2, 4, 6, 8)] + [render(SITTING)]
    large = [paint(bake(*v, big), "Hitam", sky)[100:430] for v in views]
    rows = [np.concatenate(large[:3], 1), np.concatenate(large[3:], 1)]
    small = [bake(*v) for v in views[1:3] + views[5:]]
    for background in (0xFFFFFF, 0x202124):
        rows.append(np.concatenate([paint(s, fur, background) for fur in list(FURS)[:3] for s in small], 1)[35:145])
        rows.append(np.concatenate([paint(s, fur, background) for fur in list(FURS)[3:] for s in small], 1)[35:145])
    save_png(path, np.concatenate(rows, 0))


def icon(path):
    """Ikon file exe dari kucing hitam yang duduk. Ukuran kecil cuma kepalanya, sama dengan HEAD di src/sprites.rs."""
    big = SIZE * SCALE // 2
    cat = bake(*render(SITTING), big)
    left, top, side = (n * big // SIZE for n in (52, 46, 55))
    head = cat[top:top + side, left:left + side]
    rows, columns = (np.flatnonzero((cat != 0).any(axis)) for axis in (1, 0))
    side = max(np.ptp(rows), np.ptp(columns)) + 1
    top, left = ((part[0] + part[-1] + 1 - side) // 2 for part in (rows, columns))
    whole = cat[top:top + side, left:left + side]
    save_ico(path, [shrink(head if size < 48 else whole, "Hitam", size) for size in (16, 20, 24, 32, 40, 48, 64, 96, 128, 256)])


if __name__ == "__main__":
    mode, *options = sys.argv[sys.argv.index("--") + 1:]
    if mode == "ikon":
        SCALE = 12  # Ikon terbesar butuh gambar yang lebih rapat.
    set_up()
    {"contoh": sample, "gambar": frames, "ikon": icon}[mode](*options)
