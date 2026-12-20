# Project Rules — MINIGORE2-REMASTERED

## Automated GitHub Release Workflow (Mandatory on Every Update)

Whenever this project receives an update (new feature, asset refresh, UI change, co-op improvement, or bugfix), ALWAYS follow this exact pipeline before finishing:

1. **Sequential Version Naming**:
   - Follow `MINIGORE2-REMASTERED V1.0`, `MINIGORE2-REMASTERED V1.1`, `MINIGORE2-REMASTERED V1.2`, ...
   - Corresponding annotated git tags: `v1.0`, `v1.1`, `v1.2`, ...
   - Check existing tags (`git tag -l --sort=-v:refname`) to pick the next sequential `V<X.Y>` number.
2. **Build, Test & Deploy**:
   - Run unit/integration tests (`cargo test --release -p game -- --test-threads=1`) and `cargo build --release`.
   - Copy `target\x86_64-pc-windows-gnu\release\minigore2_remastered.exe` into `builds\win64\minigore2_remastered.exe` and verify `.\minigore2_remastered.exe --validate-assets`.
3. **Visual Proof Screenshots**:
   - Capture live Vulkan screenshots for every visual or gameplay change (`--smoke-test-frames 16 --screen ... --screenshot documentation\...`) and inspect them before publishing.
4. **Update Release Notes & Commit**:
   - Update `README.md` / `documentation/PROGRESS.md` if user-facing features or metrics changed.
   - **PERMANENT `README.md` HERO ANIMATION RULE**: Keep `<img src="documentation/hero_banner.webp" alt="Minigore 2: Zombies Remastered" width="100%">` (inside `<p align="center">...</p>` with its `<!-- PERMANENT HERO BANNER ANIMATION -->` comment) permanently in place at the top of `README.md` across ALL future commits and releases. Use animated `.webp` (not `.gif`) so GitHub does not attach `data-animated-image=""` play/pause overlay controls. Never replace or remove `documentation/hero_banner.webp` from the top hero slot.
   - Author `documentation/release_notes_v<X.Y>.md` describing every change clearly in Markdown and embedding the verified screenshots via `https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v<X.Y>/documentation/<file>.png`.
   - Commit and push `main` (`git push origin main`).
5. **Publish GitHub Release**:
   - Run:
     ```powershell
     python tools/publish_release.py --version <X.Y> --notes-file documentation/release_notes_v<X.Y>.md
     ```
   - This creates & pushes tag `v<X.Y>`, publishes GitHub Release `MINIGORE2-REMASTERED V<X.Y>` with text + screenshots, and uploads `MINIGORE2-REMASTERED-v<X.Y>-win64.zip` (never including `minigore2_save.json`, logs, or secrets).

## Mandatory 10-Language Localization & Optimization Policy (Always-On)

Every UI, menu, HUD, hero, weapon, passive, evolution, biome, challenge, story, or cutscene text addition or change MUST be localized and layout-optimized across **all 10 supported languages**:

`Chinese (zh)`, `Spanish (es)`, `English (en)`, `Hindi (hi)`, `Portuguese (pt)`, `Arabic (ar)`, `German (de)`, `Italian (it)`, `Russian (ru)`, `Turkish (tr)`

1. **Always route user-facing strings through `crate::i18n`**:
   - Use `tr("...")`, `tr_fmt("...", &[...])`, `tr_wrap("...", max_chars)`, `tr_fmt_wrap("...", &[...], max_chars)`, `tr_raw("...")`, `tr_upper("...")`, `tr_raw_upper("...")`, or `tr_mark!("...")` (for `const`/`static` tables).
   - Never hardcode raw English strings directly in UI widgets (`ui.label("...")`, `arcade_button(ui, "...", ...)`, etc.).
   - Keep Arabic entries in `lang_ar.rs` in **logical** Unicode order (runtime `script::arabic_visual` / `arabic_visual_wrapped` handles shaping & BiDi); when passing translated text into `tr_fmt`, pass `tr_raw` / `tr_raw_upper` so shaping runs once on the combined string.
   - Keep Hindi entries in `lang_hi.rs` in **logical** Devanagari Unicode order (runtime reorders short-i matra `ि`).
2. **Update all 9 non-English tables on every change**:
   - Update `crates/game/src/i18n/lang_{zh,es,hi,pt,ar,de,it,ru,tr}.rs` whenever adding, renaming, or removing any translatable string, biome, graphics preset, hero, weapon, passive, challenge, or story line.
   - Preserve exact `{}` / `{N}` placeholders and keycap tokens (`[E]`, `[F]`, `[Q]`, `[R]`, `[SPACE]`, `[ESC]`, `[1] [2] [3]`).
3. **Layout optimization for all scripts**:
   - Use `fit_font_id` (already built into `arcade_button`, `survival_menu_button`, `survival_compact_tile`, `language_tile`, `draw_hud_bar`) and `tr_wrap` / `shape_wrapped_for_display` for multi-line paragraphs so long translations (German, Russian, Turkish, Portuguese, Hindi) never clip or overflow and Arabic never wraps backwards.
4. **Mandatory verification gates**:
   - Run `cargo test -p game i18n -- --test-threads=1` — enforces:
     - `every_language_is_complete` (zero missing keys, zero stale keys, exact placeholder parity across all 10 languages)
     - `tables_have_no_duplicates_or_empty_values`
     - `all_translations_have_font_glyphs` (zero tofu `□` boxes across all 6 embedded fonts)
     - `biome_display_keys_match_engine_scene` & `graphics_preset_keys_match_engine_core`
   - If any new Chinese character is added to `lang_zh.rs`, re-run `python tools/build_cjk_font.py` and mirror `assets/fonts/NotoSansSC-Bold.ttf` into `builds/win64/assets/fonts/`.
   - Capture live Vulkan screenshots for visually affected screens across representative scripts (e.g. `--lang tr --lang zh --lang ar --lang hi --lang ru --lang de`).
