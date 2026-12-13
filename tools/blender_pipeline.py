#!/usr/bin/env python3
"""Blender 5.2 headless pipeline runner for Minigore 2: Zombies Remastered.

Locates Blender 5.2 (`C:\\Program Files\\Blender Foundation\\Blender 5.2\\blender.exe`
or PATH / `BLENDER_EXE`) and executes `blender/scripts/build_all.py` and
`blender/scripts/render_previews.py` cleanly.
"""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
from pathlib import Path

DEFAULT_BLENDER_PATHS = [
    Path(r"C:\Program Files\Blender Foundation\Blender 5.2\blender.exe"),
    Path(r"C:\Program Files\Blender Foundation\Blender 5.1\blender.exe"),
    Path(r"C:\Program Files\Blender Foundation\Blender 5.0\blender.exe"),
]


def find_blender_executable(override: Path | None = None) -> Path | None:
    if override and override.exists():
        return override
    env_exe = os.environ.get("BLENDER_EXE")
    if env_exe and Path(env_exe).exists():
        return Path(env_exe)
    for candidate in DEFAULT_BLENDER_PATHS:
        if candidate.exists():
            return candidate
    from_path = shutil.which("blender")
    return Path(from_path) if from_path else None


def run_blender_script(blender_exe: Path, script_path: Path, project_root: Path, dry_run: bool) -> int:
    if not script_path.exists():
        if dry_run:
            print(f"[blender_pipeline] WARNING: script not found yet: {script_path}")
        else:
            print(f"[blender_pipeline] ERROR: script missing: {script_path}")
            return 2
    cmd = [str(blender_exe), "--background", "--factory-startup", "--python", str(script_path)]
    print(f"[blender_pipeline] {'DRY-RUN ' if dry_run else ''}cmd: {' '.join(cmd)}")
    if dry_run:
        return 0
    proc = subprocess.run(cmd, cwd=str(project_root))
    return proc.returncode


def main() -> int:
    parser = argparse.ArgumentParser(description="Run Blender 5.2 headless build and preview scripts.")
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parents[1],
        help="Project root directory.",
    )
    parser.add_argument("--blender-path", type=Path, default=None, help="Explicit path to blender.exe.")
    parser.add_argument("--skip-previews", action="store_true", help="Run build_all.py only.")
    parser.add_argument("--only", choices=("build_all", "render_previews"), default=None, help="Run a single stage.")
    parser.add_argument("--dry-run", action="store_true", help="Print Blender commands without executing.")
    args = parser.parse_args()

    blender_exe = find_blender_executable(args.blender_path)
    if blender_exe is None:
        if args.dry_run:
            blender_exe = DEFAULT_BLENDER_PATHS[0]
            print(f"[blender_pipeline] WARNING: Blender not found locally; dry-run using {blender_exe}")
        else:
            print("[blender_pipeline] ERROR: Blender 5.2 executable not found (checked default path, BLENDER_EXE, PATH).")
            return 1

    scripts_dir = args.root / "blender" / "scripts"
    stages: list[Path] = []
    if args.only == "build_all":
        stages = [scripts_dir / "build_all.py"]
    elif args.only == "render_previews":
        stages = [scripts_dir / "render_previews.py"]
    else:
        stages = [scripts_dir / "build_all.py"]
        if not args.skip_previews:
            stages.append(scripts_dir / "render_previews.py")

    for script in stages:
        rc = run_blender_script(blender_exe, script, args.root, dry_run=args.dry_run)
        if rc != 0:
            print(f"[blender_pipeline] FAILED stage={script.name} exit={rc}")
            return rc

    print("[blender_pipeline] complete.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
