#!/usr/bin/env python3
"""Synchronize curated Minigore 2 V1.5-V1.7 OGG music, vox, and SFX assets."""

from __future__ import annotations

import json
import shutil
import sys
from dataclasses import dataclass
from pathlib import Path

PROJECT_ROOT = Path(__file__).resolve().parents[1]
SRC_ASSETS = PROJECT_ROOT / "vendor" / "minigore2_unity_assets" / "Assets"
DST_AUDIO = PROJECT_ROOT / "assets" / "audio"
MANIFEST_PATH = DST_AUDIO / "audio_manifest.json"


@dataclass(frozen=True)
class AudioEntry:
    id: str
    kind: str  # "music" | "vox" | "sfx"
    dst_rel: str  # relative to PROJECT_ROOT, e.g. "assets/audio/music/menu.ogg"
    src_rel: str  # relative to SRC_ASSETS


MUSIC_ENTRIES: tuple[AudioEntry, ...] = (
    AudioEntry("music_menu", "music", "assets/audio/music/menu.ogg", "Music/Menu.ogg"),
    AudioEntry("music_sunny_lake", "music", "assets/audio/music/sunny_lake.ogg", "Music/SunnyLake.ogg"),
    AudioEntry("music_frozen_plains", "music", "assets/audio/music/frozen_plains.ogg", "Music/FrozenPlains.ogg"),
    AudioEntry("music_graveyard", "music", "assets/audio/music/graveyard.ogg", "Music/Graveyard.ogg"),
    AudioEntry("music_night_forest", "music", "assets/audio/music/night_forest.ogg", "Music/NightForest.ogg"),
)

