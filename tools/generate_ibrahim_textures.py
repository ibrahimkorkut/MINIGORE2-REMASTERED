"""Generate photo-mapped 512x512 textures for playable hero Ibrahim from the user's selfie.

Outputs face_ibrahim.png and cloth_hoodie_grey.png into both
blender/textures/ and assets/textures/.
"""

import os
from PIL import Image, ImageEnhance, ImageOps, ImageStat

PROJECT_ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
OUT_DIRS = [
    os.path.join(PROJECT_ROOT, "blender", "textures"),
    os.path.join(PROJECT_ROOT, "assets", "textures"),
]
SELFIE_PATH = (
    r"C:/Users/ibrahim/.gemini/antigravity/brain/"
    r"6f79baf5-1193-432a-a845-027534bb648e/.user_uploaded/"
    r"media_1797189378141_e11064d5.jpg"
)


def generate_face_ibrahim(src_img, size=512):
    # Tight portrait crop capturing messy dark hair, brows, eyes, nose, mouth, and chin
    crop_box = (252, 182, 748, 764)
    cropped = src_img.crop(crop_box).resize((size, size), Image.Resampling.LANCZOS)
    # Calibrate brightness so PBR sun lighting preserves natural skin tones without washout
    cropped = ImageEnhance.Brightness(cropped).enhance(0.92)
    cropped = ImageEnhance.Contrast(cropped).enhance(1.06)
    cropped = ImageEnhance.Sharpness(cropped).enhance(1.12)
    return cropped.convert("RGB")


def generate_cloth_hoodie_grey(src_img, size=512):
    # Sample lowest-variance pure heather-grey fleece patch directly from the user's hoodie
    patch = src_img.crop((740, 620, 836, 716))
    pw, ph = patch.size

    # Build a 2x2 mirrored tile for seamless UV wrapping across torso, arms, and hood
    tile = Image.new("RGB", (pw * 2, ph * 2))
    patch_mx = ImageOps.mirror(patch)
    patch_my = ImageOps.flip(patch)
    patch_mxy = ImageOps.flip(patch_mx)
    tile.paste(patch, (0, 0))
    tile.paste(patch_mx, (pw, 0))
    tile.paste(patch_my, (0, ph))
    tile.paste(patch_mxy, (pw, ph))

    hoodie = tile.resize((size, size), Image.Resampling.LANCZOS)
    # Calibrate mean luminance to ~138 sRGB so PBR renders medium heather grey, not white
    mean_l = sum(ImageStat.Stat(hoodie).mean[:3]) / 3.0
    if mean_l > 1.0:
        factor = max(0.6, min(1.5, 138.0 / mean_l))
        hoodie = ImageEnhance.Brightness(hoodie).enhance(factor)
    hoodie = ImageEnhance.Contrast(hoodie).enhance(1.08)
    return hoodie.convert("RGB")


def main():
    if not os.path.exists(SELFIE_PATH):
        raise FileNotFoundError(f"Selfie source not found: {SELFIE_PATH}")

    src_img = Image.open(SELFIE_PATH).convert("RGB")
    face = generate_face_ibrahim(src_img, 512)
    hoodie = generate_cloth_hoodie_grey(src_img, 512)

    for out_dir in OUT_DIRS:
        os.makedirs(out_dir, exist_ok=True)
        face.save(os.path.join(out_dir, "face_ibrahim.png"), "PNG")
        hoodie.save(os.path.join(out_dir, "cloth_hoodie_grey.png"), "PNG")
        print(f"Saved photo-mapped Ibrahim textures into {out_dir}")


if __name__ == "__main__":
    main()
