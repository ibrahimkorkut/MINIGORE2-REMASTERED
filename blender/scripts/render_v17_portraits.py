"""Render 7 V1.7 Story Mode speaker portraits (192x192 RGBA) into assets/ui/thumbs/
using render_ui_thumbs.py's render_hero().
"""

import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

from render_ui_thumbs import render_hero

V17_PORTRAIT_SPECS = [
    ("assets/bosses/boss_metusalem_lod0.glb", "portrait_metusalem.png"),
    ("assets/environments/prop_merchant_idle.glb", "portrait_merchant.png"),
    ("assets/bosses/boss_wormwolf_lod0.glb", "portrait_wormwolf.png"),
    ("assets/bosses/boss_lumberjack_titan_lod0.glb", "portrait_lumberjack.png"),
    ("assets/bosses/boss_frankenstein_lod0.glb", "portrait_frankenstein.png"),
    ("assets/bosses/boss_winter_general_lod0.glb", "portrait_winter.png"),
    ("assets/bosses/boss_cossack_general_lod0.glb", "portrait_cossack.png"),
]


def main():
    for rel_path, out_name in V17_PORTRAIT_SPECS:
        render_hero(rel_path, out_name)
        print(f"Rendered {out_name}")


if __name__ == "__main__":
    main()
