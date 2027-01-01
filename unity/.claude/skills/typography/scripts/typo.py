# /// script
# requires-python = ">=3.9"
# dependencies = []
# ///
"""Fonts and type rules for websites and games. Standard library only.

  typo.py search  [--mood warm,elegant] [--use title|text|numbers|mono|pixel] [--mode site|game] [--seed 7] [--limit 8]
  typo.py pairs   --mode site|game [--mood warm] [--seed 7] [--limit 4]      title + text, different from each other
  typo.py show    FONT                                                      everything measured about one family
  typo.py compare "TITLE + TEXT [+ NUMBERS]" "TITLE + TEXT" ... --out DIR [--lang pt] [--download]    one page, side by side
  typo.py build   --title FONT --text FONT --mode site --out DIR [--mono FONT] [--ratio 1.2] [--lang pt] [--download]
  typo.py build   --title FONT --text FONT --mode game --platform pc,tv,deck,phone --out DIR [--numbers FONT] [--download]
  (--title, --text, --mono, --numbers and compare also take a file of yours: MyFont.ttf)
  typo.py check   FILE.ttf ... [--for site|game] [--chars "text the project uses"]
  typo.py contrast TEXT_HEX BACKGROUND_HEX --size 14 [--weight 400]
"""
import argparse, csv, html, io, json, math, random, re, sys, unicodedata, urllib.parse, urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import fontfile  # noqa: E402

DB = json.loads((HERE.parent / "data" / "fonts.json").read_text(encoding="utf-8"))
FONTS, FALLBACKS = DB["fonts"], DB["fallbacks"]
RAW = "https://raw.githubusercontent.com/google/fonts/main/"
USES = {"title": "h", "text": "t", "numbers": "u", "mono": "m", "pixel": "p"}
MOODS = sorted({m for f in FONTS for m in f["moods"]})
PT = {"calmo": "calm", "calma": "calm", "quente": "warm", "acolhedor": "warm", "divertido": "playful", "infantil": "playful", "elegante": "elegant", "antigo": "vintage", "classico": "vintage",
      "retro": "retro", "futurista": "futuristic", "neon": "futuristic", "tecnico": "technical", "serio": "serious", "neutro": "neutral", "forte": "bold", "energetico": "energetic", "terror": "horror",
      "sombrio": "worn", "gasto": "worn", "pos-apocaliptico": "worn", "bleak": "worn", "industrial": "industrial", "artesanal": "handmade", "cartoon": "playful", "fantasia": "medieval", "horror": "horror"}
# Smallest height from the top of "b" to the bottom of "p", in pixels of a 1080p screen. Xbox Accessibility Guideline 101
BODY_MIN = {"pc": 18, "tv": 26, "vr": 18}
PLATFORMS = ("pc", "tv", "deck", "phone", "vr")


def plain(s):
    return "".join(c for c in unicodedata.normalize("NFD", s.lower()) if not unicodedata.combining(c)).strip()


def own(path):
    """A font file of the user's, measured now, in the same shape as the list."""
    try:
        r = fontfile.inspect(path)
    except (OSError, ValueError) as e:
        sys.exit(f"{path}: {e}")
    if "span" not in r:
        sys.exit(f"{path}: only TrueType fonts (TTF) with Latin letters can be measured for a scale")
    w = r["axes"].get("wght")
    return {"name": r["family"], "path": str(path), "own": True, "license": open_license(r) or "see the font's contract", "copyright": r["copyright"] or "no copyright inside the file", "reserved": "reserved font name" in (r["copyright"] + r["license"]).lower(),
            "kind": "sans", "uses": "htu", "moods": [], "weights": w or [r["weight"] or 400], "variable": bool(w), "files": {}, "digits": "even" if r["even_digits"] else "tnum" if r["tnum"] else "uneven", **{k: r[k] for k in ("missing", "kb", "metrics", "avg", "zero", "x", "cap", "body", "span", "caps_only", "alike")}}


def find(name):
    if name.strip().lower().endswith((".ttf", ".otf", ".woff")):
        return own(name.strip())
    key = plain(name).replace(" ", "")
    hits = [f for f in FONTS if plain(f["name"]).replace(" ", "") == key] or [f for f in FONTS if key and key in plain(f["name"]).replace(" ", "")]
    if len(hits) == 1:
        return hits[0]
    if hits:
        sys.exit(f"'{name}' matches several: {', '.join(f['name'] for f in hits)}")
    sys.exit(f"'{name}' is not in the measured list. Use 'check' on its file, or 'search' for one that is.")


def moods_of(text):
    out = []
    for m in filter(None, map(plain, (text or "").split(","))):
        m = PT.get(m, m)
        if m not in MOODS:
            sys.exit(f"Unknown mood '{m}'. Use: {', '.join(MOODS)}")
        out.append(m)
    return out


def weights(f):
    return f"{f['weights'][0]}-{f['weights'][1]} variable" if f["variable"] else ", ".join(map(str, f["weights"]))


