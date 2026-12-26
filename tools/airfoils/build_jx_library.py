"""Builds data/airfoils/jx from the JX airfoil library, with polars computed by NeuralFoil.

    git clone https://github.com/jxjo/Airfoils
    pip install -r tools/airfoils/requirements.txt
    python tools/airfoils/build_jx_library.py path/to/Airfoils
"""

import json
import re
import subprocess
import sys
from importlib.metadata import version
from pathlib import Path

import neuralfoil
import numpy as np

OUTPUT = Path(__file__).resolve().parents[2] / "data" / "airfoils" / "jx"

# Family -> folders in the source library. Earlier folders win when a file is in both.
FAMILIES = {
    "JX-GS3": ["JX-GS", "JX-GS/blended"],
    "JX-GT3": ["JX-GT", "JX-GT/blended"],
    "JX-GP4": ["JX-GP"],
    "JX-MT": ["JX-MT", "JX-MT/blended"],
    "JX-MTW": ["JX-MT/JX-MTW"],
    "JX-ST": ["JX-ST", "JX-ST/blended"],
    "JX-RS": ["JX-RS"],
    "JX-Fe": ["JX-Fe"],
}
USE = {
    "JX-GS3": "High speed F3F slope gliders",
    "JX-GT3": "All-round F3F/F3B, slope gliders",
    "JX-GP4": "F3F/F3B, medium to light conditions",
    "JX-MT": "Small, fast 60-inch slope gliders",
    "JX-MTW": "Small slope gliders, wooden construction",
    "JX-ST": "Large gliders with high wing loading and aspect ratio",
    "JX-RS": "Flying planks",
    "JX-Fe": "Tailplane and fin",
}

# The 20 steps of the old Liftoff database, then higher ones for large and fast gliders.
REYNOLDS = [k * 1000 for k in (
    30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 170, 200, 250, 300, 350, 400, 500,
    600, 800, 1000, 1500,
)]
N_CRIT = 9.0
MODEL = "xlarge"
ALPHA = np.arange(-10.0, 15.01, 0.5)
MIN_CONFIDENCE = 0.5


def read_dat(path):
    lines = path.read_text().splitlines()
    points = [[float(v) for v in line.split()] for line in lines[1:] if line.strip()]
    if points[0][0] != 1.0 or points[-1][0] != 1.0 or points[0][1] < points[-1][1]:
        raise ValueError(f"{path}: not in Selig order")
    return lines[0].strip(), points


def usable_range(cl, confidence):
    """The part around zero lift where lift rises with the angle and the network is confident."""
    middle = int(np.abs(cl).argmin())
    first = last = middle
    while first > 0 and cl[first - 1] < cl[first] and confidence[first - 1] >= MIN_CONFIDENCE:
        first -= 1
    while last < len(cl) - 1 and cl[last + 1] > cl[last] and confidence[last + 1] >= MIN_CONFIDENCE:
        last += 1
    return slice(first, last + 1)


def polars(points):
    aero = neuralfoil.get_aero_from_coordinates(
        np.array(points), ALPHA[:, None], np.array(REYNOLDS, dtype=float),
        n_crit=N_CRIT, model_size=MODEL,
    )
    method = f"NeuralFoil {version('neuralfoil')} {MODEL}, Ncrit {N_CRIT:g}"
    result = []
    for i, reynolds in enumerate(REYNOLDS):
        cl = aero["CL"][:, i].round(4)
        cd = aero["CD"][:, i].round(5)
        part = usable_range(cl, aero["analysis_confidence"][:, i])
        result.append({
            "reynolds": reynolds,
            "method": method,
            "points": [[float(a), float(b)] for a, b in zip(cl[part], cd[part])],
        })
    return result


def to_json(airfoil):
    """Indented JSON, but with each coordinate or polar point on one line."""
    text = json.dumps(airfoil, indent=1, ensure_ascii=False)
    return re.sub(r"\[\s+(-?[\d.e-]+),\s+(-?[\d.e-]+)\s+\]", r"[\1, \2]", text) + "\n"


def main():
    library = Path(sys.argv[1])
    commit = subprocess.check_output(
        ["git", "-C", str(library), "rev-parse", "HEAD"], text=True).strip()
    for family, folders in FAMILIES.items():
        files = {}
        for folder in folders:
            for path in sorted((library / folder).glob("*.dat")):
                files.setdefault(path.name, path)
        target = OUTPUT / family
        target.mkdir(parents=True, exist_ok=True)
        for path in files.values():
            name, points = read_dat(path)
            if name != path.stem:
                raise ValueError(f"{path}: name is {name}")
            airfoil = {
                "format": "liftoff-airfoil",
                "formatVersion": 1,
                "name": name,
                "description": USE[family],
                "source": "Coordinates by Jochen Guenzel (jxjo), CC BY-SA 4.0, "
                          f"https://github.com/jxjo/Airfoils/blob/{commit}/"
                          f"{path.relative_to(library).as_posix()}",
                "coordinates": points,
                "polars": polars(points),
            }
            (target / f"{name}.liftoff").write_text(to_json(airfoil), encoding="utf-8")
        print(f"{family}: {len(files)}")


if __name__ == "__main__":
    main()
