#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Measure a GLB without Blender: size, triangles, materials, images and names.

uv run check_glb.py file.glb [--json]
"""

from __future__ import annotations

import argparse
import json
import struct
import sys
from pathlib import Path

IDENTITY = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]


def read(path: Path) -> tuple[dict, bytes]:
    data = path.read_bytes()
    if data[:4] != b"glTF" or len(data) < 20:
        raise SystemExit(f"{path} is not a GLB file.")
    size = struct.unpack_from("<I", data, 12)[0]
    return json.loads(data[20 : 20 + size]), data[28 + size :]


def multiply(a: list[float], b: list[float]) -> list[float]:
    return [sum(a[k * 4 + r] * b[c * 4 + k] for k in range(4)) for c in range(4) for r in range(4)]


def local_matrix(node: dict) -> list[float]:
    if "matrix" in node:
        return node["matrix"]
    x, y, z, w = node.get("rotation", [0, 0, 0, 1])
    sx, sy, sz = node.get("scale", [1, 1, 1])
    tx, ty, tz = node.get("translation", [0, 0, 0])
    return [
        (1 - 2 * (y * y + z * z)) * sx, 2 * (x * y + z * w) * sx, 2 * (x * z - y * w) * sx, 0,
        2 * (x * y - z * w) * sy, (1 - 2 * (x * x + z * z)) * sy, 2 * (y * z + x * w) * sy, 0,
        2 * (x * z + y * w) * sz, 2 * (y * z - x * w) * sz, (1 - 2 * (x * x + y * y)) * sz, 0,
        tx, ty, tz, 1,
    ]  # fmt: skip


def image_size(blob: bytes) -> list[int] | None:
    if blob[:8] == b"\x89PNG\r\n\x1a\n":
        return list(struct.unpack_from(">II", blob, 16))
    pos = 2
    while blob[:2] == b"\xff\xd8" and pos + 9 < len(blob):
        marker, length = blob[pos + 1], struct.unpack_from(">H", blob, pos + 2)[0]
        if 0xC0 <= marker <= 0xCF and marker not in (0xC4, 0xC8, 0xCC):
            return list(struct.unpack_from(">HH", blob, pos + 5))[::-1]
        pos += 2 + length
    return None


def measure(path: Path) -> dict:
    doc, blob = read(path)
    nodes, accessors = doc.get("nodes", []), doc.get("accessors", [])
    low, high, meshes = [float("inf")] * 3, [float("-inf")] * 3, []

    def visit(index: int, parent: list[float]) -> None:
        node = nodes[index]
        world = multiply(parent, local_matrix(node))
        if "mesh" in node:
            triangles = 0
            for prim in doc["meshes"][node["mesh"]]["primitives"]:
                position = accessors[prim["attributes"]["POSITION"]]
                count = accessors[prim["indices"]]["count"] if "indices" in prim else position["count"]
                triangles += count // 3 if prim.get("mode", 4) == 4 else 0
                for corner in range(8):
                    p = [position["max" if corner >> i & 1 else "min"][i] for i in range(3)] + [1]
                    for axis in range(3):
                        value = sum(world[c * 4 + axis] * p[c] for c in range(4))
                        low[axis], high[axis] = min(low[axis], value), max(high[axis], value)
            meshes.append({"name": node.get("name", f"node {index}"), "triangles": triangles})
        for child in node.get("children", []):
            visit(child, world)

    scenes = doc.get("scenes", [])
    roots = scenes[doc.get("scene", 0)].get("nodes", []) if scenes else range(len(nodes))
    for root in roots:
        visit(root, IDENTITY)

    images = []
    for image in doc.get("images", []):
        view = doc["bufferViews"][image["bufferView"]] if "bufferView" in image else None
        start = view.get("byteOffset", 0) if view else 0
        size = image_size(blob[start : start + view["byteLength"]]) if view else None
        images.append({"name": image.get("name", ""), "size": size, "bytes": view["byteLength"] if view else None, "embedded": view is not None})

    materials = []
    for material in doc.get("materials", []):
        pbr = material.get("pbrMetallicRoughness", {})
        found = {
            "base_color": "baseColorTexture" in pbr,
            "orm": "metallicRoughnessTexture" in pbr,
            "normal": "normalTexture" in material,
            "occlusion": "occlusionTexture" in material,
        }
        materials.append({"name": material.get("name", ""), "maps": [k for k, v in found.items() if v]})
    return {
        "file": path.name,
        "bytes": path.stat().st_size,
        "size_m": [round(h - v, 4) for v, h in zip(low, high)] if meshes else None,
        "base_height_m": round(low[1], 4) if meshes else None,
        "triangles": sum(m["triangles"] for m in meshes),
        "meshes": meshes,
        "materials": materials,
        "images": images,
        "extensions_required": doc.get("extensionsRequired", []),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path", type=Path)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    if not args.path.is_file():
        print(f"File not found: {args.path}", file=sys.stderr)
        return 2
    data = measure(args.path)
    if args.json:
        print(json.dumps(data, indent=2))
        return 0
    print(f"{data['file']}: {data['bytes'] / 1e6:.2f} MB, {data['triangles']} triangles")
    if data["size_m"]:
        x, y, z = data["size_m"]
        print(f"size: {x} wide, {y} high, {z} deep (m); base at height {data['base_height_m']}")
    for mesh in data["meshes"]:
        print(f"mesh: {mesh['name']} ({mesh['triangles']} triangles)")
    for material in data["materials"]:
        print(f"material: {material['name']} ({', '.join(material['maps']) or 'no texture'})")
    for image in data["images"]:
        size = "x".join(map(str, image["size"])) if image["size"] else "unknown size"
        where = f", {image['bytes'] / 1e6:.2f} MB" if image["embedded"] else ", outside the file"
        print(f"image: {image['name']} {size}{where}")
    return 0 if data["meshes"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
