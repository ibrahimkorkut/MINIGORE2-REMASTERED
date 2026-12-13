#!/usr/bin/env python3
"""Hand-painted stylized 512x512 texture generator for Minigore 2: Zombies Remastered.

Generates crisp 512x512 stylized PNG textures (faces, clothing, materials, and
seamless biome ground tiles) into both `blender/textures/` and `assets/textures/`.
"""

from __future__ import annotations

import math
import os
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

PROJECT_ROOT = Path(__file__).resolve().parents[1]
BLENDER_TEX_DIR = PROJECT_ROOT / "blender" / "textures"
ASSETS_TEX_DIR = PROJECT_ROOT / "assets" / "textures"

SIZE = 512
SS = 1024  # 2x supersampled canvas for crisp anti-aliased hand-painted faces


def _ensure_dirs() -> None:
    BLENDER_TEX_DIR.mkdir(parents=True, exist_ok=True)
    ASSETS_TEX_DIR.mkdir(parents=True, exist_ok=True)


def _save_tex(img: Image.Image, filename: str) -> None:
    if img.size != (SIZE, SIZE):
        img = img.resize((SIZE, SIZE), Image.Resampling.LANCZOS)
    if img.mode != "RGB":
        img = img.convert("RGB")
    img.save(BLENDER_TEX_DIR / filename, "PNG")
    img.save(ASSETS_TEX_DIR / filename, "PNG")


def _tile_noise(size: int, freqs: list[tuple[int, float]], seed: int = 1) -> np.ndarray:
    """Periodic seamless multi-octave value noise in [0, 1]."""
    rng = np.random.default_rng(seed)
    acc = np.zeros((size, size), dtype=np.float32)
    weight_sum = 0.0
    for freq, amp in freqs:
        grid = rng.random((freq, freq), dtype=np.float32)
        # Upsample with periodic wrapping via numpy tile + PIL bicubic on padded grid
        padded = np.tile(grid, (3, 3))
        pil = Image.fromarray((padded * 255.0).astype(np.uint8), mode="L")
        up = pil.resize((size * 3, size * 3), Image.Resampling.BICUBIC)
        arr = np.asarray(up, dtype=np.float32)[size : size * 2, size : size * 2] / 255.0
        acc += arr * amp
        weight_sum += amp
    return np.clip(acc / max(weight_sum, 1e-6), 0.0, 1.0)


def _radial_gradient_bg(size: int, center_col, edge_col, cx=0.5, cy=0.45, power=1.5) -> Image.Image:
    yy, xx = np.mgrid[0:size, 0:size].astype(np.float32) / float(size)
    dist = np.sqrt((xx - cx) ** 2 + (yy - cy) ** 2) / 0.72
    t = np.clip(dist ** power, 0.0, 1.0)[..., None]
    c0 = np.array(center_col, dtype=np.float32)
    c1 = np.array(edge_col, dtype=np.float32)
    rgb = c0 * (1.0 - t) + c1 * t
    # Subtle top-down cheek/forehead shading
    top_shade = np.clip(1.0 - (yy - 0.1) * 0.14, 0.84, 1.06)[..., None]
    rgb = np.clip(rgb * top_shade, 0, 255).astype(np.uint8)
    return Image.fromarray(rgb, mode="RGB")


def _draw_wrapped_ellipse(draw: ImageDraw.ImageDraw, bbox, fill=None, outline=None, width=1, size=SIZE):
    x0, y0, x1, y1 = bbox
    for dx in (-size, 0, size):
        for dy in (-size, 0, size):
            draw.ellipse((x0 + dx, y0 + dy, x1 + dx, y1 + dy), fill=fill, outline=outline, width=width)


def _draw_wrapped_polygon(draw: ImageDraw.ImageDraw, pts, fill=None, outline=None, size=SIZE):
    for dx in (-size, 0, size):
        for dy in (-size, 0, size):
            shifted = [(x + dx, y + dy) for x, y in pts]
            draw.polygon(shifted, fill=fill, outline=outline)


def _draw_wrapped_line(draw: ImageDraw.ImageDraw, pts, fill, width=2, size=SIZE):
    for dx in (-size, 0, size):
        for dy in (-size, 0, size):
            shifted = [(x + dx, y + dy) for x, y in pts]
            draw.line(shifted, fill=fill, width=width)


