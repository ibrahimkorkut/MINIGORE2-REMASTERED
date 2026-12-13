"""Creates an annotated git tag, packages builds/win64, and publishes a GitHub Release.

Uses git credential helper (`git credential fill`) so tokens never appear in CLI args or files.
"""

import argparse
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request
import zipfile


ROOT = pathlib.Path(__file__).resolve().parent.parent


def get_github_token() -> str:
    proc = subprocess.run(
        ["git", "credential", "fill"],
        input="protocol=https\nhost=github.com\n",
        capture_output=True,
        text=True,
        check=True,
    )
    for line in proc.stdout.splitlines():
        if line.startswith("password="):
            tok = line.split("=", 1)[1].strip()
            if tok:
                return tok
    raise RuntimeError("No GitHub token returned by git credential helper")


def api_request(method: str, url: str, token: str, data=None, headers=None, timeout=60):
    req_headers = {
        "Authorization": f"Bearer {token}",
        "Accept": "application/vnd.github+json",
        "User-Agent": "MINIGORE2-REMASTERED-Publisher/1.0",
    }
    if headers:
        req_headers.update(headers)

    body = None
    if data is not None:
        if isinstance(data, (bytes, bytearray)):
            body = data
        else:
            body = json.dumps(data).encode("utf-8")
            req_headers.setdefault("Content-Type", "application/json")

    req = urllib.request.Request(url, data=body, headers=req_headers, method=method)
    try:
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            raw = resp.read()
            return resp.status, (json.loads(raw.decode("utf-8")) if raw else {})
    except urllib.error.HTTPError as err:
        detail = err.read().decode("utf-8", errors="replace")
        raise RuntimeError(f"GitHub API {method} {url} failed ({err.code}): {detail}") from err


def ensure_tag_pushed(tag_name: str, release_title: str):
    existing = subprocess.run(
        ["git", "tag", "-l", tag_name],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    ).stdout.strip()
    if not existing:
        subprocess.run(
            ["git", "tag", "-a", tag_name, "-m", release_title],
            cwd=ROOT,
            check=True,
        )
    subprocess.run(["git", "push", "origin", tag_name], cwd=ROOT, check=True)


def build_portable_zip(zip_dir: pathlib.Path, out_zip: pathlib.Path) -> pathlib.Path:
    excluded_names = {"minigore2_save.json"}
    with zipfile.ZipFile(out_zip, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=6) as zf:
        for path in sorted(zip_dir.rglob("*")):
            if not path.is_file():
                continue
            if path.name in excluded_names or path.suffix.lower() == ".log":
                continue
            rel = path.relative_to(zip_dir)
            zf.write(path, arcname=str(rel))
    return out_zip


def main():
    parser = argparse.ArgumentParser(description="Publish a versioned GitHub Release for MINIGORE2-REMASTERED")
    parser.add_argument("--version", required=True, help="Version number without prefix, e.g. 1.0 or 1.1")
    parser.add_argument("--notes-file", required=True, help="Path to Markdown release notes")
    parser.add_argument("--repo", default="ibrahimkorkut/MINIGORE2-REMASTERED", help="GitHub owner/repo")
    parser.add_argument("--zip-dir", default="builds/win64", help="Portable build directory to zip")
    args = parser.parse_args()

    ver = args.version.lstrip("vV")
    tag_name = f"v{ver}"
    release_title = f"MINIGORE2-REMASTERED V{ver}"
    notes_path = (ROOT / args.notes_file) if not os.path.isabs(args.notes_file) else pathlib.Path(args.notes_file)
    notes_md = notes_path.read_text(encoding="utf-8")
    zip_dir = (ROOT / args.zip_dir) if not os.path.isabs(args.zip_dir) else pathlib.Path(args.zip_dir)
    if not zip_dir.is_dir():
        raise FileNotFoundError(f"Portable build directory not found: {zip_dir}")

    token = get_github_token()
    ensure_tag_pushed(tag_name, release_title)

    asset_name = f"MINIGORE2-REMASTERED-v{ver}-win64.zip"
    with tempfile.TemporaryDirectory() as tmpdir:
        zip_path = build_portable_zip(zip_dir, pathlib.Path(tmpdir) / asset_name)
        zip_bytes = zip_path.read_bytes()
        print(f"Packaged {asset_name} ({len(zip_bytes) / (1024 * 1024):.2f} MB)")

        # Create or reuse existing release for this tag
        try:
            _, release = api_request(
                "GET",
                f"https://api.github.com/repos/{args.repo}/releases/tags/{tag_name}",
                token,
            )
            _, release = api_request(
                "PATCH",
                f"https://api.github.com/repos/{args.repo}/releases/{release['id']}",
                token,
                data={"tag_name": tag_name, "name": release_title, "body": notes_md},
            )
        except RuntimeError:
            _, release = api_request(
                "POST",
                f"https://api.github.com/repos/{args.repo}/releases",
                token,
                data={
                    "tag_name": tag_name,
                    "target_commitish": "main",
                    "name": release_title,
                    "body": notes_md,
                    "draft": False,
                    "prerelease": False,
                },
            )

        # Delete pre-existing asset with the same filename before re-uploading
        for existing_asset in release.get("assets", []):
            if existing_asset.get("name") == asset_name:
                api_request(
                    "DELETE",
                    f"https://api.github.com/repos/{args.repo}/releases/assets/{existing_asset['id']}",
                    token,
                )

        upload_base = release["upload_url"].split("{", 1)[0]
        upload_url = f"{upload_base}?name={asset_name}"
        _, uploaded = api_request(
            "POST",
            upload_url,
            token,
            data=zip_bytes,
            headers={"Content-Type": "application/zip"},
            timeout=300,
        )

        print(f"RELEASE_URL={release['html_url']}")
        print(f"ASSET_URL={uploaded['browser_download_url']}")


if __name__ == "__main__":
    main()
