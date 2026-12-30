"""Writes the network of NeuralFoil in the format that airfoil-analysis embeds.

    pip install -r tools/airfoils/requirements.txt
    python tools/airfoils/export_neuralfoil_weights.py

All numbers are little-endian without padding: first the confidence distribution as f64
(26 means, 26 x 26 whitener, offset), then weights and biases of each layer as f32, row by row.
Boundary layer outputs are left out.
"""

from importlib.metadata import version
from pathlib import Path

import neuralfoil
import numpy as np
from neuralfoil._artifact import load_model_artifact

MODEL = "xlarge"
SCALAR_OUTPUTS = 6
OUTPUT = Path(__file__).resolve().parents[2] / "src" / "shared" / "airfoil-analysis" / "weights"


def main():
    model = load_model_artifact(Path(neuralfoil.__file__).parent / "models" / f"nn-{MODEL}.npz")
    layers = list(model.layers)
    weight, bias = layers[-1]
    layers[-1] = weight[:SCALAR_OUTPUTS], bias[:SCALAR_OUTPUTS]
    parts = [
        np.asarray(model.distribution[key], dtype="<f8").tobytes()
        for key in (
            "confidence_mean_inputs_scaled",
            "confidence_input_whitener_scaled",
            "confidence_distance_offset",
        )
    ] + [array.astype("<f4").tobytes() for layer in layers for array in layer]
    path = OUTPUT / f"neuralfoil-{version('neuralfoil')}-{MODEL}.bin"
    path.write_bytes(b"".join(parts))
    print(f"{path.name}: {path.stat().st_size} bytes, layers {[w.shape for w, _ in layers]}")


if __name__ == "__main__":
    main()