def near(f, want):
    """The closest weight the family has."""
    if f["variable"]:
        return max(f["weights"][0], min(f["weights"][1], want))
    return min(f["weights"], key=lambda w: (abs(w - want), -w))


def warnings(f, role="text"):
    w = []
    if f["missing"]:
        w.append(f"lacks {' '.join(f['missing'])}")
    if f["caps_only"] and role != "title":
        w.append("capitals only")
    if f["digits"] == "uneven" and role == "numbers":
        w.append("digits of different widths: numbers that change will jump")
    if role == "text" and "t" not in f["uses"]:
        w.append("not made for long text")
    if f["alike"] and role != "title":
        w.append("I and l look alike: not for codes or names people type")
    if f.get("note"):
        w.append(f["note"])
    return w


def line(f, role="text"):
    print(f"{f['name']}  [{', '.join(f['moods'])}]  {f['kind']}, weights {weights(f)}, {f['license']}{', reserved name' if f['reserved'] else ''}")
    for w in warnings(f, role):
        print(f"    note: {w}")


def pool(use, moods, seed):
    fs = [f for f in FONTS if USES[use] in f["uses"]]
    rnd = random.Random(seed)
    # Without this, the same few families win every time
    # A strong style nobody asked for spoils the match: a medieval font for "worn", a horror one for "industrial"
    strong = {"horror", "medieval", "pixel", "handmade", "playful"} - set(moods) if moods else set()
    score = {f["name"]: 3 * sum(m in f["moods"] for m in moods) - 2 * bool(strong & set(f["moods"])) - (1.5 if f.get("common") else 0) - (0.8 if f["missing"] else 0) + rnd.random() for f in fs}
    return sorted((f for f in fs if not moods or any(m in f["moods"] for m in moods)), key=lambda f: -score[f["name"]])


def cmd_search(a):
    fs = pool(a.use, moods_of(a.mood), a.seed)
    if a.mode == "game" and a.use == "numbers":
        fs = [f for f in fs if f["digits"] != "uneven"]
    if not fs and a.mood:
        print(f"no family for {a.use} has that mood. For {a.use} reading comes first, so these are plain ones that go with any title:")
        fs = [f for f in pool(a.use, [], a.seed) if {"neutral", "technical"} & set(f["moods"]) and "p" not in f["uses"] and (a.use != "numbers" or f["digits"] != "uneven")]
    print(f"{len(fs)} families; moods are this skill's own reading of the shapes, not the authors'")
    for f in fs[:a.limit]:
        line(f, a.use)


def cmd_pairs(a):
    moods, seen, out = moods_of(a.mood), set(), []
    rnd = random.Random(a.seed)
    texts = pool("text", [], a.seed)
    titles = pool("title", moods, a.seed)
    if not {"pixel", "retro"} & set(moods):
        titles = [f for f in titles if "p" not in f["uses"]]
    titles += [f for f in pool("text", moods, a.seed) if f not in titles]  # a text family also makes a quiet title
    for t in titles:
        if t["name"] in seen:
            continue

        def fit(x):
            shared = len(set(x["moods"]) & set(t["moods"]))
            same_look = x["kind"] == t["kind"] and "t" in t["uses"] + ("t" if "neutral" in t["moods"] else "")  # a decorated title already looks different
            twins = same_look and shared > 1  # almost the same font twice looks like a mistake
            return shared - 4 * twins + ("neutral" in x["moods"]) * 1.2 - same_look * (0.6 if shared else 1.2) - (0.8 if x.get("common") else 0) - (3 if "p" in x["uses"] and "p" not in t["uses"] else 0) + rnd.random() * 0.8
        options = [x for x in texts if x["name"] not in seen and x["name"] != t["name"] and not x["missing"]]
        if a.mode == "game":
            options = [x for x in options if x["digits"] != "uneven"]
        b = max(options, key=fit)
        seen |= {b["name"], t["name"]}
        out.append((t, b))
        if len(out) == a.limit:
            break
    print("Starting points, not rules: pairing is taste. Look at them with 'compare' before choosing.\n")
    for t, b in out:
        why = "different structure" if t["kind"] != b["kind"] or not {"t", "u"} & set(t["uses"]) else "same family of shapes, so tell them apart by size and weight"
        print(f"{t['name']} + {b['name']}  ({why})")
        for f, r in ((t, "title"), (b, "text")):
            print(f"    {r}: [{', '.join(f['moods'])}]" + "".join(f"\n      note: {w}" for w in warnings(f, r)))
    print("\ncompare " + " ".join(f'"{t["name"]} + {b["name"]}"' for t, b in out))


