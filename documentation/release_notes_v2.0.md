# MINIGORE 2: ZOMBIES REMASTERED — V2.0 (Neural Story Mode Voice Acting & 7 Horror Boss Voices)

Full neural voice acting across all **25 Story Mode dialogue lines** (`7 Chapters × Intro / Boss Encounter / Victory`), featuring **12 unique character voices** (5 heroes/allies + **7 completely distinct, scary horror boss voices**) and a dedicated non-overlapping dialogue channel with automatic BGM ducking.

## What's New in V2.0

- **25 Fully Voiced Story Mode Dialogue Lines (`assets/audio/dialogue/dlg_ch01_intro_01.ogg`..`dlg_ch07_victory_02.ogg`)**:
  - Generated via neural speech (`gemini-2.5-flash-preview-tts` + Microsoft Neural `edge-tts` via `tools/generate_story_voices.py`) and mastered through bespoke per-character FFmpeg horror/cinema filter chains (`44.1 kHz` OGG Vorbis, `-14 LUFS`, `-1.0 dBTP`).
  - **5 Distinct Hero & Ally Voices**:
    - **John Gore** (`Fenrir` / `ChristopherNeural`): Gritty 80s action-hero punch & chest resonance.
    - **Merchant** (`Puck` / `RyanNeural`): Eccentric, raspy theatrical arms peddler.
    - **Battle Santa** (`Umbriel` / `BrianMultilingualNeural`): Booming, jovial-yet-fierce baritone.
    - **Uncle Jerry** (`Gacrux` / `RogerNeural`): Gruff desert gunslinger drawl.
    - **Jenny Hunter** (`Kore` / `AvaMultilingualNeural`): Expressive, urgent young heroine.
  - **7 Completely Distinct Scary Boss Voices**:
    - **Metusalem** (`Charon` / `AndrewMultilingualNeural`): Dual-layer abyssal demon (`-3.5` semitone sub-harmonic + cathedral cavern reverb).
    - **Lumberjack Titan** (`Algenib` / `GuyNeural`): Berserk giant roar (`-2.5` semitone pitch drop + `tanh` saturation + canyon slapback).
    - **Wormwolf** (`Rasalgethi` / `WilliamMultilingualNeural`): Feral werewolf snarl (`-5.0` semitone trembling sub-growl + crypt echo).
    - **Winter General** (`Orus` / `TonyNeural`): Razor-cold arctic tyrant (`-1.5` semitone chill + glacial metallic flanger + frozen hall echo).
    - **Cossack General** (`Schedar` / `SteffanNeural`): Thundering desert warlord (`-1.0` semitone heavy chest + war-horn grit + desert echo).
    - **Frankenstein** (`Enceladus` / `EricNeural`): Stitched electric monstrosity (`-4.5` semitone colossal roar + `55 Hz` electric hum layer + thunder chamber reverb).
    - **Necromancer Lord** (`Sadachbia` / `ThomasNeural`): Sinister eldritch sorcerer (tri-voice `+2.0`/`-4.0` semitone whisper chorus + storm reverb).
- **Non-Overlapping Cutscene Voice Channel & Automatic BGM Ducking (`crates/engine_audio` + `crates/game`)**:
  - Added `AudioManager::play_voice()`, `stop_voice()`, and `set_music_duck()` (`crates/engine_audio/src/audio_manager.rs`) so advancing `[Space]` or skipping `[Esc]` cleanly fades out the previous speaker (`40–60ms`) and ducks background biome music to `0.28×` while cutscenes play.
  - Wired all 25 `dlg_*` IDs into `crates/game/src/story/mod.rs`, `simulation.rs`, `app.rs`, and `crates/game/src/main.rs` (`--validate-assets` now enforces `25/25` loaded dialogue voices).

## Screenshots (Live AMD Radeon RX 5700 · Vulkan)

| Ch.1 Intro — Voiced Metusalem Rift Abduction (`68 FPS` HUD) | Ch.5 Boss — Terrifying Electric Frankenstein Encounter (`70 FPS` HUD) |
|---|---|
| ![Ch.1 Intro Voiced V2.0](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.0/documentation/v20_voiced_ch1_intro.png) | ![Ch.5 Boss Frankenstein V2.0](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.0/documentation/v20_voiced_ch5_boss.png) |

## Verified Checks (2026-12-17)
- `cargo test --release --workspace -- --test-threads=1`: **10 workspace crates (`46` game unit + `2` integration + `44` motor/engine tests = `92` total) passed** (`0` failures)
- `minigore2_remastered.exe --validate-assets` (root & `builds/win64/`): **155/155** LOD0, **93/93** LOD1, **837** animation clips, **94/94** PNGs, **19/19** WAVs, **120/120** OGGs, **25/25** dialogue voices, and **21/21** `.mgcv` cinematics passed
- Live **AMD Radeon RX 5700 (Vulkan)** GPU screenshots verified (`v20_voiced_ch1_intro.png`, `v20_voiced_ch5_boss.png`)
