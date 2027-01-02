#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = ["pillow>=10"]
# ///
"""Convert a glTF ORM texture to a Unity Mask Map (URP, HDRP and Built-in).

R = metallic, G = occlusion, B = detail mask (white), A = smoothness (1 - roughness)

uv run orm_to_mask.py T_Name_ORM.png [-o T_Name_MaskMap.png]
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from PIL import Image, ImageChops


def convert(source: Path, target: Path) -> None:
    with Image.open(source) as image:
        occlusion, roughness, metallic = image.convert("RGB").split()
    detail = Image.new("L", occlusion.size, 255)
    Image.merge("RGBA", (metallic, occlusion, detail, ImageChops.invert(roughness))).save(target)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("orm", type=Path)
    parser.add_argument("-o", "--output", type=Path)
    args = parser.parse_args()
    if not args.orm.is_file():
        print(f"File not found: {args.orm}", file=sys.stderr)
        return 2
    target = args.output or args.orm.with_name(args.orm.stem.removesuffix("_ORM") + "_MaskMap.png")
    if target.resolve() == args.orm.resolve():
        print("The output would replace the ORM texture. Choose another name.", file=sys.stderr)
        return 2
    convert(args.orm, target)
    print(f"{target}: in Unity, turn off sRGB (Color Texture)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
