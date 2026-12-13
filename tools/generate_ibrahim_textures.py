"""Generate Minigore 2 stylized 512x512 textures for playable hero Ibrahim.

Outputs face_ibrahim.png and cloth_hoodie_grey.png into both
blender/textures/ and assets/textures/.
"""

import math
import os
import random
from PIL import Image, ImageDraw, ImageFilter

PROJECT_ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
OUT_DIRS = [
    os.path.join(PROJECT_ROOT, "blender", "textures"),
    os.path.join(PROJECT_ROOT, "assets", "textures"),
]


def _clamp_u8(val):
    return max(0, min(255, int(round(val))))


def _lerp_rgb(c0, c1, t):
    t = max(0.0, min(1.0, t))
    return (
        _clamp_u8(c0[0] + (c1[0] - c0[0]) * t),
        _clamp_u8(c0[1] + (c1[1] - c0[1]) * t),
        _clamp_u8(c0[2] + (c1[2] - c0[2]) * t),
    )


def generate_face_ibrahim(size=512):
    # Warm fair-olive base gradient matching Minigore 2 painted heads
    img = Image.new("RGBA", (size, size), (223, 172, 144, 255))
    px = img.load()
    cx, cy = size * 0.5, size * 0.46
    for y in range(size):
        for x in range(size):
            dx = (x - cx) / (size * 0.5)
            dy = (y - cy) / (size * 0.5)
            edge_d = min(1.0, math.hypot(dx * 0.92, dy * 0.86))
            col = _lerp_rgb((232, 184, 156), (194, 138, 110), edge_d ** 1.35)
            px[x, y] = (*col, 255)

    # Soft forehead glow & rosy cheeks
    overlay = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    od = ImageDraw.Draw(overlay)
    od.ellipse([128, 36, 384, 138], fill=(246, 208, 182, 120))
    od.ellipse([66, 260, 178, 336], fill=(224, 132, 112, 72))
    od.ellipse([334, 260, 446, 336], fill=(224, 132, 112, 72))
    # Subtle nose bridge & chin shadow
    od.rounded_rectangle([226, 178, 286, 286], radius=24, fill=(186, 128, 102, 58))
    od.ellipse([178, 412, 334, 488], fill=(168, 112, 90, 62))
    # Subtle youthful upper-lip shadow & under-eye warmth
    od.rounded_rectangle([196, 334, 316, 354], radius=9, fill=(142, 98, 84, 48))
    overlay = overlay.filter(ImageFilter.GaussianBlur(radius=14))
    img = Image.alpha_composite(img, overlay)

    draw = ImageDraw.Draw(img)

    # Dark wavy hair fringe along the very top edge (blends with 3D hair tufts)
    hair_dark = (28, 22, 20, 255)
    hair_mid = (46, 36, 33, 255)
    draw.rectangle([0, 0, size, 38], fill=hair_dark)
    scallops = [
        (36, 34, 52),
        (106, 40, 56),
        (182, 46, 58),
        (258, 48, 60),
        (336, 45, 58),
        (410, 39, 54),
        (476, 34, 50),
    ]
    for sx, sy, sr in scallops:
        draw.ellipse([sx - sr, sy - sr, sx + sr, sy + sr], fill=hair_dark)
        draw.ellipse([sx - sr * 0.55, sy - sr * 0.72, sx + sr * 0.55, sy + sr * 0.15], fill=hair_mid)

    # Eyebrows (calm, confident horizontal-set dark espresso matching photo)
    brow_col = (34, 24, 20, 255)
    brow_hi = (66, 50, 43, 255)
    # Left brow (slightly lower inner corner for composed look)
    draw.polygon([(94, 158), (212, 164), (210, 187), (96, 182)], fill=brow_col)
    draw.line([(98, 161), (208, 167)], fill=brow_hi, width=5)
    # Right brow
    draw.polygon([(300, 164), (418, 158), (416, 182), (302, 187)], fill=brow_col)
    draw.line([(304, 167), (414, 161)], fill=brow_hi, width=5)

    # Large expressive Minigore 2 cartoon eyes with warm brown irises
    for ecx, icx in ((164, 171), (348, 341)):
        ecy = 224
        # Soft upper eyelid crease
        draw.arc([ecx - 54, ecy - 54, ecx + 54, ecy + 34], 195, 345, fill=(138, 86, 66, 180), width=4)
        # Sclera & dark outline
        draw.ellipse([ecx - 48, ecy - 44, ecx + 48, ecy + 44], fill=(247, 246, 244, 255), outline=(26, 18, 15, 255), width=6)
        # Dark brown iris + inner ring + pupil
        draw.ellipse([icx - 26, ecy - 25, icx + 26, ecy + 27], fill=(74, 42, 26, 255))
        draw.ellipse([icx - 20, ecy - 19, icx + 20, ecy + 21], fill=(50, 28, 17, 255))
        draw.ellipse([icx - 13, ecy - 12, icx + 13, ecy + 14], fill=(18, 10, 7, 255))
        # Crisp white catchlights
        draw.ellipse([icx - 16, ecy - 18, icx - 4, ecy - 6], fill=(255, 255, 255, 255))
        draw.ellipse([icx + 6, ecy + 4, icx + 13, ecy + 11], fill=(255, 255, 255, 220))

    # Stylized rounded nose button
    draw.ellipse([226, 254, 286, 294], fill=(208, 144, 114, 255), outline=(146, 94, 74, 255), width=3)
    draw.ellipse([240, 260, 270, 276], fill=(246, 206, 184, 235))

    # Calm confident slight smirk (matching uploaded portrait vibe cleanly)
    draw.polygon(
        [(194, 360), (256, 368), (320, 353), (298, 384), (256, 390), (214, 383)],
        fill=(182, 112, 98, 255),
    )
    draw.line([(188, 358), (222, 368), (256, 370), (294, 364), (326, 350)], fill=(78, 42, 36, 255), width=7, joint="curve")
    draw.arc([218, 376, 294, 404], 15, 165, fill=(142, 86, 76, 170), width=4)

    return img.convert("RGB")