def cmd_show(a):
    f = find(a.font)
    line(f)
    print(f"  uses: {', '.join(k for k, v in USES.items() if v in f['uses'])}")
    print(f"  digits: { {'even': 'same width already', 'tnum': 'same width with tabular figures (tnum)', 'uneven': 'different widths, no fix inside the font'}[f['digits']]}")
    print(f"  lowercase height: {f['x']:.2f} of the font size ({'small: set it larger' if f['x'] < .46 else 'large' if f['x'] > .53 else 'usual'})")
    print(f"  line height so that Á and Ç never touch: {f.get('span', f['body']):.2f}")
    if "grid" in f:
        print(f"  pixel grid: {'use ' + str(f['grid']) + ' px and whole multiples' if f['grid'] else 'not measured: look for the native size on the font page'}")
    print(f"  file: {f['kb']} KB  {RAW}{urllib.parse.quote(f['path'])}\n  {f['copyright']}")


# ---------- files ----------
def write(out, name, text):
    (out / name).write_text(text, encoding="utf-8")
    print("wrote", out / name)


def slug(f):
    return f["name"].replace(" ", "")


def files(f):
    """[(css weight, address inside google/fonts, name without extension)]. One for a variable family, one for each weight otherwise."""
    if f.get("own"):
        return [(" ".join(map(str, f["weights"])) if f["variable"] else str(f["weights"][0]), f["path"], slug(f))]
    folder, file = f["path"].rsplit("/", 1)
    if f["variable"]:
        return [(f"{f['weights'][0]} {f['weights'][1]}", f["path"], slug(f))]
    return [(w, f"{folder}/{x}", slug(f) + ("" if w == "400" else "-" + w)) for w, x in (f["files"] or {str(f["weights"][0]): file}).items()]


def get(url, to):
    if not to.exists():
        with urllib.request.urlopen(url, timeout=60) as r:
            to.write_bytes(r.read())


def download(fs, out):
    d = out / "fonts"
    d.mkdir(parents=True, exist_ok=True)
    ok = []
    for f in {x["name"]: x for x in fs}.values():
        if f.get("own"):
            (d / f"{slug(f)}.ttf").write_bytes(Path(f["path"]).read_bytes())
            ok.append(f["name"])
            continue
        folder = f["path"].rsplit("/", 1)[0]
        lic = {"OFL-1.1": "OFL.txt", "Apache-2.0": "LICENSE.txt", "UFL-1.0": "UFL.txt"}[f["license"]]
        try:
            for _, path, name in files(f):
                get(RAW + urllib.parse.quote(path), d / f"{name}.ttf")
            get(RAW + folder + "/" + lic, d / f"{slug(f)}-{lic}")
            ok.append(f["name"])
        except OSError as e:
            print(f"could not download {f['name']} ({e}). Address: {RAW}{urllib.parse.quote(f['path'])}")
    if ok:
        print(f"downloaded to {d}: {', '.join(ok)}, each with its license")
    print("note: only upright files come. For true italics, see the same folder of google/fonts")


def faces(fs, prefix="fonts/", ext="ttf"):
    out = ""
    for f in {x["name"]: x for x in fs}.values():
        for w, path, name in files(f):
            src = f"url('{prefix}{name}.{ext}') format('{'woff2' if ext == 'woff2' else 'truetype'}')"
            if ext == "ttf" and not f.get("own"):
                src += f", url('{RAW}{urllib.parse.quote(path)}') format('truetype')"
            out += f"@font-face {{\n  font-family: '{f['name']}';\n  src: {src};\n  font-weight: {w};\n  font-display: swap;\n}}\n"
    return out


def fallback(f):
    """A system font stretched to take the same room, so the page does not jump when the real one arrives."""
    base = {"serif": "Times New Roman", "mono": "Courier New"}.get(f["kind"], "Arial")
    k = f["avg"] / FALLBACKS[base]["avg"]
    up, down, gap = f["metrics"]
    pc = lambda v: f"{100 * v:.1f}%"
    return (f"@font-face {{\n  font-family: '{f['name']} Fallback';\n  src: local('{base}');\n  size-adjust: {pc(k)};\n"
            f"  ascent-override: {pc(up / k)};\n  descent-override: {pc(-down / k)};\n  line-gap-override: {pc(gap / k)};\n}}\n")


def stack(f):
    return f"'{f['name']}', '{f['name']} Fallback', " + {"serif": "serif", "mono": "monospace"}.get(f["kind"], "sans-serif")


SAMPLE = {
    "pt": dict(title="Ação às três da manhã", text="O coração não tem pressa. À noite, a avó contou que o pão, a maçã e o café já estavam prontos, porém ninguém apareceu. São histórias assim que ficam.", button="Começar", small="Última atualização: 30/12, 14:05", num="Sucata 1.250   Onda 07   R$ 1.189,90", accents="ÁÂÃÀ ÉÊ Í ÓÔÕ ÚÜ Ç  não são às  “aspas” – — …  1ª 2º", alike="Il1 O0 rn m", sub="— Não temos água.\nEles vêm ao amanhecer."),
    "en": dict(title="Action before the morning", text="The heart is in no hurry. That night, grandmother said the bread, the apple and the coffee were ready, but nobody came. Those are the stories that stay.", button="Start", small="Last update: 30 Dec, 14:05", num="Scrap 1,250   Wave 07   $1,189.90", accents="ÁÂÃÀ ÉÊ Í ÓÔÕ ÚÜ Ç  não são às  “quotes” – — …", alike="Il1 O0 rn m", sub="— We have no water.\nThey come at dawn."),
}


