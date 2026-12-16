"""Pack sequential JPEG/PNG frames into MGCV0001 binary stream for pure-Rust playback.

Format (all integers little-endian):
  - Header (28 bytes):
      magic: b"MGCV0001" (8B)
      width: u32
      height: u32
      fps: f32
      frame_count: u32
      loop_start: u32
  - Index table (frame_count * 12 bytes):
      offset: u64 (from start of file)
      length: u32
  - Payload: concatenated JPEG blobs
"""

import argparse
import os
import struct
from pathlib import Path
from PIL import Image


MAGIC = b"MGCV0001"
HEADER_STRUCT = struct.Struct("<8sIIfII")
INDEX_STRUCT = struct.Struct("<QI")


def bake_seamless_loop(images: list[Image.Image], fade_frames: int = 6) -> list[Image.Image]:
    """Crossfade the tail frames toward frame 0 so infinite looping has no visual pop."""
    n = len(images)
    if n <= fade_frames * 2:
        return images
    first = images[0]
    out = list(images)
    for i in range(fade_frames):
        idx = n - fade_frames + i
        alpha = (i + 1) / (fade_frames + 1)
        out[idx] = Image.blend(images[idx], first, alpha)
    return out


def pack_frames_to_mgcv(
    frames_dir: Path,
    out_path: Path,
    fps: float = 24.0,
    quality: int = 84,
    loop_start: int = 0,
    fade_frames: int = 6,
) -> tuple[int, int, int, int]:
    files = sorted(
        p for p in frames_dir.iterdir()
        if p.is_file() and p.suffix.lower() in (".jpg", ".jpeg", ".png")
    )
    if not files:
        raise FileNotFoundError(f"No frame images found in {frames_dir}")

    import io

    imgs = [Image.open(f).convert("RGB") for f in files]
    w, h = imgs[0].size
    imgs = bake_seamless_loop(imgs, fade_frames=fade_frames)

    blobs: list[bytes] = []
    for im in imgs:
        if im.size != (w, h):
            im = im.resize((w, h), Image.Resampling.LANCZOS)
        buf = io.BytesIO()
        im.save(buf, format="JPEG", quality=quality, optimize=True)
        blobs.append(buf.getvalue())

    frame_count = len(blobs)
    header_size = HEADER_STRUCT.size
    index_size = INDEX_STRUCT.size * frame_count
    cursor = header_size + index_size

    out_path.parent.mkdir(parents=True, exist_ok=True)
    with open(out_path, "wb") as fp:
        fp.write(HEADER_STRUCT.pack(MAGIC, w, h, float(fps), frame_count, loop_start))
        for blob in blobs:
            fp.write(INDEX_STRUCT.pack(cursor, len(blob)))
            cursor += len(blob)
        for blob in blobs:
            fp.write(blob)

    return w, h, frame_count, out_path.stat().st_size


def main():
    parser = argparse.ArgumentParser(description="Pack sequential frames into MGCV0001")
    parser.add_argument("--frames-dir", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--fps", type=float, default=24.0)
    parser.add_argument("--quality", type=int, default=84)
    parser.add_argument("--loop-start", type=int, default=0)
    parser.add_argument("--fade-frames", type=int, default=6)
    args = parser.parse_args()

    w, h, n, sz = pack_frames_to_mgcv(
        Path(args.frames_dir),
        Path(args.out),
        fps=args.fps,
        quality=args.quality,
        loop_start=args.loop_start,
        fade_frames=args.fade_frames,
    )
    print(f"PACKED {args.out}: {w}x{h} {n} frames, {sz / (1024 * 1024):.2f} MB")


if __name__ == "__main__":
    main()
