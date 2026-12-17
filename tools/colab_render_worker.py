"""Google Colab Cycles GPU batch renderer for MINIGORE2-REMASTERED V1.8 cinematics.

Renders all 3 scenes (intro, boss, victory) inside each uploaded ch0X_*.blend file
using Cycles GPU (OPTIX -> CUDA fallback) + OpenImageDenoise + AgX + Fog Glow,
then packs .mgcv streams and encodes H.264 .mp4 clips.
"""

import argparse
import os
import subprocess
import sys
from pathlib import Path


BLENDER_SCRIPT = r"""
import os
import sys
import bpy

blend_path = sys.argv[sys.argv.index("--") + 1]
frames_root = sys.argv[sys.argv.index("--") + 2]

bpy.ops.wm.open_mainfile(filepath=blend_path)

# Configure Cycles GPU (OPTIX -> CUDA -> CPU fallback)
prefs = bpy.context.preferences.addons["cycles"].preferences
device_used = "CPU"
for api in ("OPTIX", "CUDA"):
    try:
        prefs.compute_device_type = api
        prefs.get_devices()
        gpus = [d for d in prefs.devices if d.type != "CPU"]
        if gpus:
            for d in prefs.devices:
                d.use = (d.type != "CPU")
            device_used = f"GPU:{api}({gpus[0].name})"
            break
    except Exception:
        continue

print(f"CYCLES_DEVICE={device_used} BLEND={os.path.basename(blend_path)}", flush=True)

for sc in bpy.data.scenes:
    bpy.context.window.scene = sc
    sc.render.engine = "CYCLES"
    sc.cycles.device = "GPU" if device_used.startswith("GPU") else "CPU"
    sc.cycles.samples = 32
    sc.cycles.use_adaptive_sampling = True
    sc.cycles.adaptive_threshold = 0.04
    sc.cycles.volume_bounces = 0
    sc.cycles.use_denoising = True
    try:
        sc.cycles.denoiser = "OPENIMAGEDENOISE"
        sc.cycles.denoising_use_gpu = True
        sc.cycles.denoising_prefilter = "FAST"
    except Exception:
        pass
    sc.render.image_settings.file_format = "JPEG"
    sc.render.image_settings.quality = 92
    out_dir = os.path.join(frames_root, sc.name)
    os.makedirs(out_dir, exist_ok=True)
    sc.render.filepath = os.path.join(out_dir, "frame_")
    print(f"RENDER_START scene={sc.name} frames={sc.frame_start}..{sc.frame_end} samples={sc.cycles.samples}", flush=True)
    bpy.ops.render.render(animation=True)
    print(f"RENDER_DONE scene={sc.name}", flush=True)
"""


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--blender", required=True)
    parser.add_argument("--blends-dir", required=True)
    parser.add_argument("--frames-dir", required=True)
    parser.add_argument("--mgcv-dir", required=True)
    parser.add_argument("--mp4-dir", required=True)
    parser.add_argument("--pack-script", required=True)
    parser.add_argument("--chapters", nargs="*", type=int, default=[1, 2, 3, 4, 5, 6, 7])
    args = parser.parse_args()

    worker_py = Path("/tmp/blender_cycles_render.py")
    worker_py.write_text(BLENDER_SCRIPT, encoding="utf-8")

    blends_dir = Path(args.blends_dir)
    frames_dir = Path(args.frames_dir)
    mgcv_dir = Path(args.mgcv_dir)
    mp4_dir = Path(args.mp4_dir)
    mgcv_dir.mkdir(parents=True, exist_ok=True)
    mp4_dir.mkdir(parents=True, exist_ok=True)

    for ch in args.chapters:
        matches = sorted(blends_dir.glob(f"ch{ch:02d}_*.blend"))
        if not matches:
            print(f"[SKIP] No blend for chapter {ch}", flush=True)
            continue
        blend = matches[0]
        subprocess.run(
            [args.blender, "--background", "--python", str(worker_py), "--", str(blend), str(frames_dir)],
            check=True,
        )

        for beat in ("intro", "boss", "victory"):
            sc_name = f"ch{ch:02d}_{beat}"
            sc_frames = frames_dir / sc_name
            if not sc_frames.is_dir():
                raise FileNotFoundError(f"Missing rendered frames dir: {sc_frames}")

            out_mgcv = mgcv_dir / f"{sc_name}.mgcv"
            subprocess.run(
                [
                    sys.executable,
                    args.pack_script,
                    "--frames-dir",
                    str(sc_frames),
                    "--out",
                    str(out_mgcv),
                    "--fps",
                    "24",
                    "--quality",
                    "84",
                ],
                check=True,
            )

            out_mp4 = mp4_dir / f"{sc_name}.mp4"
            subprocess.run(
                [
                    "ffmpeg",
                    "-y",
                    "-framerate",
                    "24",
                    "-pattern_type",
                    "glob",
                    "-i",
                    str(sc_frames / "frame_*.jpg"),
                    "-c:v",
                    "libx264",
                    "-crf",
                    "19",
                    "-pix_fmt",
                    "yuv420p",
                    str(out_mp4),
                ],
                check=True,
            )
            print(f"ENCODED {out_mp4.name} & {out_mgcv.name}", flush=True)


if __name__ == "__main__":
    main()