def cmd_compare(a):
    pairs = []
    for p in a.pairs:
        parts = [find(x) for x in p.split("+") if x.strip()]
        if not 1 <= len(parts) <= 3:
            sys.exit(f"'{p}': write TITLE + TEXT, or TITLE + TEXT + NUMBERS")
        pairs.append((parts[0], parts[min(1, len(parts) - 1)], parts[-1]))
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    if a.download:
        download([f for p in pairs for f in p], out)
    s, cards = {k: html.escape(v) for k, v in SAMPLE[a.lang].items()}, ""
    for n, (t, b, k) in enumerate(pairs, 1):
        tw, notes = near(t, 700), warnings(t, "title") + warnings(b, "text") + (warnings(k, "numbers") if k is not b else [])
        bw = near(b, 600)
        cards += f"""<section><header>{n}. {' + '.join(dict.fromkeys(f['name'] for f in (t, b, k)))}</header>
<h2 style="font:{tw} 40px/{max(1.1, t.get('span', 1.1)):.2f} {stack(t)}">{s['title']}</h2>
<div style="font-family:{stack(b)}"><p>{s['text']}</p><p><b style="font-weight:{bw}">{s['button']}</b> <small>{s['small']}</small></p>
<p class="n" style="font-family:{stack(k)}">{s['num']}</p><p class="k">{s['accents']}<br>{s['alike']}</p></div>{''.join(f'<footer>{html.escape(w)}</footer>' for w in dict.fromkeys(notes))}</section>"""
    page = f"""<!doctype html><html lang="{'pt-BR' if a.lang == 'pt' else 'en'}"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>Fonts</title><style>
{faces([f for p in pairs for f in p])}
body{{margin:0;padding:24px;background:#f3f2ee;color:#1d1f22;display:grid;gap:20px;grid-template-columns:repeat(auto-fit,minmax(min(100%,420px),1fr))}}
section{{background:#fff;padding:24px;border-radius:8px}}header,footer{{font:13px/1.4 system-ui,sans-serif;color:#5b6067}}footer{{margin-top:6px;color:#8a4b00}}
h2{{margin:14px 0}}p{{font-size:17px;line-height:1.5;margin:0 0 14px}}b{{display:inline-block;background:#1d1f22;color:#fff;padding:10px 18px;border-radius:6px;font-size:16px;margin-right:12px}}
small{{font-size:14px}}.n{{font-variant-numeric:tabular-nums;font-size:20px;white-space:pre-wrap}}.k{{color:#444;font-size:16px}}</style>{cards}</html>"""
    write(out, "compare.html", page)
    if not a.download:
        print("The page takes the fonts from GitHub. Without internet, or in a sandbox, add --download.")


def fluid(lo, hi, wmin=360, wmax=1280):
    """clamp() that grows with the page. The rem part keeps it answering to zoom."""
    m = (hi - lo) / (wmax - wmin)
    return f"clamp({lo / 16:.4g}rem, {(lo - m * wmin) / 16:.4g}rem + {100 * m:.3g}vw, {hi / 16:.4g}rem)" if hi - lo > 0.4 else f"{lo / 16:.4g}rem"


def licenses(fs):
    fs = list({f["name"]: f for f in fs}.values())
    t = "# Fonts used\n\nShip this list and the full license text of each font with the project (credits screen, or a licenses page).\n"
    for f in fs:
        t += f"\n## {f['name']}\n\n- {f['copyright']}\n- License: {f['license']}\n" + ("" if f.get("own") else f"- Source: https://github.com/google/fonts/tree/main/{f['path'].rsplit('/', 1)[0]}\n")
        if f["reserved"]:
            t += "- Reserved name: a cut-down or changed copy cannot keep this font's name. Use the whole file, or rename the copy.\n"
    return t


