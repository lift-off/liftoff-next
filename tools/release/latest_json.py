"""Writes latest.json, the file that the app reads to find an update.

    python3 tools/release/latest_json.py <folder with packages and signatures> <version> <target file>

The keys of the platforms come from `get_urls` in tauri-plugin-updater: {os}-{arch}-{package}, then {os}-{arch}.
"""

import base64
import json
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONFIG = ROOT / "apps/desktop/src-tauri/tauri.conf.json"
CHANGES = ROOT / "docs/releases"
DOWNLOADS = "https://github.com/lift-off/liftoff-next/releases/download"
FILES = {
    "darwin-aarch64": "Liftoff-{version}.app.tar.gz",
    "darwin-x86_64": "Liftoff-{version}.app.tar.gz",
    "windows-x86_64": "Liftoff-{version}-setup.exe",
    "linux-x86_64-deb": "Liftoff-{version}.deb",
    "linux-x86_64-rpm": "Liftoff-{version}.rpm",
}


def key_id(minisign_line):
    """Two bytes for the algorithm come first, then eight for the key."""
    return base64.b64decode(minisign_line)[2:10]


def check_signature(signature, public_key, version, name):
    """Finds mix-ups before the users do. The app itself checks the content."""
    signature_lines = base64.b64decode(signature).decode().splitlines()
    key_lines = base64.b64decode(public_key).decode().splitlines()
    if len(key_lines) < 2:
        raise SystemExit("The public key in tauri.conf.json is missing.")
    if key_id(signature_lines[1]) != key_id(key_lines[1]):
        raise SystemExit(f"{name} is signed with another key than the one in tauri.conf.json.")
    if f"version:{version}" not in signature_lines[2].split("\t"):
        raise SystemExit(f"{name} is not signed for version {version}.")


def latest(folder, version, public_key, changes, now):
    platforms = {}
    for platform, pattern in FILES.items():
        name = pattern.format(version=version)
        if not (folder / name).is_file():
            raise SystemExit(f"{name} is missing.")
        signature = (folder / f"{name}.sig").read_text().strip()
        check_signature(signature, public_key, version, name)
        platforms[platform] = {"url": f"{DOWNLOADS}/v{version}/{name}", "signature": signature}
    return {
        "version": version,
        "pub_date": now.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "changes": changes,
        "platforms": platforms,
    }


def main():
    folder, version, target = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])
    public_key = json.loads(CONFIG.read_text())["plugins"]["updater"]["pubkey"]
    changes = {language: (CHANGES / f"{version}.{language}.md").read_text().strip() for language in ["de", "en"]}
    content = latest(folder, version, public_key, changes, datetime.now(timezone.utc))
    target.write_text(json.dumps(content, indent=2, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