VOX_ENTRIES: tuple[AudioEntry, ...] = (
    # JohnGore - Start
    AudioEntry("vox_john_start_1", "vox", "assets/audio/vox/vox_john_start_1.ogg", "Vox/JohnGore/PartyTime01.ogg"),
    AudioEntry("vox_john_start_2", "vox", "assets/audio/vox/vox_john_start_2.ogg", "Vox/JohnGore/Time2KickAss02.ogg"),
    AudioEntry("vox_john_start_3", "vox", "assets/audio/vox/vox_john_start_3.ogg", "Vox/JohnGore/GreatAnotherNight01.ogg"),
    # JohnGore - Kill / Combo
    AudioEntry("vox_john_kill_1", "vox", "assets/audio/vox/vox_john_kill_1.ogg", "Vox/JohnGore/Awesome01.ogg"),
    AudioEntry("vox_john_kill_2", "vox", "assets/audio/vox/vox_john_kill_2.ogg", "Vox/JohnGore/Goretastic01.ogg"),
    AudioEntry("vox_john_kill_3", "vox", "assets/audio/vox/vox_john_kill_3.ogg", "Vox/JohnGore/Goretastic02.ogg"),
    AudioEntry("vox_john_kill_4", "vox", "assets/audio/vox/vox_john_kill_4.ogg", "Vox/JohnGore/TenInRow01.ogg"),
    AudioEntry("vox_john_kill_5", "vox", "assets/audio/vox/vox_john_kill_5.ogg", "Vox/JohnGore/OneHundredAlready02.ogg"),
    AudioEntry("vox_john_kill_6", "vox", "assets/audio/vox/vox_john_kill_6.ogg", "Vox/JohnGore/TakesCareOfThat01.ogg"),
    # JohnGore - Beast
    AudioEntry("vox_john_beast_1", "vox", "assets/audio/vox/vox_john_beast_1.ogg", "Vox/JohnGore/Beast01.ogg"),
    AudioEntry("vox_john_beast_2", "vox", "assets/audio/vox/vox_john_beast_2.ogg", "Vox/JohnGore/Beast02.ogg"),
    AudioEntry("vox_john_beast_3", "vox", "assets/audio/vox/vox_john_beast_3.ogg", "Vox/JohnGore/Beast03.ogg"),
    # JohnGore - Boss
    AudioEntry("vox_john_boss_1", "vox", "assets/audio/vox/vox_john_boss_1.ogg", "Vox/JohnGore/WhatTheHeckIsThat01.ogg"),
    AudioEntry("vox_john_boss_2", "vox", "assets/audio/vox/vox_john_boss_2.ogg", "Vox/JohnGore/MomSaidNoHugeMonsters01.ogg"),
    AudioEntry("vox_john_boss_3", "vox", "assets/audio/vox/vox_john_boss_3.ogg", "Vox/JohnGore/LooksEvil01.ogg"),
    # JohnGore - Hit
    AudioEntry("vox_john_hit_1", "vox", "assets/audio/vox/vox_john_hit_1.ogg", "Vox/JohnGore/PlayerTakingDamage01.ogg"),
    AudioEntry("vox_john_hit_2", "vox", "assets/audio/vox/vox_john_hit_2.ogg", "Vox/JohnGore/PlayerTakingDamage02.ogg"),
    AudioEntry("vox_john_hit_3", "vox", "assets/audio/vox/vox_john_hit_3.ogg", "Vox/JohnGore/Gah01.ogg"),
    # JohnGore - Death
    AudioEntry("vox_john_death_1", "vox", "assets/audio/vox/vox_john_death_1.ogg", "Vox/JohnGore/BadFeeling02.ogg"),
    # JohnGore - Story lines
    AudioEntry("vox_john_story_night", "vox", "assets/audio/vox/vox_john_story_night.ogg", "Vox/JohnGore/NightOfTheLivingDead01.ogg"),
    AudioEntry("vox_john_story_undead", "vox", "assets/audio/vox/vox_john_story_undead.ogg", "Vox/JohnGore/Undead01.ogg"),
    AudioEntry("vox_john_story_cossack", "vox", "assets/audio/vox/vox_john_story_cossack.ogg", "Vox/JohnGore/UndeadCossackArmy01.ogg"),
    AudioEntry("vox_john_story_zoo", "vox", "assets/audio/vox/vox_john_story_zoo.ogg", "Vox/JohnGore/ThisIsGoddamnZoo01.ogg"),
    AudioEntry("vox_john_story_bleeds", "vox", "assets/audio/vox/vox_john_story_bleeds.ogg", "Vox/JohnGore/IfItBleeds01.ogg"),
    AudioEntry("vox_john_story_wife", "vox", "assets/audio/vox/vox_john_story_wife.ogg", "Vox/JohnGore/WifeCanBeMoreScary01.ogg"),
    AudioEntry("vox_john_story_super", "vox", "assets/audio/vox/vox_john_story_super.ogg", "Vox/JohnGore/Super01.ogg"),
    # Santa - Start
    AudioEntry("vox_santa_start_1", "vox", "assets/audio/vox/vox_santa_start_1.ogg", "Vox/Santa/YoHoHo01.ogg"),
    AudioEntry("vox_santa_start_2", "vox", "assets/audio/vox/vox_santa_start_2.ogg", "Vox/Santa/HowYouDoing01.ogg"),
    # Santa - Kill
    AudioEntry("vox_santa_kill_1", "vox", "assets/audio/vox/vox_santa_kill_1.ogg", "Vox/Santa/Haha02.ogg"),
    AudioEntry("vox_santa_kill_2", "vox", "assets/audio/vox/vox_santa_kill_2.ogg", "Vox/Santa/ComeHereSoSantaCanEatYou02.ogg"),
    AudioEntry("vox_santa_kill_3", "vox", "assets/audio/vox/vox_santa_kill_3.ogg", "Vox/Santa/SantaIsHappy01.ogg"),
    # Santa - Beast
    AudioEntry("vox_santa_beast_1", "vox", "assets/audio/vox/vox_santa_beast_1.ogg", "Vox/Santa/Beast01.ogg"),
    AudioEntry("vox_santa_beast_2", "vox", "assets/audio/vox/vox_santa_beast_2.ogg", "Vox/Santa/Beast02.ogg"),
    AudioEntry("vox_santa_beast_3", "vox", "assets/audio/vox/vox_santa_beast_3.ogg", "Vox/Santa/Beast03.ogg"),
    # Santa - Boss / Clover
    AudioEntry("vox_santa_boss_1", "vox", "assets/audio/vox/vox_santa_boss_1.ogg", "Vox/Santa/BeastEatYouAll02.ogg"),
    AudioEntry("vox_santa_clover_1", "vox", "assets/audio/vox/vox_santa_clover_1.ogg", "Vox/Santa/Clovers01.ogg"),
    AudioEntry("vox_santa_clover_2", "vox", "assets/audio/vox/vox_santa_clover_2.ogg", "Vox/Santa/JustLoveClovers01.ogg"),
    # Santa - Hit / Death
    AudioEntry("vox_santa_hit_1", "vox", "assets/audio/vox/vox_santa_hit_1.ogg", "Vox/Santa/Ouch01.ogg"),
    AudioEntry("vox_santa_hit_2", "vox", "assets/audio/vox/vox_santa_hit_2.ogg", "Vox/Santa/Ouch02.ogg"),
    AudioEntry("vox_santa_death_1", "vox", "assets/audio/vox/vox_santa_death_1.ogg", "Vox/Santa/Death01.ogg"),
    # JerryGore - Start
    AudioEntry("vox_jerry_start_1", "vox", "assets/audio/vox/vox_jerry_start_1.ogg", "Vox/JerryGore/StillKicking01.ogg"),
    AudioEntry("vox_jerry_start_2", "vox", "assets/audio/vox/vox_jerry_start_2.ogg", "Vox/JerryGore/JerryIsMyName03.ogg"),
    # JerryGore - Kill
    AudioEntry("vox_jerry_kill_1", "vox", "assets/audio/vox/vox_jerry_kill_1.ogg", "Vox/JerryGore/Hihihi01.ogg"),
    AudioEntry("vox_jerry_kill_2", "vox", "assets/audio/vox/vox_jerry_kill_2.ogg", "Vox/JerryGore/Goodies01.ogg"),
    AudioEntry("vox_jerry_kill_3", "vox", "assets/audio/vox/vox_jerry_kill_3.ogg", "Vox/JerryGore/NeedBiggerGuns01.ogg"),
    # JerryGore - Beast
    AudioEntry("vox_jerry_beast_1", "vox", "assets/audio/vox/vox_jerry_beast_1.ogg", "Vox/JerryGore/MightyBeast01.ogg"),
    AudioEntry("vox_jerry_beast_2", "vox", "assets/audio/vox/vox_jerry_beast_2.ogg", "Vox/JerryGore/HugeFurryBeastInMyRoom01.ogg"),
    # JerryGore - Boss
    AudioEntry("vox_jerry_boss_1", "vox", "assets/audio/vox/vox_jerry_boss_1.ogg", "Vox/JerryGore/ThatIsWhatJerryCallsMonster02.ogg"),
    AudioEntry("vox_jerry_boss_2", "vox", "assets/audio/vox/vox_jerry_boss_2.ogg", "Vox/JerryGore/ComingForYouHilda01.ogg"),
    # JerryGore - Hit / Death
    AudioEntry("vox_jerry_hit_1", "vox", "assets/audio/vox/vox_jerry_hit_1.ogg", "Vox/JerryGore/Gah01.ogg"),
    AudioEntry("vox_jerry_hit_2", "vox", "assets/audio/vox/vox_jerry_hit_2.ogg", "Vox/JerryGore/Ouch02.ogg"),
    AudioEntry("vox_jerry_death_1", "vox", "assets/audio/vox/vox_jerry_death_1.ogg", "Vox/JerryGore/Death03.ogg"),
    # EasterBunny (all 5)
    AudioEntry("vox_bunny_start_1", "vox", "assets/audio/vox/vox_bunny_start_1.ogg", "Vox/EasterBunny/Interested01.ogg"),
    AudioEntry("vox_bunny_kill_1", "vox", "assets/audio/vox/vox_bunny_kill_1.ogg", "Vox/EasterBunny/GoingMad01.ogg"),
    AudioEntry("vox_bunny_beast_1", "vox", "assets/audio/vox/vox_bunny_beast_1.ogg", "Vox/EasterBunny/Beast01.ogg"),
    AudioEntry("vox_bunny_boss_1", "vox", "assets/audio/vox/vox_bunny_boss_1.ogg", "Vox/EasterBunny/Worried01.ogg"),
    AudioEntry("vox_bunny_hit_1", "vox", "assets/audio/vox/vox_bunny_hit_1.ogg", "Vox/EasterBunny/Annoyed01.ogg"),
    # EnviroBear (all 3)
    AudioEntry("vox_bear_roar_1", "vox", "assets/audio/vox/vox_bear_roar_1.ogg", "Vox/EnviroBear/Roar01.ogg"),
    AudioEntry("vox_bear_roar_2", "vox", "assets/audio/vox/vox_bear_roar_2.ogg", "Vox/EnviroBear/Roar02.ogg"),
    AudioEntry("vox_bear_roar_3", "vox", "assets/audio/vox/vox_bear_roar_3.ogg", "Vox/EnviroBear/Roar03.ogg"),
)

