"""Collects the licenses of all Rust crates in the apps.

Writes one THIRD-PARTY.txt per app. Run it after every change of the dependencies:

    python3 tools/licenses/build_third_party.py

The list of the Android app also needs what its Gradle build needs, see README.md.
"""

import json
import re
import subprocess
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
APPS = [
    ("liftoff-desktop", ["aarch64-apple-darwin", "x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu"],
     ROOT / "src/desktop/src-tauri/THIRD-PARTY.txt"),
    ("liftoff-mobile", ["aarch64-apple-ios"], ROOT / "src/ios/Liftoff/THIRD-PARTY.txt"),
    ("liftoff-mobile", ["aarch64-linux-android", "armv7-linux-androideabi", "x86_64-linux-android"],
     ROOT / "src/android/THIRD-PARTY.txt"),
]
# What the Android app has besides Rust: the start of the Maven group, the license and the source.
ANDROID_GROUPS = {
    "androidx.": ("Apache-2.0", "https://android.googlesource.com/platform/frameworks/support"),
    "com.google.guava": ("Apache-2.0", "https://github.com/google/guava"),
    "net.java.dev.jna": ("Apache-2.0 OR LGPL-2.1-or-later", "https://github.com/java-native-access/jna"),
    "org.jetbrains.kotlin:": ("Apache-2.0", "https://github.com/JetBrains/kotlin"),
    "org.jetbrains.kotlinx:kotlinx-coroutines": ("Apache-2.0", "https://github.com/Kotlin/kotlinx.coroutines"),
    "org.jetbrains.kotlinx:kotlinx-serialization": ("Apache-2.0", "https://github.com/Kotlin/kotlinx.serialization"),
    "org.jetbrains:annotations": ("Apache-2.0", "https://github.com/JetBrains/java-annotations"),
    "org.jspecify": ("Apache-2.0", "https://github.com/jspecify/jspecify"),
}
LIBFFI_FILE = Path(__file__).with_name("libffi.txt")
LICENSE_FILE = re.compile(r"(licen[sc]e|copying|copyright|unlicense)", re.IGNORECASE)
MPL_FILE = Path(__file__).with_name("MPL-2.0.txt")
RULE = "=" * 78
MIT = """\
Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
of the Software, and to permit persons to whom the Software is furnished to do
so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE."""


def run(*command):
    return subprocess.run(command, cwd=ROOT, check=True, capture_output=True, text=True).stdout


def shipped_crates(package, platforms):
    """Name and version of every crate that ends up in the app. Build tools are not in it."""
    crates = set()
    for platform in platforms:
        tree = run("cargo", "tree", "--locked", "-p", package, "-e", "normal",
                   "--target", platform, "--prefix", "none", "--format", "{p}")
        crates |= {tuple(line.split()[:2]) for line in tree.splitlines() if line}
    return crates


def license_files(folder):
    files = [p for p in folder.iterdir() if p.is_file() and LICENSE_FILE.search(p.name) and p.suffix != ".rs"]
    folders = [p for p in folder.iterdir() if p.is_dir() and LICENSE_FILE.fullmatch(p.name.rstrip("sS"))]
    return sorted(files + [p for sub in folders for p in sub.iterdir() if p.is_file()])


def text_of(path):
    lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
    return "\n".join(line.rstrip() for line in lines).strip()


def write_licenses(metadata, app, platforms, target):
    shipped = shipped_crates(app, platforms)
    under_apache, by_text, notices, missing, missing_mpl = [], defaultdict(list), [], [], []
    apache_text = text_of(ROOT / "LICENSE")
    for package in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
        if package["source"] is None or (package["name"], "v" + package["version"]) not in shipped:
            continue
        expression = (package["license"] or "").replace("/", " OR ")
        name = f"{package['name']} {package['version']}"
        link = package["repository"] or f"https://crates.io/crates/{package['name']}"
        entry = f"{name} ({expression}), {link}"
        folder = Path(package["manifest_path"]).parent
        notices += [(name, text_of(p)) for p in folder.glob("NOTICE*") if p.is_file()]
        # Where there is a choice, Liftoff takes the Apache License, its own one.
        if "Apache-2.0" in expression and " AND " not in expression:
            under_apache.append(entry)
            continue
        files = license_files(folder)
        if not files:
            (missing_mpl if expression == "MPL-2.0" else missing).append(entry)
        for path in files:
            text = text_of(path)
            if "AND" in expression or not text.startswith("Apache License"):
                by_text[text].append(entry)

    title = "Rust libraries in Liftoff"
    if "android" in platforms[0]:
        title = "Libraries in Liftoff"
        libraries = android_libraries()
        under_apache = sorted(under_apache + libraries)
        by_text[text_of(LIBFFI_FILE)] = [entry for entry in libraries if entry.startswith("net.java.dev.jna:")]
    parts = [
        f"{title}\n\nLiftoff uses the libraries below. Their source code is available at the\n"
        "addresses given and at https://crates.io.",
        "The following libraries are used under the Apache License 2.0:\n\n" + "\n".join(under_apache)
        + "\n\n" + apache_text,
        *(f"Notice of {name}:\n\n{text}" for name, text in notices),
        *("\n".join(dict.fromkeys(entries)) + "\n\n" + text
          for text, entries in sorted(by_text.items(), key=lambda item: item[1])),
    ]
    if missing_mpl:
        parts.append("These libraries name the Mozilla Public License 2.0 but do not contain its text:\n\n"
                     + "\n".join(missing_mpl) + "\n\n" + text_of(MPL_FILE))
    if missing:
        parts.append("These libraries name their license but do not contain its text. The texts of the\n"
                     "other licenses are above, this is the MIT License:\n\n" + "\n".join(missing) + "\n\n" + MIT)
    target.write_text(f"\n\n{RULE}\n\n".join(parts) + "\n", encoding="utf-8")
    print(f"{app}: {len(under_apache)} under Apache, {len(by_text)} other texts, {len(notices)} notices, no text: {missing + missing_mpl}")


def android_libraries():
    """Everything in the release build, also what the libraries bring themselves."""
    tree = run("src/android/gradlew", "-p", "src/android", "-q", ":app:dependencies", "--configuration", "releaseRuntimeClasspath")
    versions = dict(re.findall(r"--- ([\w.-]+:[\w.-]+)(?::[^\s:]+ ->|:| ->) ?([\w.-]+)", tree))
    entries = []
    for name, version in sorted(versions.items()):
        # A list of versions is no library. The parts for one platform belong to the library with the plain name.
        if name.endswith("-bom") or re.sub(r"-(android|jvm)$", "", name) in versions.keys() - {name}:
            continue
        license, link = next(value for group, value in ANDROID_GROUPS.items() if name.startswith(group))
        entries.append(f"{name} {version} ({license}), {link}")
    return entries


def main():
    metadata = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1"))
    for app, platforms, target in APPS:
        write_licenses(metadata, app, platforms, target)


main()
