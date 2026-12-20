"""Exports the person detector's default model, D-FINE-N trained on COCO, to ONNX.

The weights come from the Hugging Face port of D-FINE (ustc-community/dfine-nano-coco, Apache-2.0) at a pinned
revision: the script downloads them and checks their SHA-256 before it loads them. The ONNX file takes
`pixel_values` (1 × 3 × height × width, RGB from 0 to 1, any size) and gives `logits` and `pred_boxes`, which
Sentinela reads. The Dockerfile runs it, and so can you:

    pip install torch==2.16.0 transformers==5.27.1 onnx==1.24.0
    python -I scripts/export_detector.py dfine-n-coco.onnx
"""

import hashlib
import sys
import tempfile
import urllib.request
from pathlib import Path

import torch
from transformers import DFineForObjectDetection

REPOSITORY = "ustc-community/dfine-nano-coco"
REVISION = "066438d3d8f0da137a37b38fdf3368fd4afceced"
FILES = {
    "config.json": "7edf2d96d3deb10aa4ec920be0e8e444b617454545bb58093e32bd8e2b96fa2f",
    "model.safetensors": "19e06bdc873da819920a8d373b879721a5b9759d822f8213220bb09abbdab58b",
}


class Outputs(torch.nn.Module):
    """The model with plain tensors out: the class scores before the sigmoid and the boxes."""

    def __init__(self, model):
        super().__init__()
        self.model = model

    def forward(self, pixel_values):
        out = self.model(pixel_values=pixel_values)
        return out.logits, out.pred_boxes


def download(folder):
    """Downloads the pinned files into the folder and stops on a SHA-256 that differs."""
    for name, expected in FILES.items():
        url = f"https://huggingface.co/{REPOSITORY}/resolve/{REVISION}/{name}"
        with urllib.request.urlopen(url, timeout=120) as response:
            data = response.read()
        actual = hashlib.sha256(data).hexdigest()
        if actual != expected:
            sys.exit(f"{name}: SHA-256 {actual}, expected {expected}")
        (folder / name).write_bytes(data)
        print(f"{name}: SHA-256 checked")


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: export_detector.py <out.onnx>")
    with tempfile.TemporaryDirectory() as folder:
        download(Path(folder))
        model = DFineForObjectDetection.from_pretrained(folder).eval()
        torch.onnx.export(
            Outputs(model),
            torch.rand(1, 3, 640, 640, generator=torch.Generator().manual_seed(0)),
            sys.argv[1],
            opset_version=17,
            input_names=["pixel_values"],
            output_names=["logits", "pred_boxes"],
            dynamic_axes={"pixel_values": {2: "height", 3: "width"}},
            dynamo=False,
        )
    print(f"{sys.argv[1]}: SHA-256 {hashlib.sha256(Path(sys.argv[1]).read_bytes()).hexdigest()}")


if __name__ == "__main__":
    main()