SFX_ENTRIES: tuple[AudioEntry, ...] = (
    # Melee
    AudioEntry("sfx_axe_1", "sfx", "assets/audio/sfx/sfx_axe_1.ogg", "Sounds/MeleeWeapon_SFX/Axe_01.ogg"),
    AudioEntry("sfx_axe_2", "sfx", "assets/audio/sfx/sfx_axe_2.ogg", "Sounds/MeleeWeapon_SFX/Axe_02.ogg"),
    AudioEntry("sfx_hammer_1", "sfx", "assets/audio/sfx/sfx_hammer_1.ogg", "Sounds/MeleeWeapon_SFX/Hammer_01.ogg"),
    AudioEntry("sfx_hammer_2", "sfx", "assets/audio/sfx/sfx_hammer_2.ogg", "Sounds/MeleeWeapon_SFX/Hammer_02.ogg"),
    AudioEntry("sfx_sword_1", "sfx", "assets/audio/sfx/sfx_sword_1.ogg", "Sounds/MeleeWeapon_SFX/Sword_01.ogg"),
    AudioEntry("sfx_sword_2", "sfx", "assets/audio/sfx/sfx_sword_2.ogg", "Sounds/MeleeWeapon_SFX/Sword_02.ogg"),
    AudioEntry("sfx_chainsaw_splat", "sfx", "assets/audio/sfx/sfx_chainsaw_splat.ogg", "Sounds/MeleeWeapon_SFX/Chainsaw_Splat_01.ogg"),
    AudioEntry("sfx_melee_whoosh", "sfx", "assets/audio/sfx/sfx_melee_whoosh.ogg", "Sounds/MeleeWeapon_SFX/WeaponSwosh_01.ogg"),
    # Ranged / Special
    AudioEntry("sfx_sheep_launch_1", "sfx", "assets/audio/sfx/sfx_sheep_launch_1.ogg", "Sounds/RangedWeapon_SFX/Weapon_Sheep_Launch_01.ogg"),
    AudioEntry("sfx_sheep_launch_2", "sfx", "assets/audio/sfx/sfx_sheep_launch_2.ogg", "Sounds/RangedWeapon_SFX/Weapon_Sheep_Launch_02.ogg"),
    AudioEntry("sfx_sheep_explode_1", "sfx", "assets/audio/sfx/sfx_sheep_explode_1.ogg", "Sounds/RangedWeapon_SFX/Weapon_Sheep_Explode_01.ogg"),
    AudioEntry("sfx_super_shotgun", "sfx", "assets/audio/sfx/sfx_super_shotgun.ogg", "Sounds/RangedWeapon_SFX/Shotgun04.ogg"),
    AudioEntry("sfx_m60_shot", "sfx", "assets/audio/sfx/sfx_m60_shot.ogg", "Sounds/RangedWeapon_SFX/Weapon_M60_SingleShot_01.ogg"),
    AudioEntry("sfx_bomb_fuse", "sfx", "assets/audio/sfx/sfx_bomb_fuse.ogg", "Sounds/RangedWeapon_SFX/Weapon_Cossack_Bomb_Fuse_01.ogg"),
    # Pickups / Items
    AudioEntry("sfx_clover_pickup", "sfx", "assets/audio/sfx/sfx_clover_pickup.ogg", "Sounds/Pickup_SFX/HeroGetClover.ogg"),
    AudioEntry("sfx_item_pickup", "sfx", "assets/audio/sfx/sfx_item_pickup.ogg", "Sounds/Pickup_SFX/HeroGetItem.ogg"),
    AudioEntry("sfx_mega_loot", "sfx", "assets/audio/sfx/sfx_mega_loot.ogg", "Sounds/Pickup_SFX/MegaLoot.ogg"),
    AudioEntry("sfx_chest_open", "sfx", "assets/audio/sfx/sfx_chest_open.ogg", "Sounds/Pickup_SFX/OpenChest.ogg"),
    AudioEntry("sfx_level_up", "sfx", "assets/audio/sfx/sfx_level_up.ogg", "Sounds/Environment_SFX/LevelUp_01.ogg"),
    # Combat / Hero / Beast / Boss
    AudioEntry("sfx_hero_ability", "sfx", "assets/audio/sfx/sfx_hero_ability.ogg", "Sounds/Beast_SFX/FireBassPower.ogg"),
    AudioEntry("sfx_beast_roar", "sfx", "assets/audio/sfx/sfx_beast_roar.ogg", "Sounds/Beast_SFX/Beast_Burning_01.ogg"),
    AudioEntry("sfx_boss_fall", "sfx", "assets/audio/sfx/sfx_boss_fall.ogg", "Sounds/Boss_SFX/Boss_Fall_01.ogg"),
    AudioEntry("sfx_metusalem_voice", "sfx", "assets/audio/sfx/sfx_metusalem_voice.ogg", "Sounds/Boss_SFX/Metusalem_Voice_01.ogg"),
    AudioEntry("sfx_metusalem_death", "sfx", "assets/audio/sfx/sfx_metusalem_death.ogg", "Sounds/Boss_SFX/Metusalem_Death_01.ogg"),
    AudioEntry("sfx_grim_voice", "sfx", "assets/audio/sfx/sfx_grim_voice.ogg", "Sounds/Boss_SFX/GrimReaper_Voice_01.ogg"),
    AudioEntry("sfx_penguin_chirp", "sfx", "assets/audio/sfx/sfx_penguin_chirp.ogg", "Sounds/PlayerCharacter_SFX/Penguin_01.ogg"),
    AudioEntry("sfx_menu_unlock", "sfx", "assets/audio/sfx/sfx_menu_unlock.ogg", "Sounds/Menu_SFX/Menu_Unlock_01.ogg"),
    AudioEntry("sfx_menu_deny", "sfx", "assets/audio/sfx/sfx_menu_deny.ogg", "Sounds/Menu_SFX/Shop_Deny.ogg"),
    AudioEntry("sfx_challenge_complete", "sfx", "assets/audio/sfx/sfx_challenge_complete.ogg", "Sounds/Menu_SFX/Menu_Challenge_Complete.ogg"),
    AudioEntry("sfx_thunder", "sfx", "assets/audio/sfx/sfx_thunder.ogg", "Sounds/Environment_SFX/Thunder_01.ogg"),
)

