"""Writes reference results of the original NeuralFoil for the tests of airfoil-analysis.

    pip install -r tools/airfoils/requirements.txt
    python tools/airfoils/build_neuralfoil_reference.py

Only airfoils that we may ship are used: NACA airfoils from their formula, and JX.
"""

import json
from pathlib import Path

import neuralfoil
import numpy as np
from aerosandbox.geometry.airfoil.airfoil_families import get_NACA_coordinates

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "src" / "shared" / "airfoil-analysis" / "tests" / "neuralfoil_reference.txt"

ANGLES = [-12.0, -5.0, 0.0, 2.5, 7.0, 14.0]
REYNOLDS = [30e3, 80e3, 200e3, 1e6]
# Ncrit, forced transition on the upper and lower side
FLOWS = [(9.0, 1.0, 1.0), (12.0, 0.4, 1.0), (4.0, 1.0, 0.2)]


def jx(name):
    path = ROOT / "data" / "airfoils" / "jx" / name.rsplit("-", 1)[0] / f"{name}.liftoff"
    return np.array(json.loads(path.read_text(encoding="utf-8"))["coordinates"])


def rotate(points, degrees):
    cos, sin = np.cos(np.radians(degrees)), np.sin(np.radians(degrees))
    return points @ np.array([[cos, -sin], [sin, cos]])


def airfoils():
    thin = jx("JX-GS3-60")
    return {
        "NACA 0009": get_NACA_coordinates("naca0009", n_points_per_side=60),
        "NACA 2412": get_NACA_coordinates("naca2412", n_points_per_side=20),
        "JX-GS3-60": thin,
        "JX-ST-150": jx("JX-ST-150"),
        "JX-GS3-60 from the lower side": thin[::-1],
        "JX-GS3-60 moved, scaled and rotated": rotate(thin, 3) * 200 + [3, 4],
        "JX-GS3-60 with 15 points": thin[np.linspace(0, len(thin) - 1, 15).astype(int)],
    }


def line(keyword, values):
    return " ".join([keyword, *(repr(float(value)) for value in values)])


def main():
    lines = []
    for name, points in airfoils().items():
        lines.append(f"airfoil {name}")
        lines += [line("point", point) for point in points]
        for n_crit, xtr_upper, xtr_lower in FLOWS:
            lines.append(line("flow", (n_crit, xtr_upper, xtr_lower)))
            for reynolds in REYNOLDS:
                aero = neuralfoil.get_aero_from_coordinates(
                    points, np.array(ANGLES), reynolds, n_crit=n_crit,
                    xtr_upper=xtr_upper, xtr_lower=xtr_lower, model_size="xlarge",
                )
                columns = (
                    aero["analysis_confidence"], aero["CL"], aero["CD"], aero["CM"],
                    aero["transition"]["upper"], aero["transition"]["lower"],
                )
                for angle, *values in zip(ANGLES, *columns):
                    lines.append(line("result", (angle, reynolds, *(f"{v:.8g}" for v in values))))
    OUTPUT.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