def generate_cloth_hoodie_grey(size=512):
    rng = random.Random(20261213)
    img = Image.new("RGB", (size, size), (186, 191, 197))
    px = img.load()
    for y in range(size):
        row_wave = math.sin(y * 0.45) * 4.0
        for x in range(size):
            knit = math.sin(x * 0.65 + (y % 2) * 1.4) * 3.0
            fleck = rng.randint(-12, 10)
            if rng.random() < 0.09:
                fleck -= 14
            elif rng.random() < 0.06:
                fleck += 11
            base = 188 + row_wave + knit + fleck
            r = _clamp_u8(base - 1)
            g = _clamp_u8(base + 1)
            b = _clamp_u8(base + 4)
            px[x, y] = (r, g, b)

    # Subtle seam stitches along borders for chunky stylized readability
    draw = ImageDraw.Draw(img)
    for y in range(16, size, 32):
        draw.line([(12, y), (12, y + 14)], fill=(142, 147, 154), width=3)
        draw.line([(size - 13, y), (size - 13, y + 14)], fill=(142, 147, 154), width=3)
    return img.filter(ImageFilter.GaussianBlur(radius=0.5))


def main():
    face = generate_face_ibrahim(512)
    hoodie = generate_cloth_hoodie_grey(512)

    for out_dir in OUT_DIRS:
        os.makedirs(out_dir, exist_ok=True)
        face.save(os.path.join(out_dir, "face_ibrahim.png"), "PNG")
        hoodie.save(os.path.join(out_dir, "cloth_hoodie_grey.png"), "PNG")
        print(f"Saved Ibrahim textures into {out_dir}")


if __name__ == "__main__":
    main()
