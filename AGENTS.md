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
