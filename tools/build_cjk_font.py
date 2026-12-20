"""Builds a compact static Bold Simplified Chinese subset font for egui/ab_glyph.

Downloads the SIL OFL variable font `NotoSansSC[wght].ttf` into a temporary cache,
instantiates static weight `wght=700`, subsets it to:
  - GB2312 Level-1 common Simplified Chinese characters (~3,755 chars)
  - Basic ASCII, CJK Symbols & Punctuation (U+3000..U+303F), Halfwidth/Fullwidth (U+FF00..U+FFEF)
  - Every unique non-ASCII character appearing in `crates/game/src/i18n/lang_zh.rs`
and writes `assets/fonts/NotoSansSC-Bold.ttf` (also mirrored to `builds/win64/assets/fonts/`).
"""

from __future__ import annotations

import pathlib
import shutil
import tempfile
import urllib.request

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont


ROOT = pathlib.Path(__file__).resolve().parent.parent
FONT_URL = "https://raw.githubusercontent.com/google/fonts/main/ofl/notosanssc/NotoSansSC%5Bwght%5D.ttf"
CACHE_DIR = pathlib.Path(tempfile.gettempdir()) / "minigore2_font_cache"
CACHE_VAR_FONT = CACHE_DIR / "NotoSansSC-VF.ttf"
LANG_ZH_PATH = ROOT / "crates" / "game" / "src" / "i18n" / "lang_zh.rs"
OUT_FONT = ROOT / "assets" / "fonts" / "NotoSansSC-Bold.ttf"
WIN64_FONT = ROOT / "builds" / "win64" / "assets" / "fonts" / "NotoSansSC-Bold.ttf"


def download_variable_font() -> pathlib.Path:
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    if CACHE_VAR_FONT.exists() and CACHE_VAR_FONT.stat().st_size > 10_000_000:
        print(f"Using cached {CACHE_VAR_FONT} ({CACHE_VAR_FONT.stat().st_size / 1e6:.2f} MB)")
        return CACHE_VAR_FONT
    print(f"Downloading {FONT_URL} ...")
    req = urllib.request.Request(FONT_URL, headers={"User-Agent": "MINIGORE2-FontBuilder/1.0"})
    with urllib.request.urlopen(req, timeout=180) as resp, open(CACHE_VAR_FONT, "wb") as f:
        shutil.copyfileobj(resp, f)
    print(f"Downloaded {CACHE_VAR_FONT.stat().st_size / 1e6:.2f} MB")
    return CACHE_VAR_FONT


def collect_target_codepoints() -> set[int]:
    cps: set[int] = set()

    # Printable ASCII + common symbols
    cps.update(range(0x20, 0x7F))
    cps.update([0x00B7, 0x2014, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2026, 0x2190, 0x2192, 0x2605])

    # CJK Symbols & Punctuation + Halfwidth/Fullwidth Forms
    cps.update(range(0x3000, 0x3040))
    cps.update(range(0xFF00, 0xFFF0))

    # GB2312 Level-1 common Simplified Chinese characters (rows 0xB0-0xD7, cols 0xA1-0xFE)
    for b1 in range(0xB0, 0xD8):
        for b2 in range(0xA1, 0xFF):
            try:
                ch = bytes([b1, b2]).decode("gb2312")
                cps.add(ord(ch))
            except UnicodeDecodeError:
                pass

    # Every character used in lang_zh.rs
    if LANG_ZH_PATH.exists():
        text = LANG_ZH_PATH.read_text(encoding="utf-8")
        for ch in text:
            if not ch.isspace() and not (ord(ch) < 0x20):
                cps.add(ord(ch))

    # Native name "中文"
    for ch in "中文":
        cps.add(ord(ch))

    return cps


def build() -> None:
    vf_path = download_variable_font()
    print("Instantiating static wght=700 ...")
    font = TTFont(str(vf_path))
    static_font = instantiateVariableFont(font, {"wght": 700}, inplace=False)

    cps = collect_target_codepoints()
    print(f"Subsetting to {len(cps)} target codepoints ...")

    options = subset.Options()
    options.flavor = None
    options.desubroutinize = True
    options.layout_features = ["kern", "liga", "ccmp"]
    options.name_IDs = ["*"]
    options.name_legacy = True
    options.notdef_outline = True
    options.hinting = False  # keeps subset compact and crisp in ab_glyph

    subsetter = subset.Subsetter(options=options)
    subsetter.populate(unicodes=sorted(cps))
    subsetter.subset(static_font)

    OUT_FONT.parent.mkdir(parents=True, exist_ok=True)
    static_font.save(str(OUT_FONT))
    size_mb = OUT_FONT.stat().st_size / (1024 * 1024)
    print(f"Saved {OUT_FONT} ({size_mb:.2f} MB)")

    if WIN64_FONT.parent.is_dir():
        shutil.copy2(OUT_FONT, WIN64_FONT)
        print(f"Mirrored to {WIN64_FONT}")

    # Verify lang_zh.rs coverage
    if LANG_ZH_PATH.exists():
        cmap = TTFont(str(OUT_FONT)).getBestCmap()
        text = LANG_ZH_PATH.read_text(encoding="utf-8")
        missing = sorted({c for c in text if not c.isspace() and ord(c) >= 0x20 and ord(c) not in cmap})
        if missing:
            print(f"WARNING: {len(missing)} missing codepoints: " + " ".join(f"U+{ord(c):04X}({c})" for c in missing[:25]))
        else:
            print("OK: 100% of lang_zh.rs characters covered!")


if __name__ == "__main__":
    build()
