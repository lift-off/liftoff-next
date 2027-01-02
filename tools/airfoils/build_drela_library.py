"""Builds data/airfoils/drela from Mark Drela's coordinates, with polars computed like those of JX.

    pip install -r tools/airfoils/requirements.txt
    python tools/airfoils/build_drela_library.py path/to/folder/with/the/dat/files

Download the files named in AIRFOILS from SOURCE first.
"""

import sys
from pathlib import Path

from build_jx_library import polars, to_json

OUTPUT = Path(__file__).resolve().parents[2] / "data" / "airfoils" / "drela"
SOURCE = "https://charlesriverrc.org/articles/on-line-plans/mark-drela-designs/"

# File -> use, as the page of the source describes it.
AIRFOILS = {
    "ag34.dat": "Root of heavier built-up 3 m gliders, followed by AG 35 and AG 36",
    "ag35.dat": "Root of light built-up 2 m and 3 m gliders, followed by AG 36 to AG 38",
    "ag36.dat": "Built-up gliders, between AG 35 and AG 37, or root of 1.5 m hand launch gliders",
    "ag37.dat": "Built-up gliders, between AG 36 and AG 38",
    "ag38.dat": "Tip of built-up gliders, after AG 37",
    "ag44ct-02r.dat": "Root of light composite 2 m gliders with ailerons, flap at -2 degrees",
    "ag45ct-02r.dat": "Light composite 2 m gliders with ailerons, after AG44ct, flap at -2 degrees",
    "ht13.dat": "Tail of heavier 2 m gliders",
    "ht14.dat": "Tail of 3 m and heavy gliders",
    "ht21.dat": "Built-up tail",
}


def read_dat(path):
    lines = path.read_text().splitlines()
    points = [[float(v) for v in line.split()] for line in lines[1:] if line.strip()]
    for x, y in (points[0], points[-1]):
        if abs(x - 1) > 0.001 or abs(y) > 0.01:
            raise ValueError(f"{path}: does not start and end at the trailing edge")
    if points[0][1] < points[-1][1]:
        raise ValueError(f"{path}: does not start with the upper side")
    return lines[0].strip(), points


def main():
    OUTPUT.mkdir(parents=True, exist_ok=True)
    for file, use in AIRFOILS.items():
        name, points = read_dat(Path(sys.argv[1]) / file)
        airfoil = {
            "format": "liftoff-airfoil",
            "formatVersion": 1,
            "name": name,
            "description": use,
            "source": f"Coordinates by Mark Drela, {SOURCE}{file}",
            "coordinates": points,
            "polars": polars(points),
        }
        (OUTPUT / f"{name}.liftoff").write_text(to_json(airfoil), encoding="utf-8")
        print(name)


if __name__ == "__main__":
    main()
