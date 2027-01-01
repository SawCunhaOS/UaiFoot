"""Find and download CC0 textures from Poly Haven and ambientCG, with the license written down.

  uv run scripts/fetch_texture.py search polyhaven "dark planks"
  uv run scripts/fetch_texture.py get polyhaven dark_wooden_planks --res 1k --out textures

`get` writes the maps and <id>.json, whose `material_from_textures` holds the arguments of that MCP
tool: files, real size of the tile, license and page. Only standard library.
"""

from __future__ import annotations

import argparse
import hashlib
import io
import json
import re
import sys
import urllib.error
import urllib.parse
import urllib.request
import zipfile
from pathlib import Path

# Both sites want to know who is calling.
AGENT = "MeshMind/0.3 (+https://github.com/mateus-fraga/MeshMind)"
HOSTS = {"api.polyhaven.com", "dl.polyhaven.org", "ambientcg.com"}
CREDIT = "Search and download by Poly Haven (https://polyhaven.com)"
MAX_BYTES = 300_000_000


def fetch(url: str) -> bytes:
    if urllib.parse.urlsplit(url).scheme != "https" or urllib.parse.urlsplit(url).hostname not in HOSTS:
        raise SystemExit(f"Refused address: {url}")
    try:
        with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": AGENT}), timeout=60) as answer:
            data = answer.read(MAX_BYTES + 1)
    except urllib.error.HTTPError as exc:
        raise SystemExit(f"{url} answered {exc.code}. Check the id with `search`.") from exc
    except urllib.error.URLError as exc:
        raise SystemExit(f"No connection to {url}: {exc.reason}") from exc
    if len(data) > MAX_BYTES:
        raise SystemExit("The file is too large: ask for a smaller --res.")
    return data


def ambient(**query: str) -> list[dict]:
    return json.loads(fetch("https://ambientcg.com/api/v2/full_json?" + urllib.parse.urlencode(query)))["foundAssets"]


def search(site: str, text: str, limit: int) -> list[dict]:
    words = text.lower().split()
    if site == "ambientcg":
        found = ambient(type="Material", q=text, limit=str(limit), include="dimensionsData,displayData")
        return [
            {"id": a["assetId"], "size_m": (a.get("dimensionX") or 0) / 100 or None, "tags": a["tags"][:8], "page": a["shortLink"]}
            for a in found
        ]
    rows = []
    for name, a in json.loads(fetch("https://api.polyhaven.com/assets?t=textures")).items():
        bag = " ".join([name, a["name"], *a["tags"], *a["categories"]]).lower()
        if all(w in bag for w in words):
            size = (a.get("dimensions") or [0])[0] / 1000
            rows.append((a.get("download_count", 0), {
                "id": name, "size_m": round(size, 3) or None, "tags": a["tags"][:8], "page": f"https://polyhaven.com/a/{name}",
            }))
    return [row for _, row in sorted(rows, key=lambda x: -x[0])[:limit]]


def get_polyhaven(name: str, res: str, out: Path) -> dict:
    info = json.loads(fetch(f"https://api.polyhaven.com/info/{name}"))
    files = json.loads(fetch(f"https://api.polyhaven.com/files/{name}"))
    maps = {}
    # arm packs occlusion, roughness and metallic in the order of ORM.
    wanted = [("base_color", "Diffuse"), ("normal", "nor_gl")]
    wanted += [("orm", "arm")] if "arm" in files else [("roughness", "Rough")]
    for key, label in wanted:
        if label not in files:
            continue
        if res not in files[label]:
            raise SystemExit(f"{name} has no {res}: {', '.join(sorted(files[label]))}")
        choice = files[label][res]
        item = choice.get("jpg") or choice["png"]
        data = fetch(item["url"])
        if hashlib.md5(data).hexdigest() != item["md5"]:
            raise SystemExit(f"Broken download: {item['url']}")
        target = out / Path(urllib.parse.urlsplit(item["url"]).path).name
        target.write_bytes(data)
        maps[key] = str(target)
    size = (info.get("dimensions") or [1000])[0] / 1000
    return {"textures": maps, "tile_size_m": round(size, 3), "source_url": f"https://polyhaven.com/a/{name}"}


def get_ambientcg(name: str, res: str, out: Path) -> dict:
    found = ambient(id=name, include="dimensionsData,displayData")
    if not found:
        raise SystemExit(f"ambientCG has no {name}.")
    name = found[0]["assetId"]
    query = urllib.parse.urlencode({"file": f"{name}_{res.upper()}-JPG.zip"})
    maps = {}
    with zipfile.ZipFile(io.BytesIO(fetch_ambient_zip(f"https://ambientcg.com/get?{query}"))) as pack:
        for key, label in (("base_color", "Color"), ("normal", "NormalGL"), ("roughness", "Roughness"), ("metallic", "Metalness")):
            member = next((m for m in pack.infolist() if m.filename.endswith(f"_{label}.jpg")), None)
            if member is None:
                continue
            if member.file_size > MAX_BYTES:
                raise SystemExit("The file is too large: ask for a smaller --res.")
            target = out / Path(member.filename).name
            target.write_bytes(pack.read(member))
            maps[key] = str(target)
    if not found[0].get("dimensionX"):
        print("The site does not give the real size: tile_size_m is a guess, check it in the render.", file=sys.stderr)
    return {
        "textures": maps,
        "tile_size_m": round((found[0].get("dimensionX") or 100) / 100, 3),
        "source_url": found[0]["shortLink"],
    }


def fetch_ambient_zip(url: str) -> bytes:
    data = fetch(url)
    if not data.startswith(b"PK"):
        raise SystemExit(f"{url} did not return a zip: the site may have changed. Download it by hand from the page.")
    return data


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    find = commands.add_parser("search")
    find.add_argument("site", choices=["polyhaven", "ambientcg"])
    find.add_argument("text")
    find.add_argument("--limit", type=int, default=10)
    get = commands.add_parser("get")
    get.add_argument("site", choices=["polyhaven", "ambientcg"])
    get.add_argument("id")
    get.add_argument("--res", default="1k", choices=["1k", "2k", "4k"])
    get.add_argument("--out", type=Path, default=Path("textures"))
    args = parser.parse_args()

    if args.command == "search":
        for row in search(args.site, args.text, args.limit):
            print(f"{row['id']}  {row['size_m'] or '?'} m  {', '.join(row['tags'])}  {row['page']}")
    else:
        if not re.fullmatch(r"[A-Za-z0-9_-]+", args.id):
            raise SystemExit(f"Invalid id: {args.id}")
        folder = args.out.resolve() / args.id
        folder.mkdir(parents=True, exist_ok=True)
        data = (get_polyhaven if args.site == "polyhaven" else get_ambientcg)(args.id, args.res, folder)
        data |= {"license_id": "CC0-1.0", "normal_convention": "opengl"}
        record = folder / f"{args.id}.json"
        record.write_text(json.dumps({"material_from_textures": data}, indent=2) + "\n", encoding="utf-8")
        print(json.dumps(data, indent=2))
        print(f"record: {record}", file=sys.stderr)
    if args.site == "polyhaven":
        print(CREDIT, file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
