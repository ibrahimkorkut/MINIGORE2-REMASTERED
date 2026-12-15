"""Render 192x192 RGBA thumbnails for the 9 new V1.6 weapons into assets/ui/thumbs/."""

import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

from render_ui_thumbs import render_weapon

V16_WEAPON_THUMBS = [
    ("assets/weapons/weapon_super_shotgun.glb", "weapon_super_shotgun.png"),
    ("assets/weapons/weapon_sheep_launcher.glb", "weapon_sheep_launcher.png"),
    ("assets/weapons/weapon_penguin_pistol.glb", "weapon_penguin_pistol.png"),
    ("assets/weapons/weapon_bomb.glb", "weapon_bomb.png"),
    ("assets/weapons/weapon_axe.glb", "weapon_axe.png"),
    ("assets/weapons/weapon_axe_silver.glb", "weapon_axe_silver.png"),
    ("assets/weapons/weapon_hammer.glb", "weapon_hammer.png"),
    ("assets/weapons/weapon_sabre.glb", "weapon_sabre.png"),
    ("assets/weapons/weapon_sword.glb", "weapon_sword.png"),
]


def main():
    for rel, out in V16_WEAPON_THUMBS:
        render_weapon(rel, out)
        print(f"Rendered {out}")


if __name__ == "__main__":
    main()