def build_site(a, t, b, m):
    out, fs = Path(a.out), [t, b] + ([m] if m else [])
    base = min(20, max(16, round(16 * 0.5 / b["x"]))) if b["x"] < 0.47 else 16
    r_small, r_big = a.ratio - 0.05, a.ratio
    names, sizes = ("caption", "body", "lead", "h3", "h2", "h1", "display"), []
    for i, n in enumerate(names, -1):
        lo, hi = base * r_small ** i, (base + 1) * r_big ** i
        sizes.append((n, max(12, lo), max(13, hi)))
    tight = max(1.1, t.get("span", 1.15))
    lh = {"caption": 1.45, "body": 1.5, "lead": 1.45}
    tw, bw = near(t, 700), near(b, 400)
    strong = near(b, 700)
    ch = round(66 * b["avg"] / b["zero"])
    v = {"font-title": stack(t), "font-text": stack(b)}
    if m:
        v["font-mono"] = stack(m)
    css = faces(fs, "/fonts/", "woff2") + "".join(fallback(f) for f in {x["name"]: x for x in fs}.values())
    css += "\n:root {\n" + "".join(f"  --{k}: {x};\n" for k, x in v.items())
    css += "".join(f"  --text-{n}: {fluid(lo, hi)};\n  --leading-{n}: {lh.get(n, round(tight, 2))};\n" for n, lo, hi in sizes)
    # In the base layer, so that Tailwind classes and the site's own rules win over these
    css += f"""  --weight-title: {tw};
  --weight-text: {bw};
  --weight-strong: {strong};
  --measure: {ch}ch; /* about 66 letters of this font; keep it under 80 */
}}

@layer base {{
body {{ font-family: var(--font-text); font-size: var(--text-body); line-height: var(--leading-body); font-weight: var(--weight-text); }}
p, li {{ max-width: var(--measure); text-wrap: pretty; }}
b, strong {{ font-weight: var(--weight-strong); }}
h1, h2, h3 {{ font-family: var(--font-title); font-weight: var(--weight-title); text-wrap: balance; }}
h1 {{ font-size: var(--text-h1); line-height: var(--leading-h1); }}
h2 {{ font-size: var(--text-h2); line-height: var(--leading-h2); }}
h3 {{ font-size: var(--text-h3); line-height: var(--leading-h3); }}
input, select, textarea, button {{ font: inherit; font-size: max(16px, 1em); }} /* under 16px, Safari on the iPhone zooms in */
table, .numbers {{ font-variant-numeric: tabular-nums; }}
}}
"""
    write(out, "typography.css", css)
    tail = "/* Tailwind v4. In the main CSS file, in this order:\n   @import \"tailwindcss\";\n   @import \"./typography.css\";\n   @import \"./tailwind-type.css\"; */\n@theme {\n" + "".join(f"  --{k}: {x};\n" for k, x in v.items())
    tail += "".join(f"  --text-{n}: {fluid(lo, hi)};\n  --text-{n}--line-height: {lh.get(n, round(tight, 2))};\n" for n, lo, hi in sizes)
    write(out, "tailwind-type.css", tail + f"  --font-weight-title: {tw};\n  --font-weight-strong: {strong};\n}}\n")
    cmds = "#!/bin/sh\n# Turns each TTF into WOFF2, in the woff2 folder. Copy its files to the folder the site serves as /fonts. Needs uv.\nset -e\ncd \"$(dirname \"$0\")\"\nmkdir -p woff2\n"
    for f in {x["name"]: x for x in fs}.values():
        if f["reserved"]:
            cmds += f"\n# {f['name']} has a reserved name: compress the whole file, do not cut characters out\n" + "".join(f"uvx --from 'fonttools[woff]' fonttools ttLib.woff2 compress -o woff2/{name}.woff2 fonts/{name}.ttf\n" for _, _, name in files(f))
        else:
            cmds += f"\n# {f['name']}: keeps Portuguese and the rest of western Europe, drops the other scripts\n" + "".join(f"uvx --from 'fonttools[woff]' pyftsubset fonts/{name}.ttf --unicodes='{UNICODES}' --layout-features='*' --flavor=woff2 --output-file=woff2/{name}.woff2\n" for _, _, name in files(f))
    write(out, "woff2.sh", cmds)
    s = {k: html.escape(x) for k, x in SAMPLE[a.lang].items()}
    rows = "".join(f'<div><code>{n} {lo:.0f}–{hi:.0f}px</code><span style="font-family:var(--font-{"title" if n in ("h3", "h2", "h1", "display") else "text"});font-weight:var(--weight-{"title" if n in ("h3", "h2", "h1", "display") else "text"});font-size:var(--text-{n});line-height:var(--leading-{n})">{s["title"]}</span></div>' for n, lo, hi in reversed(sizes))
    local = css.split(":root", 1)[1]
    write(out, "preview.html", f"""<!doctype html><html lang="{'pt-BR' if a.lang == 'pt' else 'en'}"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>{t['name']} + {b['name']}</title><style>
{faces(fs)}{''.join(fallback(f) for f in fs)}:root{local}
body{{margin:0 auto;max-width:900px;padding:24px;background:#fff;color:#1d1f22}}code{{display:block;font:12px system-ui;color:#5b6067;margin-top:18px}}hr{{border:0;border-top:1px solid #ddd;margin:28px 0}}
</style><h1>{t['name']} + {b['name']}</h1>{rows}<hr><h2>{s['title']}</h2><p>{s['text']} {s['text']}</p><p><strong>{s['button']}</strong> · {s['num']}</p><p>{s['accents']}<br>{s['alike']}</p></html>""")
    print(f"body {base}px, titles at {tw}, line height of titles {tight:.2f}" + (" (raised so that Á and Ç do not touch the line above)" if tight > 1.1 else ""))
    return {"sizes": {n: [round(lo, 1), round(hi, 1)] for n, lo, hi in sizes}, "measure": f"{ch}ch"}


