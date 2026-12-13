#!/usr/bin/env python3
"""Transcode authentic Minigore 2 OGG music & SFX into 44.1 kHz 16-bit stereo WAVs."""

from __future__ import annotations

import shutil
import subprocess
import sys
from pathlib import Path

PROJECT_ROOT = Path(__file__).resolve().parents[1]
SRC_ASSETS = PROJECT_ROOT / "vendor" / "minigore2_unity_assets" / "Assets"
DST_AUDIO = PROJECT_ROOT / "assets" / "audio"

FFMPEG = Path(r"C:\ffmpeg\bin\ffmpeg.exe")
if not FFMPEG.exists():
    found = shutil.which("ffmpeg")
    if found:
        FFMPEG = Path(found)

AUDIO_MAP: dict[str, str] = {
    "pistol_fire": "Sounds/RangedWeapon_SFX/Weapon_MG_Single_01.ogg",
    "shotgun_fire": "Sounds/RangedWeapon_SFX/Weapon_Shotgun_04.ogg",
    "rifle_fire": "Sounds/RangedWeapon_SFX/Weapon_M60_SingleShot_01.ogg",
    "minigun_fire": "Sounds/RangedWeapon_SFX/Weapon_Minigun_SingleShot_01.ogg",
    "grenade_fire": "Sounds/RangedWeapon_SFX/Weapon_Grenade_Launch_01.ogg",
    "chainsaw_loop": "Sounds/MeleeWeapon_SFX/Chainsaw_Loop_01.ogg",
    "reload": "Sounds/RangedWeapon_SFX/Weapon_Shotgun_Load.ogg",
    "explosion": "Sounds/RangedWeapon_SFX/Weapon_Grenade_Explode_01.ogg",
    "zombie_groan": "Sounds/Zombie_SFX/ZombieNormal_01.ogg",
    "zombie_hit": "Sounds/Zombie_SFX/ZombieDamage_Splat_01.ogg",
    "zombie_death": "Sounds/Zombie_SFX/ZombieDamage_Voice_01.ogg",
    "player_hit": "Sounds/PlayerCharacter_SFX/CharacterTakingDamage.ogg",
    "coin_pickup": "Sounds/Pickup_SFX/Coin.ogg",
    "medkit_pickup": "Sounds/Pickup_SFX/HealthPickup_01.ogg",
    "rage_activate": "Sounds/Pickup_SFX/HeroGetClover.ogg",
    "boss_roar": "Sounds/Boss_SFX/Monstrosity_Voice_01.ogg",
    "ui_click": "Sounds/Menu_SFX/Menu_Button.ogg",
    "bgm_combat": "Music/SunnyLake.ogg",
    "bgm_menu": "Music/Menu.ogg",
}


def main() -> int:
    if not FFMPEG.exists():
        print(f"ERROR: ffmpeg not found at {FFMPEG}", file=sys.stderr)
        return 1
    if not SRC_ASSETS.exists():
        print(f"ERROR: vendor assets missing at {SRC_ASSETS}", file=sys.stderr)
        return 1

    DST_AUDIO.mkdir(parents=True, exist_ok=True)
    converted = 0
    for out_id, rel_src in AUDIO_MAP.items():
        src = SRC_ASSETS / rel_src
        dst = DST_AUDIO / f"{out_id}.wav"
        if not src.exists():
            print(f"ERROR: missing source audio {src}", file=sys.stderr)
            return 1
        cmd = [
            str(FFMPEG),
            "-y",
            "-loglevel",
            "error",
            "-i",
            str(src),
            "-ar",
            "44100",
            "-ac",
            "2",
            "-sample_fmt",
            "s16",
            str(dst),
        ]
        subprocess.run(cmd, check=True)
        converted += 1

    print(f"AUDIO_IMPORT_COMPLETE: {converted}/{len(AUDIO_MAP)} WAV files transcoded from Minigore 2 OGGs.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