ALL_ENTRIES: tuple[AudioEntry, ...] = MUSIC_ENTRIES + VOX_ENTRIES + SFX_ENTRIES


def main() -> int:
    if not SRC_ASSETS.exists():
        print(f"ERROR: vendor assets missing at {SRC_ASSETS}", file=sys.stderr)
        return 1

    seen_ids: set[str] = set()
    seen_paths: set[str] = set()
    for entry in ALL_ENTRIES:
        if entry.id in seen_ids:
            print(f"ERROR: duplicate id {entry.id}", file=sys.stderr)
            return 1
        if entry.dst_rel in seen_paths:
            print(f"ERROR: duplicate destination path {entry.dst_rel}", file=sys.stderr)
            return 1
        seen_ids.add(entry.id)
        seen_paths.add(entry.dst_rel)

        src_path = SRC_ASSETS / entry.src_rel
        if not src_path.is_file() or src_path.stat().st_size == 0:
            print(f"ERROR: missing or empty source file {src_path}", file=sys.stderr)
            return 1

    manifest_items: list[dict[str, str]] = []
    total_bytes = 0
    counts: dict[str, int] = {"music": 0, "vox": 0, "sfx": 0}

    for entry in ALL_ENTRIES:
        src_path = SRC_ASSETS / entry.src_rel
        dst_path = PROJECT_ROOT / entry.dst_rel
        dst_path.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src_path, dst_path)

        size = dst_path.stat().st_size
        if size == 0:
            print(f"ERROR: copied file is empty: {dst_path}", file=sys.stderr)
            return 1

        total_bytes += size
        counts[entry.kind] += 1
        manifest_items.append(
            {
                "id": entry.id,
                "path": entry.dst_rel,
                "kind": entry.kind,
            }
        )

    MANIFEST_PATH.parent.mkdir(parents=True, exist_ok=True)
    MANIFEST_PATH.write_text(json.dumps(manifest_items, indent=2) + "\n", encoding="utf-8")

    total_mb = total_bytes / (1024 * 1024)
    print(
        f"SYNC_V15_AUDIO_COMPLETE: {len(manifest_items)} tracks "
        f"(music={counts['music']}, vox={counts['vox']}, sfx={counts['sfx']}), "
        f"total_size={total_bytes} bytes ({total_mb:.2f} MB)"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