UNICODES = "U+0020-007E,U+00A0-00FF,U+0131,U+0152-0153,U+02C6,U+02DA,U+02DC,U+2013-2014,U+2018-201A,U+201C-201E,U+2022,U+2026,U+2030,U+2039-203A,U+20AC,U+2122,U+2212"


def snap(f, px):
    """Pixel fonts only look right at whole multiples of their grid."""
    return math.ceil(px / f["grid"]) * f["grid"] if f.get("grid") else math.ceil(px)


def build_game(a, t, b, nums):
    out = Path(a.out)
    plats = [p.strip() for p in a.platform.split(",") if p.strip()]
    if set(plats) - set(PLATFORMS) or not plats:
        sys.exit(f"--platform: use {', '.join(PLATFORMS)}, separated by commas")
    big = [p for p in plats if p in BODY_MIN]
    floor = max((BODY_MIN[p] for p in big), default=18) / b["body"]
    if "deck" in plats:  # 9 px is the least that passes, at 1280x800. Read strictly: the height of a lowercase letter.
        floor = max(floor, 9 / b["x"] * 1920 / 1280)  # 1280/1920 is the smaller factor: right whether the interface follows width or height
    small = snap(b, floor)
    rows = [("Small", b, small, 400, "smallest text allowed: labels, hints"), ("Body", b, snap(b, small * 1.2), 400, "descriptions, menus, dialogue"),
            ("Subtitle", b, snap(b, max(small * 1.2, 46)), 500, "speech and captions; up to 40 letters a line, 2 lines"), ("Numbers", nums, snap(nums, max(floor * b["body"] / nums["body"], small) * 1.25), 600, "health, ammo, money, timers"),
            ("Heading", t, snap(t, small * 1.8), 700, "menu and panel titles"), ("Title", t, snap(t, small * 3.2), 700, "screen titles, victory, defeat")]
    def file(f, w):
        w = near(f, w)
        return slug(f) + ("" if str(w) == "400" else f"-{w}") + ".ttf"
    data = [dict(role=r, _f=f, font=f["name"], file=file(f, w), px=px, weight=near(f, w), line=round(max(1.15 if f is t else 1.5 if r == "Body" else 1.3, f.get("span", 1.2)), 2), use=u) for r, f, px, w, u in rows]
    buf = io.StringIO()
    c = csv.writer(buf, lineterminator="\n")
    c.writerow(["---", "Font", "File", "SizePx1080", "Weight", "LineHeight", "Use"])
    c.writerows([d["role"], d["font"], d["file"], d["px"], d["weight"], d["line"], d["use"]] for d in data)
    write(out, "type_scale.csv", buf.getvalue())
    write(out, "TypeScale.cs", "// Pixels on a 1920x1080 reference screen. Set the canvas or panel to scale from that size.\npublic static class TypeScale\n{\n" + "".join(f"    public const float {d['role']} = {d['px']}f; // {d['file']}, line height {d['line']}: {d['use']}\n" for d in data) + "}\n")
    by_name = {f["name"]: f for _, f, _, _, _ in rows}
    cut = sorted({(f["name"], near(f, w)) for _, f, _, w, _ in rows if f["variable"]})
    if cut:
        sh = "#!/bin/sh\n# Engines tend to read only the default weight of a variable font. This cuts one fixed file for each weight in use. Needs uv.\nset -e\ncd \"$(dirname \"$0\")/fonts\"\n"
        for name, w in cut:
            f = by_name[name]
            if f["reserved"]:
                sh += f"\n# {name} has a reserved name: rename the font inside the new file before shipping it\n"
            pins = " ".join([f"wght={w}"])
            sh += f"uvx --from fonttools fonttools varLib.instancer {slug(f)}.ttf {pins} --update-name-table -o cut-{file(f, w)} || uvx --from fonttools fonttools varLib.instancer {slug(f)}.ttf {pins} -o cut-{file(f, w)}\n"
        sh += "for f in cut-*.ttf; do mv \"$f\" \"${f#cut-}\"; done\n"
        write(out, "static-weights.sh", sh)
        print("run static-weights.sh: " + ", ".join(f"{n} {w}" for n, w in cut) + " come from variable files")
    write(out, "unity-characters.txt", UNICODES.replace("U+", ""))
    s = {k: html.escape(x) for k, x in SAMPLE[a.lang].items()}
    show = {"Small": s["small"], "Body": s["text"], "Subtitle": s["sub"].replace("\n", "<br>"), "Numbers": s["num"], "Heading": s["title"], "Title": s["title"]}
    by = {d["role"]: d for d in data}
    def el(role, extra=""):
        d = by[role]
        return f'<div style="font:{d["weight"]} {d["px"]}px/{d["line"]} {stack(d["_f"])};{extra}">{show[role]}</div>'
    write(out, "preview.html", f"""<!doctype html><html lang="{'pt-BR' if a.lang == 'pt' else 'en'}"><meta charset="utf-8"><title>{t['name']} + {b['name']}</title><style>
{faces([t, b, nums])}body{{margin:0;background:#000}}.s{{position:relative;width:1920px;height:1080px;overflow:hidden;color:#fff;background:linear-gradient(#5f7f96 0 38%,#c9a878 38% 52%,#7a5f49 52%)}}.s>*{{position:absolute}}
.p{{background:#101418d9;padding:24px 32px;border-radius:8px}}</style><div class="s"><div style="left:60px;top:50px">{el('Title', 'text-shadow:0 0 6px #000,0 3px 0 #000')}</div>
<div class="p" style="right:60px;top:50px">{el('Numbers', 'font-variant-numeric:tabular-nums;white-space:pre')}</div>
<div class="p" style="left:60px;top:330px;width:760px">{el('Heading')}<br>{el('Body')}<br>{el('Small')}</div>
<div class="p" style="left:50%;bottom:60px;transform:translateX(-50%);text-align:center">{el('Subtitle')}</div></div></html>""")
    for d in data:
        print(f"{d['role']:<9}{d['px']:>4} px  {d['font']} {d['weight']}  {d['use']}")
    print("sizes are for a 1920x1080 reference; at 4K they double")
    if "deck" in plats:
        print(f"Steam Deck: Small gives lowercase letters {small * b['x'] * 1280 / 1920:.1f} px tall (9 is the least that passes, 12 is advised)")
    if "phone" in plats:
        print("phone: a screen this small needs its own layout. At least 11 pt on iPhone (17 is the default); do not only shrink the PC screen")
    if nums["digits"] != "even":
        print(f"{nums['name']}: " + ("turn on tabular figures (tnum) for numbers that change" if nums["digits"] == "tnum" else "digits have different widths, so changing numbers will jump. Choose another with 'search --use numbers --mode game'"))
    for f in (t, b, nums):
        if "p" in f["uses"] and not f.get("grid"):
            print(f"{f['name']}: pixel font with a native size this skill did not measure. Find it on the font page and use whole multiples")
    print("let the player raise all text up to 200%")
    return {"reference": [1920, 1080], "platforms": plats, "roles": [{k: v for k, v in d.items() if k != "_f"} for d in data]}


