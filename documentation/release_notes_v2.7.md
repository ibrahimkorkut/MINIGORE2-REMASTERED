# MINIGORE 2: ZOMBIES REMASTERED — V2.7

## What's New

### 1. Full 10-Language Localization & Settings Language Switcher
- Added a dedicated **`LANGUAGE`** tab inside **Settings** (plus a quick-jump button inside **`AUDIO & GAME`**) with a clean `2×5` chamfered tile grid showing native names and ISO codes for all **10 supported languages**:
  - **中文** (`ZH` — Simplified Chinese)
  - **Español** (`ES` — Spanish)
  - **English** (`EN` — English)
  - **हिन्दी** (`HI` — Hindi)
  - **Português** (`PT` — Portuguese)
  - **العربية** (`AR` — Arabic)
  - **Deutsch** (`DE` — German)
  - **Italiano** (`IT` — Italian)
  - **Русский** (`RU` — Russian)
  - **Türkçe** (`TR` — Turkish)
- Switching languages applies immediately across the entire game and persists in `minigore2_config.toml` (`language`).
- Added `--lang <code|name>` and `--settings-tab graphics|audio|language` CLI options for automated smoke verification.

### 2. Complete Translation Catalog (`631` Keys × `9` Tables = `5,679` Entries)
- Routed all user-facing strings across `ui`, `missions`, `challenges`, `progression`, `types`, `roguelike`, `story`, 20 biomes, and 5 graphics presets through `crates/game/src/i18n/`.
- Authored natural, idiomatic translations for all 9 non-English languages (`crates/game/src/i18n/lang_{zh,es,hi,pt,ar,de,it,ru,tr}.rs`) with 100% `{}` / `{N}` placeholder parity and preserved keycap tags (`[E]`, `[F]`, `[Q]`, `[R]`, `[SPACE]`, `[ESC]`, `[1] [2] [3]`).
- Fixed the pre-existing double `"CHALLENGE COMPLETE:"` toast prefix.
- Cutscene typewriter now translates before slicing on Unicode character boundaries and shapes/wraps RTL subtitles cleanly.

### 3. Multi-Script SIL OFL Fonts & Script Shaping
- Embedded 4 static Bold Noto fallback fonts alongside `LilitaOne-Regular.ttf` and `BarlowCondensed-Bold.ttf` (mirrored into `builds/win64/assets/fonts/`):
  - `NotoSans-Bold.ttf` (631 KB — Latin Extended, Turkish `ŞşĞğİı`, Cyrillic/Russian)
  - `NotoSansDevanagari-Bold.ttf` (250 KB — Hindi Devanagari)
  - `NotoSansArabic-Bold.ttf` (261 KB — Arabic + Presentation Forms)
  - `NotoSansSC-Bold.ttf` (1.11 MB — Simplified Chinese GB2312 Level-1 + 100% game glossary, built by `tools/build_cjk_font.py`)
- Pure-Rust script engine (`crates/game/src/i18n/script.rs`):
  - **Arabic**: contextual letter joining, `لا` lam-alef ligatures, BiDi ordering that keeps `+45 HP`, `80%`, `RTX SSR`, and `[E]` intact, plus logical line-wrapping before visual reordering.
  - **Hindi**: Devanagari pre-base short-i matra (`ि`) reordering before consonant clusters.
  - **Turkish**: locale-aware uppercasing (`i → İ`, `ı → I`).

### 4. Auto-Fit Layout Optimization & Permanent Maintenance Gates
- Added `fit_font_id` auto-scaling inside buttons, menu tiles, compact armory tiles, language tiles, and HUD bars so longer translations (German, Russian, Turkish, Portuguese, Hindi) never clip or overflow.
- Aligned all 10 `gfx_rtx_grid` rows in Settings to uniform `326×30` cells with uniform `126×30` buttons.
- Added permanent `AGENTS.md` policy and test gates (`every_language_is_complete` with multi-line `tr_*` scanning, `tables_have_no_duplicates_or_empty_values`, `all_translations_have_font_glyphs` TrueType `cmap` format 4/12 check, `biome_display_keys_match_engine_scene`, `graphics_preset_keys_match_engine_core`) so every future update stays localized and optimized across all 10 languages.

### 5. Short 5-Character P2P Co-op Room Codes
- Streamlined online co-op room codes and lobby input to concise 5-character codes (e.g. `K7M9P`).

---

## Screenshots

| Settings — Language Switcher (10 Languages) | Settings — German Graphics Alignment |
|---|---|
| ![Language Settings](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.7/documentation/i18n_settings_language.png) | ![German Settings](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.7/documentation/i18n_settings_de.png) |

| Turkish (`Türkçe`) | Simplified Chinese (`中文`) |
|---|---|
| ![Turkish Menu](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.7/documentation/i18n_menu_tr.png) | ![Chinese Menu](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.7/documentation/i18n_menu_zh.png) |

| Arabic (`العربية` — Connected RTL) | Hindi (`हिन्दी` — Devanagari) |
|---|---|
| ![Arabic Menu](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.7/documentation/i18n_menu_ar.png) | ![Hindi Menu](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.7/documentation/i18n_menu_hi.png) |

| Russian (`Русский` — Cyrillic) |
|---|
| ![Russian Menu](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.7/documentation/i18n_menu_ru.png) |

---

## Verification
- `cargo test --release -p engine_core` — **12/12 passed**.
- `cargo test --release -p game -- --test-threads=1` — **71/71 unit + 2/2 integration tests passed** (13 i18n/script/glyph/parity tests included).
- `cargo build --release` & `.\builds\win64\minigore2_remastered.exe --validate-assets` — **`VALIDATION_PASSED`** (`155/155` LOD0, `93/93` LOD1, `837` clips, `94/94` PNG, `19/19` WAV, `120/120` OGG, `25/25` dialogue voices, `21/21` `.mgcv`).
- All 7 live Vulkan screenshots inspected visually: zero missing glyphs, connected Arabic RTL with intact numbers, crisp Devanagari/Turkish/Russian/CJK, aligned Settings columns.
