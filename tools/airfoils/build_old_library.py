"""Builds data/airfoils/old-liftoff from the airfoil database of the old Liftoff.

    git clone https://github.com/lift-off/liftoff
    python3 tools/airfoils/build_old_library.py path/to/liftoff

The families only show who designed or published an airfoil, as far as the name tells. Each one has
its own folder, so that it can be removed on request: delete the folder and its line below.
"""

import re
import shutil
import subprocess
import sys
import tempfile
import unicodedata
from collections import Counter
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parents[2]
OUTPUT = REPOSITORY / "data" / "airfoils" / "old-liftoff"
README = OUTPUT / "README.md"

# Folder, origin, pattern for the start of the name. The first match wins.
FAMILIES = [
    ("AG-HT-DAE", "Mark Drela", r"AG ?\d|HT ?\d|DAE-|Drela"),
    ("MH", "Martin Hepperle", r"MH ?\d"),
    ("HQ", "Helmut Quabeck", r"HQ"),
    ("HN", "Norbert Habbe", r"HN[- ]?\d"),
    ("RG", "Rolf Girsberger", r"RG[- ]?\d"),
    ("S-SD-SG-SA", "Michael Selig and others", r"(S|SD|SG|SA) ?\d{4}|SELIG|Misto"),
    ("Eppler", "Richard Eppler", r"EPPLER|E\d|EA "),
    ("Wortmann-FX", "Franz Xaver Wortmann", r"FX|WORTMANN|BELL-WORTMANN"),
    ("Althaus", "Dieter Althaus", r"ALTHAUS|AH 79-|AH-[67]-"),
    ("Ritz", "F. Ritz", r"RITZ"),
    ("Marzocchi-MM", "Mario Marzocchi", r"MM \d"),
    ("Siegmann-HS", "Hartmut Siegmann", r"HS \d"),
    ("Benedek", "György Benedek", r"BE\d|BENEDEK"),
    ("NACA-NASA", "NACA and NASA", r"NACA|NASA|NA0|NA\d|N63|N64|N65|N16|N23|NLF|HSNLF|SC\(2\)"),
    ("Goettingen", "Aerodynamische Versuchsanstalt Göttingen", r"GOE|GO-|GOO|G[OÖ]TTINGEN|MVA"),
]
OTHER = ("Other", "Many authors, or unknown")


def main(old_repository: Path) -> None:
    if OUTPUT.exists():
        sys.exit(f"{OUTPUT} exists. Move it away first.")
    with tempfile.TemporaryDirectory() as folder:
        flat = Path(folder)
        source = old_repository / "src" / "airfoils"
        command = ["cargo", "run", "--release", "-p", "liftoff-cli", "--", "airfoils", "import"]
        subprocess.run([*command, source, flat], check=True, cwd=REPOSITORY)
        for file in sorted(flat.glob("*.liftoff")):
            target = OUTPUT / family_of(file.stem)
            target.mkdir(parents=True, exist_ok=True)
            shutil.move(file, target / ascii_name(file.name))
    print_table()


def ascii_name(name: str) -> str:
    """The Finder writes accents in another form, which breaks the signature of the app."""
    return unicodedata.normalize("NFKD", name).encode("ascii", "ignore").decode()


def family_of(name: str) -> str:
    for folder, _, pattern in FAMILIES:
        if re.match(pattern, name, re.IGNORECASE):
            return folder
    return OTHER[0]


def print_table() -> None:
    counts = Counter(file.parent.name for file in OUTPUT.glob("*/*.liftoff"))
    print("| Folder | Airfoils | Origin, as far as the name tells |\n|---|---|---|")
    for folder, origin, *_ in [*FAMILIES, OTHER]:
        print(f"| {folder} | {counts[folder]} | {origin} |")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