def cmd_build(a):
    t, b = find(a.title), find(a.text)
    extra = find(a.mono) if a.mono else None
    nums = find(a.numbers) if a.numbers else b
    if not 1.1 <= a.ratio <= 1.5:
        sys.exit("--ratio: between 1.1 and 1.5")
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    fs = [t, b] + ([extra] if extra else []) + ([nums] if a.mode == "game" else [])
    if a.download:
        download(fs, out)
    info = build_site(a, t, b, extra) if a.mode == "site" else build_game(a, t, b, nums)
    write(out, "FONTS.md", licenses(fs))
    write(out, "typography.json", json.dumps({"mode": a.mode, "title": t["name"], "text": b["name"], **({"numbers": nums["name"]} if a.mode == "game" else {}), **info}, ensure_ascii=False, indent=1) + "\n")
    for f, r in ((t, "title"), (b, "text")):
        for w in warnings(f, r):
            print(f"note, {f['name']}: {w}")


def open_license(r):
    s = " ".join((r["license"], r["license_url"], r["copyright"])).lower()
    for key, name in (("open font license", "OFL"), ("openfontlicense", "OFL"), ("scripts.sil.org/ofl", "OFL"), ("apache", "Apache 2.0"), ("ubuntu font", "Ubuntu Font License"), ("licensed under the ubuntu", "Ubuntu Font License"), ("creativecommons.org/publicdomain/zero", "CC0")):
        if key in s:
            return name


