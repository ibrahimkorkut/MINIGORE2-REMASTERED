#!/usr/bin/env python3
"""Cloud & local compute capability detector for AI asset generation.

Checks availability of `colab` CLI, `kaggle` CLI, and local GPU/CPU via
`nvidia-smi` and stdlib `os`/`platform`, writing a deterministic JSON report.
Zero external dependencies.
"""

from __future__ import annotations

import argparse
import json
import os
import platform
import shutil
import subprocess
from datetime import datetime, timezone
from pathlib import Path


def _run_probe(cmd: list[str], timeout: float = 5.0) -> dict[str, object]:
    try:
        proc = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
        return {
            "available": proc.returncode == 0,
            "returncode": proc.returncode,
            "stdout": proc.stdout.strip(),
            "stderr": proc.stderr.strip(),
        }
    except FileNotFoundError:
        return {"available": False, "returncode": None, "stdout": "", "stderr": "binary not found"}
    except subprocess.TimeoutExpired:
        return {"available": False, "returncode": None, "stdout": "", "stderr": "timeout"}
    except Exception as exc:
        return {"available": False, "returncode": None, "stdout": "", "stderr": str(exc)}


def detect_nvidia_gpu() -> dict[str, object]:
    exe = shutil.which("nvidia-smi")
    if not exe:
        return {"available": False, "gpus": []}
    res = _run_probe(
        [exe, "--query-gpu=name,memory.total,memory.free,driver_version", "--format=csv,noheader,nounits"]
    )
    gpus: list[dict[str, object]] = []
    if res["available"] and res["stdout"]:
        for line in str(res["stdout"]).splitlines():
            parts = [p.strip() for p in line.split(",")]
            if len(parts) >= 4:
                try:
                    total_mb = float(parts[1])
                    free_mb = float(parts[2])
                except ValueError:
                    total_mb, free_mb = 0.0, 0.0
                gpus.append(
                    {
                        "name": parts[0],
                        "vram_total_mb": total_mb,
                        "vram_free_mb": free_mb,
                        "driver_version": parts[3],
                    }
                )
    return {"available": bool(gpus), "binary": exe, "gpus": gpus}


def detect_cli_tool(candidates: list[str], version_args: list[str]) -> dict[str, object]:
    for name in candidates:
        exe = shutil.which(name)
        if exe:
            probe = _run_probe([exe, *version_args])
            return {
                "installed": True,
                "binary": exe,
                "version_output": probe["stdout"] or probe["stderr"],
            }
    return {"installed": False, "binary": None, "version_output": ""}


def collect_compute_status(dry_run: bool = False) -> dict[str, object]:
    gpu = detect_nvidia_gpu()
    colab = detect_cli_tool(["colab", "google-colab"], ["--version"])
    kaggle = detect_cli_tool(["kaggle"], ["--version"])

    has_cloud = bool(colab["installed"] or kaggle["installed"])
    has_gpu_8gb = any(float(g.get("vram_total_mb", 0.0)) >= 8000.0 for g in gpu.get("gpus", []))  # type: ignore[arg-type]

    recommended_mode = "local_gpu" if has_gpu_8gb else ("cloud_notebook" if has_cloud else "local_procedural")

    return {
        "timestamp_utc": datetime.now(timezone.utc).isoformat(),
        "dry_run": dry_run,
        "host": {
            "system": platform.system(),
            "release": platform.release(),
            "machine": platform.machine(),
            "python": platform.python_version(),
            "cpu_count": os.cpu_count() or 1,
        },
        "cloud_clis": {
            "colab": colab,
            "kaggle": kaggle,
        },
        "local_gpu": gpu,
        "recommended_mode": recommended_mode,
        "notebook_directory": "notebooks/",
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Inspect Colab/Kaggle/GPU/CPU compute availability.")
    parser.add_argument("--dry-run", action="store_true", help="Inspect compute without dispatching remote jobs.")
    parser.add_argument(
        "--output",
        type=Path,
        default=Path(__file__).resolve().parent / "cloud_compute_status.json",
        help="Output JSON status path (default: tools/cloud_compute_status.json).",
    )
    args = parser.parse_args()

    status = collect_compute_status(dry_run=args.dry_run)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(status, indent=2), encoding="utf-8")

    print(
        f"[cloud_compute_manager] mode={status['recommended_mode']} "
        f"gpu={status['local_gpu']['available']} "  # type: ignore[index]
        f"colab={status['cloud_clis']['colab']['installed']} "  # type: ignore[index]
        f"kaggle={status['cloud_clis']['kaggle']['installed']} "  # type: ignore[index]
        f"written={args.output}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
