import base64
import tempfile
import tomllib
import unittest
from datetime import datetime, timezone
from pathlib import Path

from latest_json import FILES, ROOT, latest

KEY = b"12345678"


def encode(*lines):
    return base64.b64encode("\n".join(lines).encode()).decode()


def public_key(key=KEY):
    return encode("untrusted comment: key", base64.b64encode(b"Ed" + key + b"k" * 32).decode())


def signature(version, key=KEY):
    line = base64.b64encode(b"ED" + key + b"s" * 64).decode()
    return encode("untrusted comment: signature", line, f"trusted comment: timestamp:1\tfile:x\tversion:{version}", "g")


class LatestJson(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        for pattern in set(FILES.values()):
            name = pattern.format(version="0.2.0")
            (self.folder / name).write_bytes(b"content")
            (self.folder / f"{name}.sig").write_text(signature("0.2.0"))

    def build(self, key=None):
        now = datetime(2026, 12, 27, 8, 0, tzinfo=timezone.utc)
        return latest(self.folder, "0.2.0", public_key() if key is None else key, {"de": "- Neu", "en": "- New"}, now)

    def test_every_platform_has_its_file(self):
        content = self.build()
        self.assertEqual(content["version"], "0.2.0")
        self.assertEqual(content["pub_date"], "2026-12-27T08:00:00Z")
        self.assertEqual(content["changes"], {"de": "- Neu", "en": "- New"})
        platforms = content["platforms"]
        self.assertEqual(platforms["darwin-aarch64"], platforms["darwin-x86_64"])
        self.assertEqual(
            platforms["linux-x86_64-deb"],
            {
                "url": "https://github.com/lift-off/liftoff-next/releases/download/v0.2.0/Liftoff-0.2.0.deb",
                "signature": signature("0.2.0"),
            },
        )

    def test_a_missing_file_stops_the_release(self):
        (self.folder / "Liftoff-0.2.0.rpm").unlink()
        self.assertRaisesRegex(SystemExit, "rpm is missing", self.build)

    def test_a_signature_for_another_version_stops_the_release(self):
        (self.folder / "Liftoff-0.2.0.deb.sig").write_text(signature("0.1.0"))
        self.assertRaisesRegex(SystemExit, "deb is not signed for version 0.2.0", self.build)

    def test_another_key_stops_the_release(self):
        with self.assertRaisesRegex(SystemExit, "another key"):
            self.build(key=public_key(b"87654321"))

    def test_an_empty_public_key_stops_the_release(self):
        with self.assertRaisesRegex(SystemExit, "public key"):
            self.build(key="")


class Beta(unittest.TestCase):
    def test_the_windows_setup_says_beta_until_version_1(self):
        version = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"]
        hooks = (ROOT / "apps/desktop/src-tauri/installer/windows-hooks.nsh").read_text()
        self.assertEqual(version.startswith("0."), "Liftoff Beta" in hooks)


if __name__ == "__main__":
    unittest.main()