def cmd_check(a):
    bad = False
    for p in a.files:
        print(f"\n{p}")
        try:
            r = fontfile.inspect(p, a.chars or "")
        except (OSError, ValueError) as e:
            print(f"  FAIL  {e}")
            bad = True
            continue
        out = []
        acc = [c for c in r["missing"] if c in fontfile.ACCENTS]
        other = [c for c in r["missing"] if c not in fontfile.ACCENTS]
        out.append(("FAIL", f"no {' '.join(acc)}: Portuguese will break") if acc else ("ok", "has every Portuguese accent. Still look at it drawn: in a few fonts ã looks like à"))
        if other:
            out.append(("FAIL" if set(other) & set(a.chars or "") else "note", f"no {' '.join(other)}"))
        lic = open_license(r)
        if lic:
            out.append(("ok", f"license inside the file: {lic}. Free in sites and sold games; ship the copyright and the license text"))
            if "reserved font name" in (r["copyright"] + r["license"]).lower():
                out.append(("note", "reserved name: a cut-down or changed copy must be renamed"))
        else:
            out.append(("ASK", f"no open license found inside the file. Before publishing, find the contract and read whether it covers {'a website' if a.target == 'site' else 'a game sold in stores' if a.target == 'game' else 'this use'}: a desktop license usually does not. The file says: {(r['license'] or r['copyright'] or 'nothing')[:120]}"))
        kind = r["embedding"] & 0xF
        if kind & 2:
            out.append(("FAIL", "the file is marked as not embeddable"))
        elif kind & 4 or kind & 8:
            out.append(("note", "the file is marked for embedding in documents, which is less than a game or site needs. The contract decides"))
        out.append(("ok", "digits have the same width") if r["even_digits"] else ("note", "digits get the same width only with tabular figures (tnum) on") if r["tnum"] else ("note", "digits have different widths: bad for numbers that change"))
        if r["alike"]:
            out.append(("note", "I and l look alike: not for codes or names people type"))
        if r.get("caps_only"):
            out.append(("note", "capitals only: titles and short labels"))
        if r.get("x"):
            out.append(("note", f"lowercase height {r['x']:.2f} of the size" + (": small, set it larger" if r["x"] < .46 else "")))
        if r.get("body") and a.target == "game":
            out.append(("note", f"least size on a 1080p screen: {math.ceil(18 / r['body'])} px on PC, {math.ceil(26 / r['body'])} px on TV"))
        if a.target == "site" and r["kb"] > 150:
            out.append(("note", f"{r['kb']} KB: turn it into WOFF2 and, if the license allows, keep only the characters in use"))
        print(f"  {r['family']}, weight {r['weight']}" + (f", variable {r['axes']}" if r["axes"] else ""))
        for k, m in out:
            bad |= k == "FAIL"
            print(f"  {k:<5} {m}")
    sys.exit(1 if bad else 0)


def cmd_contrast(a):
    lum = []
    for h in (a.text, a.background):
        m = re.fullmatch(r"#?([0-9a-fA-F]{6})", h.strip())
        if not m:
            sys.exit(f"'{h}' is not a color like #1d1f22")
        c = [int(m[1][i:i + 2], 16) / 255 for i in (0, 2, 4)]
        c = [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c]
        lum.append(0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2])
    ratio = (max(lum) + 0.05) / (min(lum) + 0.05)
    large = a.size >= 24 or (a.size >= 18.66 and a.weight >= 700)
    need = 3 if large else 4.5
    print(f"{int(ratio * 100) / 100:.2f}:1, needs {need}:1 ({'large' if large else 'normal'} text, WCAG AA): {'pass' if ratio >= need else 'FAIL'}")
    if ratio >= need and ratio < 7 and (a.weight < 400 or a.size < 14):
        print("note: thin or small letters look weaker than the number says. Aim for 7:1, or raise size or weight (rule of thumb of this skill)")
    sys.exit(0 if ratio >= need else 1)


def main():
    for s in (sys.stdout, sys.stderr):
        s.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("search"); s.add_argument("--mood"); s.add_argument("--use", choices=USES, default="title")
    s.add_argument("--mode", choices=("site", "game"), default="site"); s.add_argument("--seed", type=int, default=1); s.add_argument("--limit", type=int, default=8)
    s = sub.add_parser("pairs"); s.add_argument("--mood"); s.add_argument("--mode", choices=("site", "game"), required=True)
    s.add_argument("--seed", type=int, default=1); s.add_argument("--limit", type=int, default=4)
    s = sub.add_parser("show"); s.add_argument("font")
    s = sub.add_parser("compare"); s.add_argument("pairs", nargs="+"); s.add_argument("--out", required=True)
    s.add_argument("--lang", choices=("pt", "en"), default="pt"); s.add_argument("--download", action="store_true")
    s = sub.add_parser("build"); s.add_argument("--title", required=True); s.add_argument("--text", required=True); s.add_argument("--mono"); s.add_argument("--numbers")
    s.add_argument("--mode", choices=("site", "game"), required=True); s.add_argument("--platform", default="pc"); s.add_argument("--ratio", type=float, default=1.25)
    s.add_argument("--out", required=True); s.add_argument("--lang", choices=("pt", "en"), default="pt"); s.add_argument("--download", action="store_true")
    s = sub.add_parser("check"); s.add_argument("files", nargs="+"); s.add_argument("--for", dest="target", choices=("site", "game")); s.add_argument("--chars")
    s = sub.add_parser("contrast"); s.add_argument("text"); s.add_argument("background"); s.add_argument("--size", type=float, required=True); s.add_argument("--weight", type=int, default=400)
    a = p.parse_args()
    globals()["cmd_" + a.cmd](a)


if __name__ == "__main__":
    main()
