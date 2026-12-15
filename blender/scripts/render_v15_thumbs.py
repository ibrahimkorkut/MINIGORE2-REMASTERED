"""Render 16 V1.5 playable hero portraits (192x192 RGBA) into assets/ui/thumbs/
using render_ui_thumbs.py's render_hero().
"""

import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

from render_ui_thumbs import render_hero

V15_THUMB_SPECS = [
    ("assets/characters/grandpa_hero_lod0.glb", "hero_grandpa.png"),
    ("assets/characters/grandma_hero_lod0.glb", "hero_grandma.png"),
    ("assets/characters/jerry_hero_lod0.glb", "hero_jerry.png"),
    ("assets/characters/kid_hero_lod0.glb", "hero_kid.png"),
    ("assets/characters/hookchamp_hero_lod0.glb", "hero_hookchamp.png"),
    ("assets/characters/sensei_hero_lod0.glb", "hero_sensei.png"),
    ("assets/characters/envirobear_hero_lod0.glb", "hero_envirobear.png"),
    ("assets/characters/easterbunny_hero_lod0.glb", "hero_easterbunny.png"),
    ("assets/characters/flylord_hero_lod0.glb", "hero_flylord.png"),
    ("assets/characters/furry_hero_lod0.glb", "hero_furry.png"),
    ("assets/characters/undeadjenny_hero_lod0.glb", "hero_undeadjenny.png"),
    ("assets/characters/zombieville_hero_lod0.glb", "hero_zombieville.png"),
    ("assets/characters/whitegangster_hero_lod0.glb", "hero_whitegangster.png"),
    ("assets/characters/xmasgore_hero_lod0.glb", "hero_xmasgore.png"),
    ("assets/characters/evanhsu_hero_lod0.glb", "hero_evanhsu.png"),
    ("assets/characters/minipenguin_hero_lod0.glb", "hero_minipenguin.png"),
]


def main():
    for rel_path, out_name in V15_THUMB_SPECS:
        render_hero(rel_path, out_name)
        print(f"Rendered {out_name}")


if __name__ == "__main__":
    main()
