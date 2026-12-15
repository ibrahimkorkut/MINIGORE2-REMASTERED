# Minigore 2: Zombies Remastered — V1.4 (10 Playable Heroes & Signature `[F]` Skills)

Release **V1.4** expands the hero roster from 3 to **10 distinct playable characters**, each built from authentic rigged Minigore 2 models (`14` bones, `9` NLA clips, LOD0/LOD1 GLBs + `192×192` EEVEE 3D studio portraits), paired with **unique base stats**, a **character-defining Passive Trait**, and a **cooldown-based `[F]` Signature Active Skill** with custom colored burst VFX and HUD bar.

---

## The 10 Playable Heroes

| Hero | Unlock | HP | Speed | Dmg | Crit | Armor | Passive Trait | `[F]` Signature Skill (CD) |
|---|---|---|---|---|---|---|---|---|
| **John Gore** | Starter (Free) | 120 | 7.2 | 100% | +8% | 0 | **Veteran Grit**: +15% faster reload speed | **Adrenaline Rush (11s)**: 4.5s +45% fire rate, +25% damage & instant mag refill |
| **Shadow Ninja** | Starter (Free) | 105 | 8.8 | 106% | +22% | 0 | **Shadow Step**: -35% Dash cooldown & +22% crit | **Shadow Slash (8s)**: 0.75s i-frames + guaranteed-crit slash wave in 5.5m |
| **Battle Santa** | Starter (Free) | 130 | 7.0 | 104% | +10% | 0 | **Jolly Arsenal**: +35% magnet range & +20% blast radius | **Present Barrage (11s)**: Tosses 5 explosive gift grenades around the arena |
| **Jenny Hunter** | 350 Gold | 100 | 8.4 | 108% | +18% | 0 | **High Velocity**: +15% projectile speed & +18% crit | **Fan Barrage (9s)**: Fires 9 piercing high-crit shots in a wide forward fan |
| **Ranger Warden** | 550 Gold | 140 | 6.8 | 112% | +12% | +35 | **Self-Repair Armor**: Starts +35 Armor, regens 2.5/s | **Iron Bastion (12s)**: Restores +45 Armor & knocks enemies back in 6.5m |
| **Gangster Gore** | 600 Gold | 115 | 7.5 | 108% | +14% | 0 | **Mobster Hustle**: +35% Gold earned & +25% reload | **Bullet Storm (12s)**: 4.0s infinite magazine ammo + +85% fire rate |
| **Sir Paladin** | 750 Gold | 165 | 6.5 | 110% | +10% | +30 | **Iron Bulwark**: +30 Armor & -20% incoming damage | **Holy Shockwave (13s)**: Heals +20 HP & slams/slows foes within 7.5m |
| **Zombie Gore** | 850 Gold | 135 | 7.1 | 114% | +10% | 0 | **Undead Feast**: Restores +4 HP on every zombie kill | **Blood Nova (10s)**: Blood burst in 6.5m healing 30% of damage dealt |
| **Hex Scarecrow** | 950 Gold | 115 | 7.6 | 106% | +15% | 0 | **Dread Aura**: Chills foes within 5m (-25% speed) | **Crow Storm (11s)**: Hex burst in 8.0m slowing all enemies by 50% for 4s |
| **Emperor Penguin** | 1150 Gold | 125 | 7.3 | 105% | +14% | 0 | **Frostbite Rounds**: Hits chill foes (-30% speed, 2s) | **Glacial Burst (12s)**: Cryo blast in 8.5m deep-freezing foes (-70% speed, 3.5s) |

---

## Highlights & UI Improvements
- **`5×2` Tactile Hero Select Screen**: Displays all 10 3D hero portraits cleanly at `1280×720` with gold unlock badges and a live bottom detail panel inspecting full stats, Passive Trait, and colored `[F]` Active Skill.
- **Combat HUD `[F]` Cooldown Bar**: Dedicated hero-colored ability bar beneath Clovers showing `READY`, active buff countdown, or recharge progress.
- **Enemy Slow/Freeze Debuff & VFX**: Added `slow_timer`/`slow_mult` on both zombies and bosses with icy blue chill tinting + radial 28-cube `HeroAbility` VFX bursts and dynamic point lights.
- **Verification**:
  - `python tools/mesh_validator.py`: **`88/88`** GLBs passed (`0` errors).
  - `cargo test --release -- --test-threads=1`: **100%** passed across all 10 crates (`37` game unit tests incl. `all_ten_heroes_instantiate_roundtrip_idx_and_activate_abilities` + `2` integration tests).
  - `builds/win64/minigore2_remastered.exe --validate-assets`: **`58/58` LOD0**, **`30/30` LOD1**, **`270` animation clips**, **`94/94` PNGs**, **`19/19` WAVs** passed.
  - Live **AMD Radeon RX 5700 (Vulkan)** screenshots verified: `v14_hero_select.png`, `v14_ninja_ability.png`, `v14_penguin_ability.png`.