def _add_face_shading(img: Image.Image, skin_dark, cheek_col=None, jaw_shadow=True) -> Image.Image:
    """Apply subtle painterly brow/nose/jaw shading onto a 1024x1024 face canvas."""
    overlay = Image.new("RGBA", img.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(overlay)
    w, h = img.size
    if cheek_col is not None:
        d.ellipse((int(w * 0.12), int(h * 0.48), int(w * 0.34), int(h * 0.64)), fill=(*cheek_col, 95))
        d.ellipse((int(w * 0.66), int(h * 0.48), int(w * 0.88), int(h * 0.64)), fill=(*cheek_col, 95))
    # Forehead highlight & nose bridge shadow
    d.ellipse((int(w * 0.25), int(h * 0.08), int(w * 0.75), int(h * 0.28)), fill=(255, 245, 230, 42))
    d.polygon(
        [(w * 0.46, h * 0.38), (w * 0.54, h * 0.38), (w * 0.57, h * 0.58), (w * 0.43, h * 0.58)],
        fill=(*skin_dark, 55),
    )
    if jaw_shadow:
        d.rectangle((0, int(h * 0.86), w, h), fill=(*skin_dark, 75))
    overlay = overlay.filter(ImageFilter.GaussianBlur(radius=18))
    base = img.convert("RGBA")
    out = Image.alpha_composite(base, overlay)
    return out.convert("RGB")


def _draw_cartoon_eye(
    d: ImageDraw.ImageDraw,
    cx: int,
    cy: int,
    rx: int,
    ry: int,
    sclera=(248, 250, 255),
    iris=(34, 46, 62),
    pupil=(14, 16, 22),
    outline=(35, 20, 14),
    glow_ring=None,
):
    if glow_ring is not None:
        d.ellipse((cx - rx - 14, cy - ry - 14, cx + rx + 14, cy + ry + 14), fill=glow_ring)
    d.ellipse((cx - rx - 6, cy - ry - 6, cx + rx + 6, cy + ry + 6), fill=outline)
    d.ellipse((cx - rx, cy - ry, cx + rx, cy + ry), fill=sclera)
    ir = int(min(rx, ry) * 0.64)
    d.ellipse((cx - ir, cy - ir, cx + ir, cy + ir), fill=iris)
    pr = int(ir * 0.58)
    d.ellipse((cx - pr, cy - pr, cx + pr, cy + pr), fill=pupil)
    # Crisp white catchlight
    hr = max(8, int(ir * 0.34))
    d.ellipse((cx - ir // 2 - hr // 2, cy - ir // 2 - hr // 2, cx - ir // 2 + hr, cy - ir // 2 + hr), fill=(255, 255, 255))
    d.ellipse((cx + ir // 3, cy + ir // 4, cx + ir // 3 + hr // 2, cy + ir // 4 + hr // 2), fill=(255, 255, 255))


# ---------------------------------------------------------------------------
# 1. HERO, ZOMBIE & BOSS FACE TEXTURES (512x512)
# ---------------------------------------------------------------------------

def make_face_john() -> Image.Image:
    img = _radial_gradient_bg(SS, (246, 184, 142), (206, 134, 96))
    img = _add_face_shading(img, (158, 88, 56), cheek_col=(232, 112, 92))
    d = ImageDraw.Draw(img)

    # Thick dark-brown rugged beard & mustache on lower 38% (y: 620..1024)
    beard_dark = (58, 30, 18)
    beard_mid = (84, 44, 26)
    beard_hi = (112, 64, 40)
    d.polygon(
        [(0, 560), (140, 595), (275, 635), (512, 620), (749, 635), (884, 595), (1024, 560), (1024, 1024), (0, 1024)],
        fill=beard_dark,
    )
    # Beard painterly tufts
    for bx in range(40, 1000, 75):
        d.ellipse((bx - 55, 650, bx + 55, 980), fill=beard_mid)
        d.ellipse((bx - 35, 700, bx + 35, 940), fill=beard_hi if (bx // 75) % 2 == 0 else beard_mid)
    # Chin shadow & mustache arch
    d.polygon([(260, 625), (512, 585), (764, 625), (710, 705), (512, 675), (314, 705)], fill=beard_dark)

    # Determined heroic clenched teeth grin inside beard
    d.rounded_rectangle((350, 705, 674, 805), radius=26, fill=(38, 16, 14), outline=(26, 12, 10), width=8)
    d.rounded_rectangle((366, 718, 658, 790), radius=18, fill=(248, 245, 236))
    d.line((366, 754, 658, 754), fill=(195, 185, 175), width=4)
    for tx in range(415, 620, 48):
        d.line((tx, 718, tx, 790), fill=(195, 185, 175), width=4)

    # Nose button shadow + highlight
    d.ellipse((456, 515, 568, 595), fill=(214, 142, 104), outline=(168, 98, 64), width=5)
    d.ellipse((484, 524, 540, 558), fill=(252, 206, 172))

    # Bold cartoon eyes
    _draw_cartoon_eye(d, 325, 425, 86, 76, iris=(52, 92, 128), outline=(42, 22, 14))
    _draw_cartoon_eye(d, 699, 425, 86, 76, iris=(52, 92, 128), outline=(42, 22, 14))

    # Thick angry/heroic furrowed dark-brown brows
    d.polygon([(195, 290), (435, 338), (425, 405), (185, 362)], fill=beard_dark)
    d.polygon([(829, 290), (589, 338), (599, 405), (839, 362)], fill=beard_dark)
    d.line((220, 315, 415, 355), fill=beard_hi, width=10)
    d.line((804, 315, 609, 355), fill=beard_hi, width=10)

    # Forehead scar & brow crease
    d.line((490, 335, 512, 388), fill=(150, 88, 58), width=8)
    d.line((534, 335, 512, 388), fill=(150, 88, 58), width=8)
    return img


def make_face_jenny() -> Image.Image:
    img = _radial_gradient_bg(SS, (252, 204, 172), (222, 158, 124))
    img = _add_face_shading(img, (176, 112, 84), cheek_col=(244, 134, 126))
    d = ImageDraw.Draw(img)

    # Freckles across nose & cheeks
    rng = np.random.default_rng(7)
    for _ in range(28):
        fx = int(rng.integers(240, 785))
        fy = int(rng.integers(520, 625))
        if abs(fx - 512) > 40 or fy > 540:
            d.ellipse((fx - 5, fy - 5, fx + 5, fy + 5), fill=(186, 116, 82))

    # Nose
    d.ellipse((468, 535, 556, 595), fill=(235, 168, 134), outline=(188, 122, 92), width=4)
    d.ellipse((492, 540, 534, 566), fill=(255, 224, 200))

    # Bright emerald-green expressive eyes with lashes
    _draw_cartoon_eye(d, 325, 445, 88, 80, iris=(42, 162, 96), outline=(44, 22, 18))
    _draw_cartoon_eye(d, 699, 445, 88, 80, iris=(42, 162, 96), outline=(44, 22, 18))
    # Winged lashes
    d.line((225, 415, 182, 382), fill=(36, 18, 14), width=14)
    d.line((236, 392, 204, 360), fill=(36, 18, 14), width=10)
    d.line((799, 415, 842, 382), fill=(36, 18, 14), width=14)
    d.line((788, 392, 820, 360), fill=(36, 18, 14), width=10)

    # Arched auburn brows
    brow = (146, 52, 24)
    d.polygon([(205, 325), (335, 285), (435, 330), (425, 365), (330, 325), (210, 358)], fill=brow)
    d.polygon([(819, 325), (689, 285), (589, 330), (599, 365), (694, 325), (814, 358)], fill=brow)

    # Confident smirk (clean rounded comic grin)
    d.pieslice((370, 625, 665, 795), start=12, end=158, fill=(252, 248, 244), outline=(124, 38, 38), width=10)
    # Upper lip line + subtle corner dimple
    d.arc((362, 620, 672, 730), start=14, end=155, fill=(142, 46, 46), width=10)
    d.line((658, 704, 682, 686), fill=(132, 42, 42), width=10)
    return img


def make_face_warden() -> Image.Image:
    img = _radial_gradient_bg(SS, (214, 162, 128), (168, 116, 86))
    img = _add_face_shading(img, (118, 76, 52), jaw_shadow=True)
    d = ImageDraw.Draw(img)

    # Steel helmet cheek plates & chin guard
    steel_dark = (54, 62, 74)
    steel_mid = (92, 104, 120)
    steel_hi = (148, 166, 186)
    d.polygon([(0, 480), (195, 535), (245, 770), (295, 1024), (0, 1024)], fill=steel_mid, outline=steel_dark, width=8)
    d.polygon([(1024, 480), (829, 535), (779, 770), (729, 1024), (1024, 1024)], fill=steel_mid, outline=steel_dark, width=8)
    # Rivets
    for rx, ry in [(75, 560), (75, 720), (145, 640), (949, 560), (949, 720), (879, 640)]:
        d.ellipse((rx - 16, ry - 16, rx + 16, ry + 16), fill=steel_hi, outline=steel_dark, width=4)

    # Glowing neon-cyan tactical visor band across eyes
    d.rounded_rectangle((70, 315, 954, 525), radius=48, fill=(28, 36, 46), outline=steel_hi, width=10)
    d.rounded_rectangle((105, 345, 919, 495), radius=34, fill=(18, 185, 232))
    d.rounded_rectangle((128, 365, 896, 455), radius=24, fill=(112, 246, 255))
    # Visor diagonal specular streak
    d.polygon([(200, 345), (340, 345), (245, 495), (140, 495)], fill=(230, 255, 255))
    d.polygon([(400, 345), (465, 345), (370, 495), (310, 495)], fill=(205, 252, 255))

    # Nose + grim determined mouth
    d.polygon([(470, 565), (554, 565), (542, 650), (482, 650)], fill=(154, 104, 78))
    d.rounded_rectangle((355, 725, 669, 790), radius=18, fill=(58, 30, 26), outline=(28, 16, 14), width=6)
    d.line((375, 758, 649, 758), fill=(215, 208, 196), width=12)
    return img


def make_face_zombie_basic() -> Image.Image:
    img = _radial_gradient_bg(SS, (132, 174, 104), (82, 118, 64))
    img = _add_face_shading(img, (48, 72, 38))
    d = ImageDraw.Draw(img)

    # Mottled decay blotches
    rng = np.random.default_rng(11)
    for _ in range(18):
        bx, by = int(rng.integers(60, 960)), int(rng.integers(60, 960))
        br = int(rng.integers(24, 68))
        d.ellipse((bx - br, by - br, bx + br, by + br), fill=(96, 134, 76))

    # Dark sunken eye sockets + uneven glowing pale-yellow eyes
    d.ellipse((195, 315, 445, 535), fill=(42, 56, 34))
    d.ellipse((579, 335, 829, 545), fill=(42, 56, 34))
    _draw_cartoon_eye(d, 320, 420, 82, 74, sclera=(248, 245, 168), iris=(235, 195, 52), pupil=(28, 22, 12))
    _draw_cartoon_eye(d, 704, 442, 64, 58, sclera=(248, 245, 168), iris=(235, 195, 52), pupil=(28, 22, 12))

    # Stitched scar across cheek
    d.line((650, 580, 910, 745), fill=(88, 28, 32), width=14)
    for sx, sy in [(695, 608), (745, 640), (795, 672), (845, 704)]:
        d.line((sx - 16, sy + 24, sx + 16, sy - 24), fill=(34, 24, 20), width=10)

    # Jagged bared teeth snarl
    d.rounded_rectangle((240, 670, 784, 885), radius=42, fill=(44, 14, 18), outline=(26, 10, 12), width=8)
    for i in range(6):
        tx = 272 + i * 82
        h_top = 56 if i % 2 == 0 else 72
        d.polygon([(tx, 678), (tx + 62, 678), (tx + 31, 678 + h_top)], fill=(228, 222, 185))
        d.polygon([(tx + 12, 878), (tx + 72, 878), (tx + 42, 878 - h_top + 10)], fill=(216, 208, 172))
    return img


def make_face_zombie_fast() -> Image.Image:
    img = _radial_gradient_bg(SS, (192, 178, 168), (124, 104, 102))
    img = _add_face_shading(img, (74, 48, 48))
    d = ImageDraw.Draw(img)

    # Dark claw scratches
    for sx in (180, 220, 260):
        d.line((sx, 140, sx + 125, 360), fill=(138, 18, 22), width=14)

    # Fierce crimson-orange glowing eyes
    d.ellipse((190, 320, 445, 520), fill=(48, 16, 18))
    d.ellipse((579, 320, 834, 520), fill=(48, 16, 18))
    _draw_cartoon_eye(d, 318, 420, 84, 70, sclera=(255, 118, 24), iris=(255, 42, 14), pupil=(30, 8, 8))
    _draw_cartoon_eye(d, 706, 420, 84, 70, sclera=(255, 118, 24), iris=(255, 42, 14), pupil=(30, 8, 8))

    # Blood-splattered wide snarl
    d.rounded_rectangle((205, 625, 819, 910), radius=48, fill=(56, 8, 14), outline=(28, 4, 6), width=10)
    d.polygon([(220, 880), (310, 995), (370, 880)], fill=(156, 16, 22))
    d.polygon([(640, 880), (710, 1005), (790, 880)], fill=(156, 16, 22))
    for i in range(7):
        tx = 235 + i * 82
        d.polygon([(tx, 634), (tx + 58, 634), (tx + 29, 738)], fill=(242, 232, 212))
        d.polygon([(tx + 8, 902), (tx + 66, 902), (tx + 37, 804)], fill=(232, 220, 198))
    return img


def make_face_zombie_heavy() -> Image.Image:
    img = _radial_gradient_bg(SS, (124, 144, 112), (76, 84, 78))
    img = _add_face_shading(img, (48, 42, 56))
    d = ImageDraw.Draw(img)

    # Bolted steel forehead plate
    d.rounded_rectangle((150, 75, 874, 270), radius=28, fill=(92, 100, 112), outline=(42, 46, 54), width=10)
    for bx, by in [(205, 172), (819, 172), (340, 120), (684, 120)]:
        d.ellipse((bx - 22, by - 22, bx + 22, by + 22), fill=(168, 176, 188), outline=(42, 46, 54), width=5)

    # Bruised purple-green thick brow + glowing amber eyes
    d.polygon([(170, 295), (465, 345), (450, 410), (160, 365)], fill=(66, 54, 78))
    d.polygon([(854, 295), (559, 345), (574, 410), (864, 365)], fill=(66, 54, 78))
    _draw_cartoon_eye(d, 325, 430, 82, 68, sclera=(255, 196, 48), iris=(242, 112, 14), pupil=(36, 16, 6))
    _draw_cartoon_eye(d, 699, 430, 82, 68, sclera=(255, 196, 48), iris=(242, 112, 14), pupil=(36, 16, 6))

    # Heavy jaw with jagged tusks
    d.rounded_rectangle((215, 675, 809, 890), radius=34, fill=(44, 22, 24), outline=(22, 12, 12), width=10)
    # Huge lower tusks
    d.polygon([(265, 882), (355, 882), (310, 650)], fill=(242, 232, 196), outline=(145, 130, 96))
    d.polygon([(669, 882), (759, 882), (714, 650)], fill=(242, 232, 196), outline=(145, 130, 96))
    for tx in (405, 485, 565):
        d.polygon([(tx, 882), (tx + 54, 882), (tx + 27, 775)], fill=(226, 215, 182))
    return img


def make_face_zombie_ranged() -> Image.Image:
    img = _radial_gradient_bg(SS, (78, 162, 142), (38, 96, 86))
    img = _add_face_shading(img, (24, 62, 54))
    d = ImageDraw.Draw(img)

    # 3 glowing neon-lime eyes
    for cx, cy, r in [(310, 440, 74), (714, 440, 74), (512, 265, 62)]:
        d.ellipse((cx - r - 18, cy - r - 18, cx + r + 18, cy + r + 18), fill=(24, 58, 36))
        _draw_cartoon_eye(d, cx, cy, r, int(r * 0.9), sclera=(185, 255, 64), iris=(72, 245, 32), pupil=(14, 42, 12))

    # Dripping green acid around mouth
    d.rounded_rectangle((275, 665, 749, 855), radius=42, fill=(22, 56, 24), outline=(12, 32, 14), width=8)
    acid = (132, 255, 48)
    for dx, dh in [(320, 160), (410, 210), (520, 185), (620, 230), (700, 150)]:
        d.rounded_rectangle((dx - 20, 795, dx + 20, 795 + dh), radius=18, fill=acid)
    d.ellipse((315, 705, 710, 815), fill=acid)
    return img


def make_face_zombie_explosive() -> Image.Image:
    img = _radial_gradient_bg(SS, (76, 72, 74), (36, 34, 38))
    d = ImageDraw.Draw(img)

    # Glowing fiery magma cracks across cheeks and forehead
    cracks = [
        [(120, 120), (260, 250), (350, 220), (460, 320)],
        [(900, 140), (760, 260), (680, 240), (570, 330)],
        [(90, 560), (240, 620), (320, 710)],
        [(930, 540), (790, 610), (710, 700)],
        [(512, 80), (495, 230), (535, 360)],
    ]
    for pts in cracks:
        d.line(pts, fill=(255, 92, 16), width=26)
        d.line(pts, fill=(255, 224, 72), width=10)

    # Bright orange glowing eyes & mouth
    _draw_cartoon_eye(d, 325, 435, 86, 76, sclera=(255, 224, 64), iris=(255, 118, 12), pupil=(255, 248, 190))
    _draw_cartoon_eye(d, 699, 435, 86, 76, sclera=(255, 224, 64), iris=(255, 118, 12), pupil=(255, 248, 190))
    d.rounded_rectangle((265, 670, 759, 875), radius=44, fill=(255, 102, 16), outline=(52, 18, 8), width=10)
    d.rounded_rectangle((310, 705, 714, 840), radius=28, fill=(255, 228, 92))
    return img


def make_face_zombie_armored() -> Image.Image:
    img = _radial_gradient_bg(SS, (108, 118, 128), (58, 66, 76))
    d = ImageDraw.Draw(img)

    # Scratched steel riot faceguard + visor slit
    for y in range(0, SS, 128):
        d.line((0, y, SS, y), fill=(42, 48, 56), width=8)
    d.rounded_rectangle((85, 345, 939, 505), radius=28, fill=(18, 22, 26), outline=(168, 178, 190), width=10)
    # Glowing red eyes inside slit
    _draw_cartoon_eye(d, 330, 425, 72, 48, sclera=(255, 64, 48), iris=(255, 22, 16), pupil=(255, 190, 140))
    _draw_cartoon_eye(d, 694, 425, 72, 48, sclera=(255, 64, 48), iris=(255, 22, 16), pupil=(255, 190, 140))

    # Ventilated steel respirator grill
    d.rounded_rectangle((220, 610, 804, 905), radius=34, fill=(64, 72, 82), outline=(32, 36, 42), width=10)
    for gx in range(285, 765, 68):
        d.rounded_rectangle((gx, 650, gx + 30, 865), radius=12, fill=(24, 28, 34))
    # Metallic battle scratches
    d.line((140, 180, 440, 290), fill=(195, 206, 220), width=10)
    d.line((650, 560, 880, 640), fill=(195, 206, 220), width=8)
    return img


def make_face_zombie_elite() -> Image.Image:
    img = _radial_gradient_bg(SS, (78, 52, 108), (34, 22, 52))
    img = _add_face_shading(img, (22, 14, 34))
    d = ImageDraw.Draw(img)

    # Arcane glowing magenta forehead rune
    rune = (232, 82, 255)
    d.polygon([(512, 95), (585, 195), (512, 295), (439, 195)], outline=rune, width=16)
    d.line((512, 120, 512, 270), fill=(255, 190, 255), width=12)

    # Glowing magenta demon-zombie eyes
    _draw_cartoon_eye(d, 325, 435, 84, 72, sclera=(248, 120, 255), iris=(212, 32, 255), pupil=(255, 232, 255))
    _draw_cartoon_eye(d, 699, 435, 84, 72, sclera=(248, 120, 255), iris=(212, 32, 255), pupil=(255, 232, 255))

    # Fangs
    d.rounded_rectangle((250, 675, 774, 865), radius=40, fill=(28, 12, 36), outline=(14, 6, 20), width=8)
    d.polygon([(295, 682), (385, 682), (340, 835)], fill=(246, 240, 255))
    d.polygon([(639, 682), (729, 682), (684, 835)], fill=(246, 240, 255))
    for tx in (420, 490, 560):
        d.polygon([(tx, 682), (tx + 46, 682), (tx + 23, 755)], fill=(230, 222, 244))
    return img


def make_face_zombie_giant() -> Image.Image:
    img = _radial_gradient_bg(SS, (124, 142, 92), (72, 84, 54))
    img = _add_face_shading(img, (44, 52, 32))
    d = ImageDraw.Draw(img)

    # Forehead scar & stitches
    d.line((250, 185, 740, 245), fill=(76, 30, 28), width=18)
    for sx in range(300, 710, 68):
        d.line((sx, 165, sx - 12, 255), fill=(36, 24, 18), width=12)

    # Molten-gold glowing eyes under heavy brow
    d.rectangle((145, 315, 879, 390), fill=(58, 66, 42))
    _draw_cartoon_eye(d, 320, 445, 82, 68, sclera=(255, 215, 58), iris=(255, 138, 16), pupil=(255, 248, 195))
    _draw_cartoon_eye(d, 704, 445, 82, 68, sclera=(255, 215, 58), iris=(255, 138, 16), pupil=(255, 248, 195))

    # Stitched mouth
    d.rounded_rectangle((230, 685, 794, 855), radius=34, fill=(44, 24, 20), outline=(22, 14, 10), width=8)
    for sx in range(285, 755, 74):
        d.line((sx, 660, sx, 880), fill=(36, 26, 20), width=14)
    return img


def make_face_boss_lumberjack() -> Image.Image:
    img = _radial_gradient_bg(SS, (162, 138, 124), (96, 78, 70))
    img = _add_face_shading(img, (58, 42, 38))
    d = ImageDraw.Draw(img)

    # Colossal wild dark beard covering lower 42%
    beard = (42, 24, 18)
    beard_hi = (78, 46, 34)
    d.polygon([(0, 540), (190, 585), (512, 615), (834, 585), (1024, 540), (1024, 1024), (0, 1024)], fill=beard)
    for bx in range(50, 1000, 82):
        d.ellipse((bx - 55, 620, bx + 55, 990), fill=beard_hi if (bx // 82) % 2 == 0 else beard)

    # Deep axe scar over left eye
    d.line((170, 135, 445, 615), fill=(164, 28, 32), width=26)
    d.line((182, 145, 435, 600), fill=(224, 82, 74), width=10)

    # Glowing fiery-orange eyes
    _draw_cartoon_eye(d, 325, 420, 88, 76, sclera=(255, 192, 42), iris=(255, 84, 8), pupil=(255, 246, 175))
    _draw_cartoon_eye(d, 699, 420, 88, 76, sclera=(255, 192, 42), iris=(255, 84, 8), pupil=(255, 246, 175))

    # Heavy angry brows
    d.polygon([(170, 275), (455, 335), (440, 400), (160, 345)], fill=beard)
    d.polygon([(854, 275), (569, 335), (584, 400), (864, 345)], fill=beard)

    # Snarling teeth
    d.rounded_rectangle((285, 675, 739, 835), radius=34, fill=(44, 12, 14), outline=(22, 8, 8), width=8)
    for i in range(6):
        tx = 305 + i * 70
        d.polygon([(tx, 682), (tx + 52, 682), (tx + 26, 756)], fill=(242, 232, 206))
        d.polygon([(tx + 6, 828), (tx + 58, 828), (tx + 32, 758)], fill=(232, 220, 192))
    return img


def make_face_boss_necromancer() -> Image.Image:
    img = _radial_gradient_bg(SS, (238, 234, 218), (186, 180, 162))
    d = ImageDraw.Draw(img)

    # Gold crown forehead trim
    d.rectangle((0, 0, SS, 145), fill=(198, 148, 42))
    d.rectangle((0, 130, SS, 165), fill=(122, 86, 20))
    d.ellipse((462, 32, 562, 132), fill=(52, 245, 185), outline=(88, 62, 18), width=8)

    # Dark hollow eye sockets with blazing cyan-purple fire eyes
    d.ellipse((175, 315, 455, 565), fill=(24, 16, 36))
    d.ellipse((569, 315, 849, 565), fill=(24, 16, 36))
    _draw_cartoon_eye(d, 315, 440, 82, 74, sclera=(182, 72, 255), iris=(52, 246, 232), pupil=(235, 255, 255))
    _draw_cartoon_eye(d, 709, 440, 82, 74, sclera=(182, 72, 255), iris=(52, 246, 232), pupil=(235, 255, 255))

    # Skull nasal cavity
    d.polygon([(512, 535), (456, 650), (500, 660), (512, 600), (524, 660), (568, 650)], fill=(38, 32, 42))

    # Jagged skeletal grin
    d.rounded_rectangle((235, 705, 789, 890), radius=34, fill=(32, 24, 38), outline=(72, 66, 60), width=8)
    for tx in range(260, 745, 70):
        d.rounded_rectangle((tx, 715, tx + 52, 880), radius=12, fill=(238, 234, 218))
    d.line((250, 798, 774, 798), fill=(48, 42, 44), width=10)
    return img


# ---------------------------------------------------------------------------
# 2. CLOTHING, PROPS & MATERIAL TEXTURES (512x512, seamless)
# ---------------------------------------------------------------------------

def make_cloth_flannel_red() -> Image.Image:
    # Iconic Minigore red/crimson/black lumberjack plaid weave
    yy, xx = np.mgrid[0:SIZE, 0:SIZE]
    stripe = 64
    hx = (xx % (stripe * 2)) < stripe
    hy = (yy % (stripe * 2)) < stripe

    base = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    # Bright red squares, deep crimson overlaps, dark charcoal intersections
    both_on = hx & hy
    either_on = hx ^ hy
    neither = (~hx) & (~hy)

    base[both_on] = [212, 36, 38]
    base[either_on] = [132, 20, 24]
    base[neither] = [32, 16, 18]

    # Fine diagonal twill weave + thin accent lines
    twill = (((xx + yy) % 6) < 3).astype(np.float32) * 14.0 - 7.0
    accent_x = ((xx % (stripe * 2)) == stripe // 2) | ((xx % (stripe * 2)) == stripe // 2 + 1)
    accent_y = ((yy % (stripe * 2)) == stripe // 2) | ((yy % (stripe * 2)) == stripe // 2 + 1)
    base[accent_x | accent_y] *= 0.62

    noise = (_tile_noise(SIZE, [(8, 0.6), (24, 0.4)], seed=3) - 0.5) * 18.0
    rgb = np.clip(base + twill[..., None] + noise[..., None], 0, 255).astype(np.uint8)
    return Image.fromarray(rgb, mode="RGB")


def make_cloth_tunic_emerald() -> Image.Image:
    n1 = _tile_noise(SIZE, [(6, 0.6), (18, 0.4)], seed=12)
    yy, xx = np.mgrid[0:SIZE, 0:SIZE]
    weave = (((xx % 4) < 2) ^ ((yy % 4) < 2)).astype(np.float32) * 10.0 - 5.0
    rgb = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    rgb[..., 0] = 28 + n1 * 24 + weave
    rgb[..., 1] = 128 + n1 * 42 + weave
    rgb[..., 2] = 96 + n1 * 32 + weave
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")
    d = ImageDraw.Draw(img)
    # Stitched leather trim bands
    d.rectangle((0, 0, SIZE, 38), fill=(96, 56, 30))
    d.rectangle((0, SIZE - 38, SIZE, SIZE), fill=(96, 56, 30))
    for sx in range(12, SIZE, 24):
        d.line((sx, 19, sx + 12, 19), fill=(216, 178, 122), width=3)
        d.line((sx, SIZE - 19, sx + 12, SIZE - 19), fill=(216, 178, 122), width=3)
    return img


def make_cloth_duster_armor() -> Image.Image:
    n = _tile_noise(SIZE, [(6, 0.5), (20, 0.5)], seed=21)
    rgb = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    rgb[..., 0] = 122 + n * 38
    rgb[..., 1] = 96 + n * 30
    rgb[..., 2] = 66 + n * 22
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")
    d = ImageDraw.Draw(img)
    # Riveted dark steel armor panel strip
    d.rectangle((0, 140, SIZE, 372), fill=(72, 82, 94), outline=(38, 44, 52), width=6)
    d.line((0, 152, SIZE, 152), fill=(138, 152, 168), width=4)
    for rx in range(32, SIZE, 64):
        d.ellipse((rx - 8, 168, rx + 8, 184), fill=(172, 186, 200), outline=(36, 40, 48))
        d.ellipse((rx - 8, 328, rx + 8, 344), fill=(172, 186, 200), outline=(36, 40, 48))
    return img


def make_cloth_denim() -> Image.Image:
    yy, xx = np.mgrid[0:SIZE, 0:SIZE]
    twill = (((xx + yy * 2) % 6) < 3).astype(np.float32) * 16.0 - 8.0
    n = _tile_noise(SIZE, [(6, 0.6), (22, 0.4)], seed=31)
    rgb = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    rgb[..., 0] = 44 + n * 26 + twill
    rgb[..., 1] = 74 + n * 34 + twill
    rgb[..., 2] = 138 + n * 48 + twill
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")
    d = ImageDraw.Draw(img)
    # Gold denim seam stitching
    for sy in range(10, SIZE, 22):
        d.line((16, sy, 16, sy + 12), fill=(214, 158, 62), width=3)
        d.line((24, sy, 24, sy + 12), fill=(214, 158, 62), width=3)
    return img


def make_cloth_zombie_tattered() -> Image.Image:
    n = _tile_noise(SIZE, [(5, 0.5), (16, 0.3), (32, 0.2)], seed=44)
    yy, xx = np.mgrid[0:SIZE, 0:SIZE]
    plaid = (((xx % 64) < 32) ^ ((yy % 64) < 32)).astype(np.float32)
    rgb = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    rgb[..., 0] = 62 + plaid * 24 + n * 32
    rgb[..., 1] = 74 + plaid * 18 + n * 28
    rgb[..., 2] = 66 + plaid * 14 + n * 24
    # Grime & crimson stains
    stain = _tile_noise(SIZE, [(4, 0.7), (10, 0.3)], seed=99)
    mask = stain > 0.68
    rgb[mask, 0] = np.clip(rgb[mask, 0] * 0.5 + 88, 0, 255)
    rgb[mask, 1] *= 0.45
    rgb[mask, 2] *= 0.45
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")
    d = ImageDraw.Draw(img)
    for rx, ry in [(120, 140), (340, 280), (210, 410)]:
        _draw_wrapped_line(d, [(rx, ry), (rx + 42, ry + 18), (rx + 26, ry + 54)], fill=(32, 26, 22), width=5)
    return img


def make_metal_gunmetal() -> Image.Image:
    n = _tile_noise(SIZE, [(4, 0.4), (16, 0.4), (36, 0.2)], seed=51)
    # Brushed horizontal streaks
    rng = np.random.default_rng(52)
    streaks = np.repeat(rng.normal(0.0, 10.0, (SIZE, 1)), SIZE, axis=1).astype(np.float32)
    base = 92 + n * 48 + streaks
    rgb = np.stack([base * 0.94, base * 0.98, base * 1.06], axis=-1)
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")
    d = ImageDraw.Draw(img)
    for y in (128, 384):
        d.line((0, y, SIZE, y), fill=(52, 58, 66), width=4)
        d.line((0, y + 4, SIZE, y + 4), fill=(156, 168, 182), width=2)
    for rx in range(32, SIZE, 64):
        for ry in (148, 364):
            d.ellipse((rx - 6, ry - 6, rx + 6, ry + 6), fill=(166, 178, 192), outline=(42, 46, 54))
    return img


def make_wood_stock() -> Image.Image:
    yy, xx = np.mgrid[0:SIZE, 0:SIZE].astype(np.float32)
    n = _tile_noise(SIZE, [(4, 0.6), (14, 0.4)], seed=61)
    rings = np.sin((yy / SIZE) * 2.0 * math.pi * 6.0 + n * 4.5) * 0.5 + 0.5
    rgb = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    rgb[..., 0] = 112 + rings * 56 + n * 18
    rgb[..., 1] = 60 + rings * 34 + n * 12
    rgb[..., 2] = 28 + rings * 16 + n * 8
    return Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")


def make_bark_pine() -> Image.Image:
    yy, xx = np.mgrid[0:SIZE, 0:SIZE].astype(np.float32)
    n = _tile_noise(SIZE, [(6, 0.5), (18, 0.5)], seed=71)
    ridges = np.sin((xx / SIZE) * 2.0 * math.pi * 10.0 + n * 3.0) * 0.5 + 0.5
    rgb = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    rgb[..., 0] = 74 + ridges * 58 + n * 18
    rgb[..., 1] = 44 + ridges * 32 + n * 12
    rgb[..., 2] = 28 + ridges * 18 + n * 8
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")
    d = ImageDraw.Draw(img)
    for px in range(24, SIZE, 52):
        _draw_wrapped_line(d, [(px, 0), (px + 6, 256), (px, 512)], fill=(48, 26, 16), width=5)
    return img


def make_foliage_pine() -> Image.Image:
    # Lush layered painterly pine needles (rich bright emerald to deep forest green)
    n = _tile_noise(SIZE, [(6, 0.5), (16, 0.5)], seed=81)
    rgb = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    rgb[..., 0] = 24 + n * 28
    rgb[..., 1] = 92 + n * 58
    rgb[..., 2] = 34 + n * 24
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")
    d = ImageDraw.Draw(img)
    rng = np.random.default_rng(82)
    for _ in range(180):
        cx = int(rng.integers(0, SIZE))
        cy = int(rng.integers(0, SIZE))
        col = (38, 148, 52) if rng.random() > 0.4 else (68, 186, 72)
        if rng.random() < 0.25:
            col = (22, 78, 30)
        pts = [(cx, cy - 26), (cx - 18, cy + 16), (cx + 18, cy + 16)]
        _draw_wrapped_polygon(d, pts, fill=col)
    return img


def make_stone_cliff() -> Image.Image:
    n = _tile_noise(SIZE, [(4, 0.6), (12, 0.4)], seed=91)
    rgb = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    rgb[..., 0] = 104 + n * 48
    rgb[..., 1] = 108 + n * 48
    rgb[..., 2] = 114 + n * 48
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")
    d = ImageDraw.Draw(img)
    # Faceted rock planes & cracks + moss highlights
    facets = [
        ([(0, 0), (190, 40), (160, 210), (0, 175)], (134, 138, 142)),
        ([(190, 40), (420, 10), (380, 240), (160, 210)], (96, 100, 106)),
        ([(40, 220), (280, 240), (240, 460), (20, 420)], (118, 124, 128)),
        ([(280, 240), (500, 210), (470, 480), (240, 460)], (88, 92, 98)),
    ]
    for pts, col in facets:
        _draw_wrapped_polygon(d, pts, fill=col, outline=(54, 58, 62))
    # Moss patches
    for mx, my in [(110, 48), (330, 230), (440, 410)]:
        _draw_wrapped_ellipse(d, (mx - 36, my - 18, mx + 36, my + 18), fill=(76, 138, 56))
    return img


def make_wood_plank() -> Image.Image:
    n = _tile_noise(SIZE, [(6, 0.5), (20, 0.5)], seed=101)
    rgb = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    rgb[..., 0] = 148 + n * 46
    rgb[..., 1] = 96 + n * 32
    rgb[..., 2] = 52 + n * 20
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")
    d = ImageDraw.Draw(img)
    plank_h = 128
    for row in range(4):
        y = row * plank_h
        d.line((0, y, SIZE, y), fill=(62, 36, 18), width=6)
        d.line((0, y + 5, SIZE, y + 5), fill=(196, 142, 86), width=3)
        sx = (row * 190 + 80) % SIZE
        d.line((sx, y, sx, y + plank_h), fill=(62, 36, 18), width=5)
        for ny in (y + 24, y + plank_h - 24):
            _draw_wrapped_ellipse(d, (sx + 16, ny - 5, sx + 26, ny + 5), fill=(48, 44, 42))
            _draw_wrapped_ellipse(d, (sx - 26, ny - 5, sx - 16, ny + 5), fill=(48, 44, 42))
    return img


def make_hazard_barrel() -> Image.Image:
    img = Image.new("RGB", (SIZE, SIZE), (212, 34, 28))
    d = ImageDraw.Draw(img)
    # Metallic shading & top/bottom dark bands
    d.rectangle((0, 0, SIZE, 64), fill=(52, 54, 60))
    d.rectangle((0, SIZE - 64, SIZE, SIZE), fill=(52, 54, 60))
    # Bold yellow hazard stripe band
    d.rectangle((0, 186, SIZE, 326), fill=(246, 194, 24))
    for x in range(-SIZE, SIZE * 2, 72):
        d.polygon([(x, 186), (x + 36, 186), (x - 16, 326), (x - 52, 326)], fill=(28, 26, 26))
    # Highlight & shadow strips for cylindrical pop
    d.rectangle((0, 64, SIZE, 84), fill=(242, 78, 62))
    d.rectangle((0, 178, SIZE, 186), fill=(42, 24, 22))
    d.rectangle((0, 326, SIZE, 334), fill=(42, 24, 22))
    return img


# ---------------------------------------------------------------------------
# 3. VIBRANT SEAMLESS BIOME GROUND TEXTURES (512x512)
# ---------------------------------------------------------------------------

def make_forest_albedo() -> Image.Image:
    # Bright sunlit Minigore meadow green (#56A834 base with #74C642 sunlit patches)
    n = _tile_noise(SIZE, [(4, 0.65), (12, 0.35)], seed=201)
    rgb = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    rgb[..., 0] = 86 + n * 34   # 86..120 (0x56..0x78)
    rgb[..., 1] = 166 + n * 38  # 166..204 (0xA6..0xCC)
    rgb[..., 2] = 52 + n * 18   # 52..70
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")
    d = ImageDraw.Draw(img)
    rng = np.random.default_rng(202)
    # Crisp hand-painted grass blade tufts
    for _ in range(130):
        gx = int(rng.integers(0, SIZE))
        gy = int(rng.integers(0, SIZE))
        col = (64, 138, 38) if rng.random() < 0.5 else (134, 214, 78)
        _draw_wrapped_line(d, [(gx, gy), (gx - 6, gy - 16)], fill=col, width=3)
        _draw_wrapped_line(d, [(gx + 3, gy), (gx + 5, gy - 18)], fill=col, width=3)
        _draw_wrapped_line(d, [(gx + 6, gy), (gx + 13, gy - 14)], fill=col, width=3)
    # Tiny cheerful white/yellow meadow daisies
    for _ in range(18):
        fx = int(rng.integers(0, SIZE))
        fy = int(rng.integers(0, SIZE))
        for ang in range(0, 360, 72):
            px = fx + int(7 * math.cos(math.radians(ang)))
            py = fy + int(7 * math.sin(math.radians(ang)))
            _draw_wrapped_ellipse(d, (px - 4, py - 4, px + 4, py + 4), fill=(255, 252, 238))
        _draw_wrapped_ellipse(d, (fx - 4, fy - 4, fx + 4, fy + 4), fill=(250, 210, 48))
    return img


def make_dirt_path() -> Image.Image:
    # Warm sunlit golden-ochre packed dirt (#B07D48) with small stylized pebbles
    n = _tile_noise(SIZE, [(5, 0.6), (18, 0.4)], seed=211)
    rgb = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    rgb[..., 0] = 164 + n * 34
    rgb[..., 1] = 114 + n * 28
    rgb[..., 2] = 64 + n * 20
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")
    d = ImageDraw.Draw(img)
    rng = np.random.default_rng(212)
    for _ in range(65):
        px = int(rng.integers(0, SIZE))
        py = int(rng.integers(0, SIZE))
        rx = int(rng.integers(5, 14))
        ry = int(rng.integers(4, 10))
        col = (138, 94, 52) if rng.random() < 0.5 else (204, 156, 98)
        _draw_wrapped_ellipse(d, (px - rx, py - ry, px + rx, py + ry), fill=col)
    return img


def make_water_lake() -> Image.Image:
    # Vibrant turquoise-azure stylized lake water (#1E9AD6) with crisp cyan ripples
    n = _tile_noise(SIZE, [(4, 0.65), (10, 0.35)], seed=221)
    rgb = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    rgb[..., 0] = 28 + n * 28
    rgb[..., 1] = 148 + n * 44
    rgb[..., 2] = 212 + n * 34
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")
    d = ImageDraw.Draw(img)
    rng = np.random.default_rng(222)
    for _ in range(44):
        wx = int(rng.integers(0, SIZE))
        wy = int(rng.integers(0, SIZE))
        wlen = int(rng.integers(26, 64))
        col = (156, 242, 255) if rng.random() < 0.55 else (84, 212, 246)
        _draw_wrapped_line(d, [(wx, wy), (wx + wlen // 2, wy - 4), (wx + wlen, wy)], fill=col, width=4)
    return img


def make_cobble_stone() -> Image.Image:
    img = Image.new("RGB", (SIZE, SIZE), (62, 68, 78))
    d = ImageDraw.Draw(img)
    rng = np.random.default_rng(231)
    rows = 4
    cols = 4
    cw = SIZE // cols
    ch = SIZE // rows
    for r in range(rows):
        offset = (cw // 2) if (r % 2 == 1) else 0
        for c in range(cols):
            x0 = (c * cw + offset) % SIZE
            y0 = r * ch
            shade = int(rng.integers(102, 134))
            col = (shade, shade + 6, shade + 16)
            pts = [
                (x0 + 6, y0 + 6),
                (x0 + cw - 6, y0 + 6),
                (x0 + cw - 6, y0 + ch - 6),
                (x0 + 6, y0 + ch - 6),
            ]
            _draw_wrapped_polygon(d, pts, fill=col, outline=(46, 52, 60))
            _draw_wrapped_line(d, [(x0 + 12, y0 + 12), (x0 + cw - 16, y0 + 12)], fill=(shade + 28, shade + 34, shade + 44), width=4)
    return img


def make_graveyard_albedo() -> Image.Image:
    n = _tile_noise(SIZE, [(4, 0.6), (14, 0.4)], seed=241)
    rgb = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    rgb[..., 0] = 62 + n * 28
    rgb[..., 1] = 104 + n * 36
    rgb[..., 2] = 98 + n * 32
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")
    d = ImageDraw.Draw(img)
    rng = np.random.default_rng(242)
    for _ in range(32):
        mx, my = int(rng.integers(0, SIZE)), int(rng.integers(0, SIZE))
        _draw_wrapped_ellipse(d, (mx - 22, my - 14, mx + 22, my + 14), fill=(76, 134, 108))
    for _ in range(16):
        sx, sy = int(rng.integers(0, SIZE)), int(rng.integers(0, SIZE))
        _draw_wrapped_polygon(d, [(sx, sy), (sx + 24, sy + 6), (sx + 18, sy + 24), (sx - 4, sy + 18)], fill=(122, 134, 146))
    return img


def make_snowy_wilderness_albedo() -> Image.Image:
    n = _tile_noise(SIZE, [(4, 0.65), (12, 0.35)], seed=251)
    rgb = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    rgb[..., 0] = 224 + n * 28
    rgb[..., 1] = 238 + n * 16
    rgb[..., 2] = 250 + n * 5
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")
    d = ImageDraw.Draw(img)
    for y in range(32, SIZE, 84):
        _draw_wrapped_line(d, [(0, y), (170, y - 16), (340, y + 12), (512, y)], fill=(186, 218, 246), width=8)
    return img


def make_desert_albedo() -> Image.Image:
    yy, xx = np.mgrid[0:SIZE, 0:SIZE].astype(np.float32)
    n = _tile_noise(SIZE, [(4, 0.5), (12, 0.5)], seed=261)
    ripple = np.sin((yy / SIZE) * 2.0 * math.pi * 8.0 + n * 2.4) * 0.5 + 0.5
    rgb = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    rgb[..., 0] = 208 + ripple * 32 + n * 12
    rgb[..., 1] = 152 + ripple * 28 + n * 10
    rgb[..., 2] = 74 + ripple * 20 + n * 8
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")
    d = ImageDraw.Draw(img)
    rng = np.random.default_rng(262)
    for _ in range(36):
        px, py = int(rng.integers(0, SIZE)), int(rng.integers(0, SIZE))
        _draw_wrapped_ellipse(d, (px - 8, py - 6, px + 8, py + 6), fill=(176, 94, 52))
    return img


def make_abandoned_village_albedo() -> Image.Image:
    base = make_cobble_stone()
    n = _tile_noise(SIZE, [(5, 0.7), (14, 0.3)], seed=271)
    arr = np.asarray(base, dtype=np.float32)
    # Blend warm sandy-earth dust across flagstones
    earth = np.array([154.0, 122.0, 84.0], dtype=np.float32)
    blend = np.clip((n - 0.38) * 1.4, 0.0, 0.65)[..., None]
    out = arr * (1.0 - blend) + earth * blend
    return Image.fromarray(np.clip(out, 0, 255).astype(np.uint8), mode="RGB")


def make_dark_forest_albedo() -> Image.Image:
    n = _tile_noise(SIZE, [(4, 0.6), (14, 0.4)], seed=281)
    rgb = np.zeros((SIZE, SIZE, 3), dtype=np.float32)
    rgb[..., 0] = 26 + n * 22
    rgb[..., 1] = 68 + n * 42
    rgb[..., 2] = 62 + n * 38
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8), mode="RGB")
    d = ImageDraw.Draw(img)
    rng = np.random.default_rng(282)
    for _ in range(42):
        sx, sy = int(rng.integers(0, SIZE)), int(rng.integers(0, SIZE))
        _draw_wrapped_ellipse(d, (sx - 6, sy - 6, sx + 6, sy + 6), fill=(52, 232, 198))
    return img


def make_boss_arena_albedo() -> Image.Image:
    img = Image.new("RGB", (SIZE, SIZE), (34, 32, 42))
    d = ImageDraw.Draw(img)
    # Dark carved obsidian flagstones with glowing molten orange-red cracks
    for i in range(0, SIZE, 128):
        _draw_wrapped_line(d, [(0, i), (256, i + 12), (512, i)], fill=(255, 76, 18), width=8)
        _draw_wrapped_line(d, [(0, i), (256, i + 12), (512, i)], fill=(255, 206, 62), width=3)
        _draw_wrapped_line(d, [(i, 0), (i - 10, 256), (i, 512)], fill=(255, 76, 18), width=8)
        _draw_wrapped_line(d, [(i, 0), (i - 10, 256), (i, 512)], fill=(255, 206, 62), width=3)
    rng = np.random.default_rng(291)
    for _ in range(28):
        rx, ry = int(rng.integers(0, SIZE)), int(rng.integers(0, SIZE))
        _draw_wrapped_ellipse(d, (rx - 14, ry - 10, rx + 14, ry + 10), fill=(52, 48, 62))
    return img


def main() -> None:
    _ensure_dirs()
    generators = {
        # Faces
        "face_john.png": make_face_john,
        "face_jenny.png": make_face_jenny,
        "face_warden.png": make_face_warden,
        "face_zombie_basic.png": make_face_zombie_basic,
        "face_zombie_fast.png": make_face_zombie_fast,
        "face_zombie_heavy.png": make_face_zombie_heavy,
        "face_zombie_ranged.png": make_face_zombie_ranged,
        "face_zombie_explosive.png": make_face_zombie_explosive,
        "face_zombie_armored.png": make_face_zombie_armored,
        "face_zombie_elite.png": make_face_zombie_elite,
        "face_zombie_giant.png": make_face_zombie_giant,
        "face_boss_lumberjack.png": make_face_boss_lumberjack,
        "face_boss_necromancer.png": make_face_boss_necromancer,
        # Clothing, props & materials
        "cloth_flannel_red.png": make_cloth_flannel_red,
        "cloth_tunic_emerald.png": make_cloth_tunic_emerald,
        "cloth_duster_armor.png": make_cloth_duster_armor,
        "cloth_denim.png": make_cloth_denim,
        "cloth_zombie_tattered.png": make_cloth_zombie_tattered,
        "metal_gunmetal.png": make_metal_gunmetal,
        "wood_stock.png": make_wood_stock,
        "bark_pine.png": make_bark_pine,
        "foliage_pine.png": make_foliage_pine,
        "stone_cliff.png": make_stone_cliff,
        "wood_plank.png": make_wood_plank,
        "hazard_barrel.png": make_hazard_barrel,
        # Biomes & terrain
        "forest_albedo.png": make_forest_albedo,
        "dirt_path.png": make_dirt_path,
        "water_lake.png": make_water_lake,
        "cobble_stone.png": make_cobble_stone,
        "graveyard_albedo.png": make_graveyard_albedo,
        "snowy_wilderness_albedo.png": make_snowy_wilderness_albedo,
        "desert_albedo.png": make_desert_albedo,
        "abandoned_village_albedo.png": make_abandoned_village_albedo,
        "dark_forest_albedo.png": make_dark_forest_albedo,
        "boss_arena_albedo.png": make_boss_arena_albedo,
    }
    for fname, fn in generators.items():
        img = fn()
        _save_tex(img, fname)
    print(f"[stylized_textures] Generated {len(generators)} 512x512 textures into {BLENDER_TEX_DIR} and {ASSETS_TEX_DIR}")


if __name__ == "__main__":
    main()
