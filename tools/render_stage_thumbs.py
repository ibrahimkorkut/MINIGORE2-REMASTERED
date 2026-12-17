"""Captures live Vulkan stage thumbnails (224x126) for all 7 biomes and builds
a 4x5 visual contact sheet (documentation/ui_thumbs_sheet.png) of all 20 UI thumbnails.
"""

import os
import subprocess
import sys
from PIL import Image, ImageDraw, ImageEnhance, ImageFilter

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
THUMBS_DIR = os.path.join(ROOT, "assets", "ui", "thumbs")
EXE_PATH = os.path.join(
    ROOT, "target", "x86_64-pc-windows-gnu", "release", "minigore2_remastered.exe"
)
SHEET_PATH = os.path.join(ROOT, "documentation", "ui_thumbs_sheet.png")

STAGES = [
    ("forest", "stage_forest.png"),
    ("graveyard", "stage_graveyard.png"),
    ("snow", "stage_snow.png"),
    ("desert", "stage_desert.png"),
    ("village", "stage_village.png"),
    ("dark_forest", "stage_dark_forest.png"),
    ("boss", "stage_boss_arena.png"),
    ("autumn_timberland", "stage_autumn_timberland.png"),
    ("plague_mire", "stage_plague_mire.png"),
    ("frostbite_summit", "stage_frostbite_summit.png"),
    ("blood_moon_crypt", "stage_blood_moon_crypt.png"),
    ("red_canyon_outpost", "stage_red_canyon_outpost.png"),
    ("burning_hamlet", "stage_burning_hamlet.png"),
    ("emerald_glade", "stage_emerald_glade.png"),
    ("frozen_catacombs", "stage_frozen_catacombs.png"),
    ("obsidian_wastes", "stage_obsidian_wastes.png"),
    ("foggy_logging_camp", "stage_foggy_logging_camp.png"),
    ("midnight_briar", "stage_midnight_briar.png"),
    ("glacial_bastion", "stage_glacial_bastion.png"),
    ("hellfire_sanctum", "stage_hellfire_sanctum.png"),
]

ALL_20 = [
    ("HERO: John", "hero_john.png"),
    ("HERO: Jenny", "hero_jenny.png"),
    ("HERO: Warden", "hero_warden.png"),
    ("WPN: Pistol", "weapon_pistol.png"),
    ("WPN: Shotgun", "weapon_shotgun.png"),
    ("WPN: Rifle", "weapon_assault_rifle.png"),
    ("WPN: Minigun", "weapon_minigun.png"),
    ("WPN: Grenade", "weapon_grenade_launcher.png"),
    ("WPN: Chainsaw", "weapon_chainsaw.png"),
    ("PASS: Vitality", "passive_max_hp.png"),
    ("PASS: Agility", "passive_move_speed.png"),
    ("PASS: Armor", "passive_armor.png"),
    ("PASS: Magnet", "passive_magnet.png"),
    ("STG1: Forest", "stage_forest.png"),
    ("STG2: Graveyard", "stage_graveyard.png"),
    ("STG3: Snow", "stage_snow.png"),
    ("STG4: Desert", "stage_desert.png"),
    ("STG5: Village", "stage_village.png"),
    ("STG6: DarkForest", "stage_dark_forest.png"),
    ("STG7: BossArena", "stage_boss_arena.png"),
]


def capture_stages():
    os.makedirs(THUMBS_DIR, exist_ok=True)
    if not os.path.isfile(EXE_PATH):
        raise FileNotFoundError(f"Release binary missing: {EXE_PATH}")

    for biome_flag, out_name in STAGES:
        raw_path = os.path.join(THUMBS_DIR, f"_raw_{biome_flag}.png")
        out_path = os.path.join(THUMBS_DIR, out_name)
        cmd = [
            EXE_PATH,
            "--smoke-test-frames",
            "8",
            "--screen",
            "combat",
            "--biome",
            biome_flag,
            "--screenshot",
            raw_path,
        ]
        res = subprocess.run(cmd, cwd=ROOT, check=False, capture_output=True, text=True)
        if not os.path.isfile(raw_path):
            print(res.stdout)
            print(res.stderr, file=sys.stderr)
            raise RuntimeError(f"Failed capturing stage {biome_flag} (exit={res.returncode})")

        with Image.open(raw_path) as im:
            im = im.convert("RGB")
            w, h = im.size
            top_frac = 0.31 if biome_flag == "boss" else 0.25
            crop_box = (int(w * 0.18), int(h * top_frac), int(w * 0.82), int(h * (top_frac + 0.56)))
            cropped = im.crop(crop_box)
            resized = cropped.resize((224, 126), Image.Resampling.LANCZOS)
            sharpened = resized.filter(ImageFilter.UnsharpMask(radius=1.0, percent=80, threshold=2))
            sharpened = ImageEnhance.Contrast(sharpened).enhance(1.06)
            sharpened.save(out_path, "PNG", optimize=True)

        os.remove(raw_path)
        print(f"Captured {out_name}")


def build_contact_sheet():
    cols = 5
    rows = 4
    cell_w, cell_h = 240, 170
    sheet = Image.new("RGB", (cols * cell_w, rows * cell_h), (24, 18, 16))
    draw = ImageDraw.Draw(sheet)

    for idx, (label, fname) in enumerate(ALL_20):
        c = idx % cols
        r = idx // cols
        x0 = c * cell_w + 8
        y0 = r * cell_h + 8
        path = os.path.join(THUMBS_DIR, fname)
        if os.path.isfile(path):
            with Image.open(path) as im:
                im = im.convert("RGBA")
                max_w, max_h = cell_w - 16, cell_h - 38
                im.thumbnail((max_w, max_h), Image.Resampling.LANCZOS)
                tile = Image.new("RGBA", (max_w, max_h), (38, 29, 25, 255))
                ox = (max_w - im.width) // 2
                oy = (max_h - im.height) // 2
                tile.paste(im, (ox, oy), im)
                sheet.paste(tile.convert("RGB"), (x0, y0))
        draw.rectangle([x0, y0, x0 + cell_w - 17, y0 + cell_h - 39], outline=(232, 174, 52), width=2)
        draw.text((x0 + 4, y0 + cell_h - 32), label, fill=(255, 210, 74))

    os.makedirs(os.path.dirname(SHEET_PATH), exist_ok=True)
    sheet.save(SHEET_PATH, "PNG")
    print(f"Wrote contact sheet: {SHEET_PATH}")


if __name__ == "__main__":
    capture_stages()
    build_contact_sheet()
