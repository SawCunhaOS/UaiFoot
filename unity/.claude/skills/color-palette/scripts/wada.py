# /// script
# requires-python = ">=3.9"
# dependencies = []
# ///
"""Sanzo Wada palettes for games and websites. Standard library only.

  wada.py search  --mode game|site [--color HEX|NAME] [--mood calm,warm] [--size 3] [--tone print|vivid]
                  [--readable] [--seed 7] [--limit 8] [--volume 1|2] [--month 6 | --season summer | --theme kimono]
  wada.py show    N          (N is 1 to 348 for volume 1, v2-1 to v2-233 for volume 2)
  wada.py build   N --mode game --out DIR [--scene dark|light] [--light noon|golden|overcast|night|neon] [--roles 4,3,1,2]
  wada.py build   N --mode site --out DIR [--brand HEX]
  wada.py catalog --volume 2 --out FILE.html [--lang pt]
  wada.py material HEX ... [--light noon]        shadow of the same color on skin, metal, cloth, stone and plant
  wada.py area    SHOT.png --palette DIR/palette.json   share of the screen each role takes
  wada.py vision  SHOT.png (--palette DIR/palette.json | --at danger=450,120 --at pickup=300,260 ...) [--out DIR]
  wada.py check   HEX HEX ... [--labels player,danger,...]
"""
import argparse, functools, html, itertools, json, math, random, re, struct, sys, unicodedata, zlib
from pathlib import Path

DATA = Path(__file__).resolve().parent.parent / "data" / "wada.json"

# ---------- color math ----------
def parse_hex(s):
    m = re.fullmatch(r"#?([0-9a-fA-F]{6}|[0-9a-fA-F]{3})", s.strip())
    if not m:
        return None
    h = m[1]
    if len(h) == 3:
        h = "".join(c * 2 for c in h)
    return "#" + h.lower()

def to_lin(h):
    out = []
    for i in (1, 3, 5):
        c = int(h[i:i + 2], 16) / 255
        out.append(c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4)
    return out

def from_lin(rgb):
    s = "#"
    for c in rgb:
        c = min(1, max(0, c))
        c = 12.92 * c if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055
        s += f"{round(c * 255):02x}"
    return s

def lin_to_oklab(rgb):
    r, g, b = rgb
    l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
    m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
    s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
    l, m, s = (math.copysign(abs(x) ** (1 / 3), x) for x in (l, m, s))
    return (0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
            1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
            0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s)

def lch(h):
    L, a, b = lin_to_oklab(to_lin(h))
    return L, math.hypot(a, b), math.degrees(math.atan2(b, a)) % 360

def from_lch(L, C, H):
    """OKLCH to hex; lowers chroma until the color fits in sRGB."""
    L = min(1, max(0, L))
    while True:
        a, b = C * math.cos(math.radians(H)), C * math.sin(math.radians(H))
        l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3
        m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3
        s = (L - 0.0894841775 * a - 1.2914855480 * b) ** 3
        rgb = (4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
               -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
               -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s)
        if C <= 0.002 or all(-0.0005 <= c <= 1.0005 for c in rgb):
            return from_lin(rgb)
        C *= 0.96

def contrast(a, b):
    ya, yb = (sum(w * c for w, c in zip((0.2126, 0.7152, 0.0722), to_lin(x))) for x in (a, b))
    return (max(ya, yb) + 0.05) / (min(ya, yb) + 0.05)

# Machado et al. 2009, severity 1.0, applied in linear RGB
CVD = {
    "protan": ((0.152286, 1.052583, -0.204868), (0.114503, 0.786281, 0.099216), (-0.003882, -0.048116, 1.051998)),
    "deutan": ((0.367322, 0.860646, -0.227968), (0.280085, 0.672501, 0.047413), (-0.011820, 0.042940, 0.968881)),
    "tritan": ((1.255528, -0.076749, -0.178779), (-0.078411, 0.930809, 0.147602), (0.004733, 0.691367, 0.303900)),
}
VIEWS = ("normal", "protan", "deutan", "tritan")

def simulate(h, view):
    if view == "normal":
        return h
    if view == "gray":
        y = sum(w * c for w, c in zip((0.2126, 0.7152, 0.0722), to_lin(h)))
        return from_lin((y, y, y))
    rgb = to_lin(h)
    return from_lin([sum(k * c for k, c in zip(row, rgb)) for row in CVD[view]])

_cache = {}
def dist(a, b, view="normal"):
    """OKLab distance x100. Rule of thumb used here: <12 weak, 12-20 fair, >20 strong."""
    pts = []
    for h in (a, b):
        if (h, view) not in _cache:
            _cache[h, view] = lin_to_oklab(to_lin(simulate(h, view)))
        pts.append(_cache[h, view])
    return 100 * math.dist(*pts)

@functools.lru_cache(maxsize=None)
def worst(a, b, gray=False):
    """gray=True also demands light/dark difference: an actor must pop from the scene with no color at all."""
    d, v = min((dist(a, b, v), v) for v in VIEWS + (("gray",) if gray else ()))
    if gray:
        # OKLab overrates differences near black, so low contrast against the scene caps the grade
        c = contrast(a, b)
        cap = 11 if c < 2 else 19 if c < 2.5 else 999
        if cap < d:
            return cap, "low contrast"
    return d, v

def grade(d):
    return "weak" if d < 12 else "fair" if d < 20 else "strong"

def reach(h, bg, target, gap=0):
    """Move lightness away from bg, keeping hue, until the contrast target (and tone gap) is met."""
    done = lambda c: contrast(c, bg) >= target and (not gap or tone_gap(c, bg) >= gap)
    if done(h):
        return h
    L, C, H = lch(h)
    step = -0.01 if lch(bg)[0] > 0.6 else 0.01
    while 0 < L < 1:
        L += step
        c = from_lch(L, C, H)
        if done(c):
            return c
    return "#000000" if step < 0 else "#ffffff"

# ---------- light ----------
# key and ambient as (lightness, chroma, hue, strength). Ambient is what fills the shadows.
# Warm key with cool ambient is what daylight does; night and neon are stylized choices.
LIGHTS = {
    "noon":     {"key": (0.97, 0.030, 90, 1.00), "ambient": (0.80, 0.060, 255, 0.45), "exposure": 1.00, "shift": 0.10},
    "golden":   {"key": (0.87, 0.110, 70, 1.00), "ambient": (0.62, 0.090, 280, 0.45), "exposure": 1.00, "shift": 0.14},
    "overcast": {"key": (0.95, 0.010, 240, 0.60), "ambient": (0.90, 0.015, 240, 0.60), "exposure": 0.95, "shift": 0.04},
    "night":    {"key": (0.84, 0.055, 255, 0.90), "ambient": (0.52, 0.090, 300, 0.50), "exposure": 0.85, "shift": 0.10},
    "neon":     {"key": (0.80, 0.130, 345, 0.90), "ambient": (0.62, 0.100, 215, 0.55), "exposure": 0.90, "shift": 0.12},
}

def light_colors(light):
    v = LIGHTS[light]
    return from_lch(*v["key"][:3]), from_lch(*v["ambient"][:3])

def lit(h, light, shadow=False):
    """A flat color as it shows under the light, or in its shadow. Simple model: color x light, no bounce."""
    v = LIGHTS[light]
    key, amb = (to_lin(c) for c in light_colors(light))
    k, a = v["key"][3], v["ambient"][3]
    full = [x * k + y * a for x, y in zip(key, amb)]
    scale = v["exposure"] / max(full)
    use = [y * a for y in amb] if shadow else full
    return from_lin([c * u * scale for c, u in zip(to_lin(h), use)])

def mix(a, b, t):
    x, y = lin_to_oklab(to_lin(a)), lin_to_oklab(to_lin(b))
    L, m, n = (p + (q - p) * t for p, q in zip(x, y))
    return from_lch(L, math.hypot(m, n), math.degrees(math.atan2(n, m)) % 360)

# Shadow tint per material, multiplied over the base color. Skin lets red light through and stays warm;
# metal goes dark and cold; plants turn to green-blue. (lightness, chroma, own hue or None, share of the ambient hue)
MATERIALS = {"skin": (0.80, 0.075, 25, 0.15), "cloth": (0.72, 0.045, None, 1), "metal": (0.50, 0.045, None, 1),
             "stone": (0.66, 0.025, None, 1), "plant": (0.64, 0.070, 165, 0.25)}

def shadow_tint(material, light):
    L, C, own, share = MATERIALS[material]
    amb = LIGHTS[light]["ambient"]
    H = amb[2] if own is None else own + (((amb[2] - own + 540) % 360) - 180) * share * 0.5
    return from_lch(L, C if own is not None else C * min(1, amb[1] / 0.06), H % 360)

def shade(h, tint):
    return from_lin([x * y for x, y in zip(to_lin(h), to_lin(tint))])

def tone(h):
    """CIE L*, 0 to 100. Unlike the contrast ratio, equal steps look about equally large, dark colors included."""
    y = sum(w * c for w, c in zip((0.2126, 0.7152, 0.0722), to_lin(h)))
    return 116 * y ** (1 / 3) - 16 if y > 216 / 24389 else y * 24389 / 27

def tone_gap(a, b):
    return abs(tone(a) - tone(b))

def glares(h, bg):
    """A strong color on a dark ground looks brighter than its numbers (Helmholtz-Kohlrausch). Limits are ours."""
    return lch(h)[1] > 0.17 and lch(bg)[0] < 0.35

def light_kit(roles, scene, light):
    """Fog, distance tones and one edge color per role, all from the palette and the light."""
    bg = roles["scene"][0]
    L, C, _ = lch(bg)
    fog = from_lch(L + (0.12 if scene == "dark" else 0.03), min(0.05, C + 0.01), LIGHTS[light]["ambient"][2])
    rim = {}
    for r in ("player", "danger", "pickup"):
        _, c, h = lch(roles[r][0])
        rim[r] = from_lch(0.90, min(c, 0.09), h) if scene == "dark" else from_lch(0.30, min(c, 0.08), h)
    return {"sun": light_colors(light)[0], "ambient": light_colors(light)[1], "fog": fog,
            "near": bg, "mid": mix(bg, fog, 0.4), "far": mix(bg, fog, 0.75), "rim": rim}

# ---------- data ----------
LEAD = {}  # share of the card, in percent, of the first color of each monthly combination

def load():
    d = json.loads(DATA.read_text(encoding="utf-8"))
    colors = d["colors"]
    LEAD.update({"v2-" + n: v for n, v in d["lead_area"].items()})
    combos = {int(n): [colors[i] for i in ids] for n, ids in d["combinations"].items()}
    combos.update({"v2-" + n: [colors[i] for i in ids] for n, ids in d["volume2"].items()})
    for c in colors:
        c["combos"] = [n for n, cs in combos.items() if any(c is x for x in cs)]
    return colors, combos

def month_of(n):
    """Month of a seasonal combination of volume 2 (six cards a month), or None."""
    k = int(n[3:]) if str(n).startswith("v2-") else 99
    return (k - 1) // 6 + 1 if k <= 72 else None

# Part 2 of volume 2. Both sides of every limit were read plate by plate; the inside of each group by sample.
THEMES = {"kimono": (73, 104), "clothes": (105, 154), "tapestry": (155, 164), "ceramics": (165, 185), "print": (186, 207), "others": (208, 233)}
THEME_NAMES = {"kimono": "kimono", "clothes": "clothes and accessories", "tapestry": "tapestry and carpets", "ceramics": "earthenware and lacquerware",
               "print": "book design, posters, wrapping paper", "others": "other designs"}

def theme_of(n):
    """Theme key of a volume 2 design combination, or None."""
    k = int(n[3:]) if str(n).startswith("v2-") else 0
    return next((t for t, (lo, hi) in THEMES.items() if lo <= k <= hi), None)

def origin(n):
    """Where a volume 2 combination comes from, in words."""
    m = month_of(n)
    return f"{MONTHS[m - 1]} in Japan" if m else THEME_NAMES.get(theme_of(n), "")

SEASONS = {"spring": (3, 4, 5), "summer": (6, 7, 8), "autumn": (9, 10, 11), "winter": (12, 1, 2)}
MONTHS = "January February March April May June July August September October November December".split()

def combo_id(q):
    m = re.fullmatch(r"#?(v2-)?(\d+)", q.strip().lower())
    if not m:
        raise argparse.ArgumentTypeError("use a number for volume 1, or v2-15 for volume 2")
    return ("v2-" + str(int(m[2]))) if m[1] else int(m[2])

def order_key(n):
    return (1, int(n[3:])) if isinstance(n, str) else (0, n)

def find_color(colors, q, tone):
    """Return (dictionary color, distance, given hex or None)."""
    colors = [c for c in colors if c[tone]]  # volume 2 colors have no vivid version
    h = parse_hex(q)
    if h:
        c = min(colors, key=lambda c: dist(h, c[tone]))
        return c, dist(h, c[tone]), h
    k = re.sub("[^a-z]", "", q.lower())
    names = [(re.sub("[^a-z]", "", c["name"].lower()), c) for c in colors]
    hits = [c for n, c in names if n == k] or [c for n, c in names if k and k in n]
    if not hits:
        sys.exit(f"No color named '{q}'. Pass a hex, or part of an English name from the book.")
    if len(hits) > 1:
        print("Several names match, using the first: " + ", ".join(c["name"] for c in hits), file=sys.stderr)
    return hits[0], 0, None

def moods(hexes):
    v = [lch(h) for h in hexes]
    L, C = sum(x[0] for x in v) / len(v), sum(x[1] for x in v) / len(v)
    warm = sum(x[1] * math.cos(math.radians(x[2] - 60)) for x in v) / len(v)
    out = ["warm" if warm > 0.035 else "cool" if warm < -0.025 else "balanced",
           "vivid" if C > 0.145 else "muted" if C < 0.09 else "medium",
           "light" if L > 0.76 else "dark" if L < 0.56 else "mid"]
    if max(x[0] for x in v) - min(x[0] for x in v) > 0.5:
        out.append("contrast")
    return out
MOODS = {"warm", "cool", "balanced", "vivid", "muted", "medium", "light", "dark", "mid", "contrast"}

# Everyday words, as tests over (lightness, chroma, warmth, lightness spread). A reading of ours, not Wada's.
WORDS = {
    "calm": lambda L, C, W, S: C < 0.11 and S < 0.5 and L > 0.55,
    "serene": lambda L, C, W, S: C < 0.12 and W < 0.02 and L > 0.62,
    "cozy": lambda L, C, W, S: W > 0.035 and C < 0.14 and L > 0.55,
    "earthy": lambda L, C, W, S: W > 0.03 and C < 0.12 and L < 0.72,
    "energetic": lambda L, C, W, S: W > 0.05 and C > 0.13,
    "playful": lambda L, C, W, S: C > 0.12 and L > 0.64,
    "elegant": lambda L, C, W, S: C < 0.11 and L < 0.6,
    "dramatic": lambda L, C, W, S: L < 0.6 and S > 0.45,
    "soft": lambda L, C, W, S: C < 0.12 and L > 0.76,
    "vintage": lambda L, C, W, S: C < 0.10 and W > 0 and 0.5 < L < 0.8,
    "bleak": lambda L, C, W, S: C < 0.10 and L < 0.64,
    "neon": lambda L, C, W, S: C > 0.19,
}
ALIASES = {"quente": "warm", "frio": "cool", "vibrante": "vivid", "apagado": "muted", "claro": "light", "escuro": "dark", "contraste": "contrast",
           "calmo": "calm", "sereno": "serene", "aconchegante": "cozy", "terroso": "earthy", "energico": "energetic", "divertido": "playful",
           "elegante": "elegant", "dramatico": "dramatic", "suave": "soft", "retro": "vintage", "sombrio": "bleak"}

def fits(word, hexes):
    if word in MOODS:
        return word in moods(hexes)
    v = [lch(h) for h in hexes]
    n = len(v)
    return WORDS[word](sum(x[0] for x in v) / n, sum(x[1] for x in v) / n,
                       sum(x[1] * math.cos(math.radians(x[2] - 60)) for x in v) / n, max(x[0] for x in v) - min(x[0] for x in v))

def closeness(d):
    return "very close" if d < 3 else "close" if d < 7 else "same family only" if d < 13 else "not close: the book has nothing near this color"

# ---------- roles ----------
def scene_color(h, scene):
    L, C, H = lch(h)
    return from_lch(0.27, min(C * 0.6, 0.06), H) if scene == "dark" else from_lch(0.90, min(C * 0.6, 0.05), H)

def game_roles(cols, tone, scene, order=None):
    """cols: 3 or more dictionary colors; the ones left over come back as extra-1, extra-2... Actors keep the book color; only the scene is toned down.
    order: positions (from 1) of the scene, player, danger and pickup colors, to set the roles by hand."""
    best = None
    scenes = [scene] if scene else ["dark", "light"]
    for perm in [[cols[i - 1] for i in order]] if order else itertools.permutations(cols, min(4, len(cols))):
        for sc in scenes:
            bg = scene_color(perm[0][tone], sc)
            player, danger = perm[1][tone], perm[2][tone]
            if len(perm) == 4:
                pick, pick_src = perm[3][tone], perm[3]["name"]
            else:
                _, C, H = lch(player)
                pick = from_lch(0.95, 0.05, H) if sc == "dark" else from_lch(0.25, 0.05, H)
                pick_src = "derived from " + perm[1]["name"]
            pairs = [worst(bg, x, True)[0] for x in (player, danger, pick)] + [worst(danger, player)[0], worst(danger, pick)[0], worst(player, pick)[0]]
            L, C, H = lch(danger)
            hot = math.cos(math.radians(H - 35)) * min(C, 0.2) * 40
            score = min(min(pairs), 26) + 0.05 * sum(pairs) + hot
            if not best or score > best[0]:
                best = (score, {"scene": (bg, perm[0]["name"] + f", toned down ({sc})"), "player": (player, perm[1]["name"]),
                                "danger": (danger, perm[2]["name"]), "pickup": (pick, pick_src)}, sc, min(pairs), perm)
    left = [c for c in cols if not any(c is x for x in best[4])]
    # far from danger first: those are safe for a second faction, effects or decoration
    left.sort(key=lambda c: -worst(c[tone], best[1]["danger"][0])[0])
    for i, c in enumerate(left, 1):
        best[1][f"extra-{i}"] = (c[tone], c["name"])
    return best[:4]

def ramp(h, scene=False, light="noon"):
    L, C, H = lch(h)
    if scene:
        a = L < 0.5
        steps = (0.14, 0.20, L, 0.36, 0.46) if a else (0.62, 0.74, 0.83, L, 0.96)
        return [h if s == L else from_lch(s, C, H) for s in steps]
    lo, hi = max(0.12, L - 0.30), min(0.97, L + 0.24)
    # shadows drift to the hue of the ambient light, lights to the hue of the key light
    v = LIGHTS[light]; sh, hi_h, k = v["ambient"][2], v["key"][2], v["shift"]
    drift = lambda t, k: (((t - H + 540) % 360) - 180) * k
    return [from_lch(lo, C * 0.8, H + drift(sh, k)), from_lch((lo + L) / 2, C, H + drift(sh, k / 2)), h,
            from_lch((hi + L) / 2, C * 0.9, H + drift(hi_h, k / 2)), from_lch(hi, C * 0.5, H + drift(hi_h, k))]

def site_roles(cols, tone, brand=None):
    src = [(c["name"], c[tone]) for c in cols]
    if brand:
        near = min(range(len(src)), key=lambda i: dist(brand, src[i][1]))
        src[near] = ("brand color", brand)
        prim = src.pop(near)
    else:
        prim = max(src, key=lambda s: lch(s[1])[1] - abs(lch(s[1])[0] - 0.55) * 0.15)
        src.remove(prim)
    src.sort(key=lambda s: -lch(s[1])[1])
    sec = src[0]
    acc = src[1] if len(src) > 1 else sec
    paper = max(src, key=lambda s: lch(s[1])[0])
    ink = min(src + [prim], key=lambda s: lch(s[1])[0])
    _, pc, ph = lch(paper[1]); _, ic, ih = lch(ink[1])
    themes = {}
    for name in ("light", "dark"):
        li = name == "light"
        bg = from_lch(0.975, min(pc, 0.016), ph) if li else from_lch(0.18, min(ic, 0.025), ih)
        sf = from_lch(0.945, min(pc, 0.028), ph) if li else from_lch(0.235, min(ic, 0.03), ih)
        tx = from_lch(0.24, min(ic, 0.04), ih) if li else from_lch(0.94, min(pc, 0.02), ph)
        # depth: in the light theme what is on top goes to white plus a shadow; in the dark one, shadows vanish, so it gets lighter
        up = from_lch(0.99, min(pc, 0.008), ph) if li else from_lch(0.29, min(ic, 0.035), ih)
        top = from_lch(1, 0, ph) if li else from_lch(0.34, min(ic, 0.04), ih)
        mt = reach(from_lch(0.52 if li else 0.70, min(ic, 0.035), ih), sf if li else top, 4.5, 50)
        t = {"background": bg, "surface": sf, "surface-raised": up, "surface-overlay": top, "shadow": from_lch(0.30 if li else 0.08, min(ic, 0.04), ih), "text": tx, "text-muted": mt,
             "border": reach(from_lch(0.7 if li else 0.45, min(ic, 0.03), ih), sf, 3)}
        for role, (_, h) in (("primary", prim), ("secondary", sec), ("accent", acc)):
            t[role] = h
            t["on-" + role] = next((c for c in ("#ffffff", from_lch(0.17, 0.02, ih)) if contrast(c, h) >= 4.5), "#000000")
            t[role + "-text"] = reach(h, sf, 4.5, 50)
            t[role + "-ui"] = reach(h, sf, 3)
            if role == "primary":
                L, C, H = lch(h)
                soft = h if li else from_lch(max(L, 0.70), C * 0.75, H)
                t["primary-soft"] = soft
                t["on-primary-soft"] = next((c for c in ("#ffffff", from_lch(0.17, 0.02, ih)) if contrast(c, soft) >= 4.5), "#000000")
        for i, (_, h) in enumerate(src[2:], 1):
            t[f"extra-{i}"] = h
            t[f"on-extra-{i}"] = next((c for c in ("#ffffff", from_lch(0.17, 0.02, ih)) if contrast(c, h) >= 4.5), "#000000")
        themes[name] = t
    names = {"primary": prim[0], "secondary": sec[0], "accent": acc[0]}
    names.update({f"extra-{i}": n for i, (n, _) in enumerate(src[2:], 1)})
    return themes, names

def on_color(h):
    return max(("#111111", "#ffffff"), key=lambda c: contrast(c, h))

# ---------- commands ----------
def cmd_search(a, colors, combos):
    plain = unicodedata.normalize("NFD", a.mood or "").encode("ascii", "ignore").decode()
    want = [m.strip().lower() for m in plain.split(",") if m.strip()]
    want = [ALIASES.get(m, m) for m in want]
    if set(want) - MOODS - set(WORDS):
        sys.exit("Unknown mood. Use: " + ", ".join(sorted(MOODS) + sorted(WORDS)))
    if a.tone == "vivid" and (a.volume == 2 or a.month or a.season or a.theme):
        sys.exit("Volume 2 has only the print tone. Drop --tone vivid.")
    ids = {n for n in combos if (a.volume in (None, 1) or isinstance(n, str)) and (a.volume in (None, 2) or isinstance(n, int))}
    if a.tone == "vivid":
        ids = {n for n in ids if isinstance(n, int)}
    months = SEASONS[a.season] if a.season else (a.month,) if a.month else None
    if months:
        ids = {n for n in ids if month_of(n) in months}
    if a.theme:
        ids = {n for n in ids if a.theme == theme_of(n)}
    if a.color:
        c, d, h = find_color(colors, a.color, a.tone)
        # near neighbours too, so one color does not limit the search to a handful of combos
        near = sorted((dist(h or c[a.tone], x[a.tone]), x["name"], x) for x in colors if x[a.tone])[:a.neighbors]
        ids &= {n for _, _, x in near for n in x["combos"]}
        print("Anchor: " + ", ".join(f"{n} ({x[a.tone]}, distance {d:.0f})" for d, n, x in near))
        if h:
            print(f"Closest book color to {h}: {near[0][1]}, {closeness(near[0][0])}")
    rows = []
    for n in sorted(ids, key=order_key):
        cs = combos[n]
        if a.size and len(cs) != a.size or a.mode == "game" and len(cs) < 3:
            continue
        hx = [c[a.tone] for c in cs]
        m = moods(hx)
        if any(not fits(w, hx) for w in want):
            continue
        if a.mode == "game":
            s, roles, sc, sep = game_roles(cs, a.tone, a.scene)
            extra = f"separation {sep:.0f} {grade(sep)}, {sc} scene, danger={roles['danger'][1]}"
        else:
            best = max(contrast(x, y) for x, y in itertools.combinations(hx, 2))
            if a.readable and best < 4.5:
                continue
            quiet = {"calm", "serene", "soft", "muted", "vintage", "bleak", "elegant"} & set(want)
            s = max(lch(h)[1] for h in hx) * (-60 if quiet else 60) + min(best, 7) * 2
            extra = f"best inner contrast {best:.1f}:1"
        rows.append((s, n, cs, m, extra))
    rows.sort(key=lambda r: (-r[0], order_key(r[1])))
    if a.seed is not None:
        # variety: draw from the better half, so the same request does not always end in the same palette
        rows = rows[:max(a.limit, len(rows) // 2)]
        random.Random(a.seed).shuffle(rows)
    print(f"{len(rows)} combinations match (tone: {a.tone}). Top {min(a.limit, len(rows))}:")
    for s, n, cs, m, extra in rows[:a.limit]:
        og = origin(n)
        print(f"#{n} [{' '.join(m)}{', ' + og if og else ''}] " + " + ".join(f"{c['name']} {c[a.tone]}" for c in cs) + f" | {extra}")
    if not rows:
        print("Nothing matched: drop one mood, drop --size, or raise --neighbors.")

def cmd_material(a, *_):
    for q in a.hexes:
        h = parse_hex(q) or sys.exit("Pass hex colors, like: material '#d9a07c' --light golden")
        print(f"{h}, shadows under {a.light}:")
        for m in MATERIALS:
            t = shadow_tint(m, a.light); s1 = shade(h, t)
            print(f"  {m}: shadow {s1}, deep {shade(s1, t)} (tint {t})")

def read_png(path):
    """Pixels of an 8-bit RGB or RGBA PNG without interlace, which is what screenshots are."""
    d = Path(path).read_bytes()
    if d[:8] != b"\x89PNG\r\n\x1a\n":
        sys.exit("area needs a PNG screenshot. Convert the image first.")
    i, z = 8, b""
    while i < len(d):
        n, kind = struct.unpack(">I4s", d[i:i + 8]); body = d[i + 8:i + 8 + n]; i += n + 12
        if kind == b"IHDR":
            w, h, bits, ct, _, _, il = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            z += body
    if bits != 8 or ct not in (2, 6) or il:
        sys.exit("area reads 8-bit RGB or RGBA PNG without interlace. Save the screenshot again in that format.")
    bpp, raw = (3 if ct == 2 else 4), zlib.decompress(z)
    row, prev, rows = w * bpp, bytearray(w * bpp), []
    for y in range(h):
        f = raw[y * (row + 1)]; cur = bytearray(raw[y * (row + 1) + 1:(y + 1) * (row + 1)])
        if f == 1:
            for x in range(bpp, row): cur[x] = (cur[x] + cur[x - bpp]) & 255
        elif f == 2:
            for x in range(row): cur[x] = (cur[x] + prev[x]) & 255
        elif f == 3:
            for x in range(row): cur[x] = (cur[x] + ((cur[x - bpp] if x >= bpp else 0) + prev[x]) // 2) & 255
        elif f == 4:
            for x in range(row):
                l, u, c = (cur[x - bpp] if x >= bpp else 0), prev[x], (prev[x - bpp] if x >= bpp else 0)
                p = l + u - c; pl, pu, pc = abs(p - l), abs(p - u), abs(p - c)
                cur[x] = (cur[x] + (l if pl <= pu and pl <= pc else u if pu <= pc else c)) & 255
        rows.append(cur); prev = cur
    return w, h, bpp, rows

def role_reader(path):
    """Function that tells which role a screen color belongs to, from the palette.json of a game build."""
    p = json.loads(Path(path).read_text(encoding="utf-8"))
    if "roles" not in p:
        sys.exit("This needs the palette.json of a game build.")
    light = p["light"]["name"]
    ref = [(r, lin_to_oklab(to_lin(c))) for r, v in p["roles"].items() for h in v["ramp"] for c in (h, lit(h, light), lit(h, light, True))]
    ref += [("scene", lin_to_oklab(to_lin(p["light"][k]))) for k in ("fog", "mid", "far")]
    seen = {}
    def read(k):
        if k not in seen:
            q = lin_to_oklab(to_lin(k))
            # hue matters more than lightness here: shading changes lightness, not the role
            d, r = min((math.hypot((q[0] - o[0]) * 0.6, q[1] - o[1], q[2] - o[2]), r) for r, o in ref)
            seen[k] = r if d < 0.07 else "other"
        return seen[k]
    return list(p["roles"]), read

def screen(a):
    """Colors of the screenshot on a grid of about 40 thousand points, as (x, y, hex)."""
    w, h, bpp, rows = read_png(a.image)
    step = max(1, int(math.sqrt(w * h / 40000)))
    grid = [(x, y, "#%02x%02x%02x" % tuple((v >> 2) * 4 + 2 for v in rows[y][x * bpp:x * bpp + 3]))
            for y in range(int(h * a.top / 100), int(h * (1 - a.bottom / 100)), step) for x in range(0, w, step)]
    return w, h, bpp, rows, step, grid

def cmd_area(a, *_):
    names, read = role_reader(a.palette)
    count = {r: 0 for r in names}; count["other"] = 0
    grid = screen(a)[5]
    for _, _, c in grid:
        count[read(c)] += 1
    share = {r: 100 * v / len(grid) for r, v in count.items()}
    for r, v in share.items():
        print(f"{r}: {v:.0f}%")
    if share["danger"] > 15:
        print("warning: danger takes over 15% of the screen, so it stops working as an alarm. Use fewer or smaller enemies on screen, or darker shades for their bodies.")
    if share["danger"] > share["scene"]:
        print("warning: danger covers more than the scene.")
    if share["other"] > 40:
        print("note: over 40% matches no role. Interface, effects or colors outside the palette; crop them with --top and --bottom, or the numbers mean little.")

def write_png(path, w, h, rows):
    body = lambda k, d: struct.pack(">I", len(d)) + k + d + struct.pack(">I", zlib.crc32(k + d))
    Path(path).write_bytes(b"\x89PNG\r\n\x1a\n" + body(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + body(b"IDAT", zlib.compress(b"".join(b"\0" + bytes(x) for x in rows))) + body(b"IEND", b""))

def cmd_vision(a, *_):
    """Color blindness on the finished image: light, glow and shadow already included."""
    w, h, bpp, rows, step, grid = screen(a)
    groups = {}
    if a.at:
        for q in a.at:
            m = re.fullmatch(r"([\w-]+)=(\d+),(\d+)", q)
            if not m or int(m[2]) >= w or int(m[3]) >= h:
                sys.exit(f"--at needs name=x,y inside the {w}x{h} image. Got {q}")
            x0, y0 = int(m[2]), int(m[3])
            groups.setdefault(m[1], []).extend("#%02x%02x%02x" % tuple(rows[y][x * bpp:x * bpp + 3])
                for y in range(max(0, y0 - a.radius), min(h, y0 + a.radius + 1)) for x in range(max(0, x0 - a.radius), min(w, x0 + a.radius + 1)))
    elif a.palette:
        names, read = role_reader(a.palette)
        for _, _, c in grid:
            groups.setdefault(read(c), []).append(c)
        few = [r for r in names if len(groups.get(r, [])) < 15]
        groups = {r: v for r, v in groups.items() if r != "other" and r not in few}
        if few:
            print("not enough of these on the screenshot: " + ", ".join(few) + ". Point at them with --at name=x,y")
    else:
        sys.exit("Use --palette, or point at each thing with --at name=x,y")
    if len(groups) < 2:
        sys.exit("Found fewer than two things to compare. Point at them with --at name=x,y")
    lab = lambda c, v: lin_to_oklab(to_lin(simulate(c, v)))
    # keep the 60% most typical points of each thing: tires, windows and edges are not its color
    for r, v in groups.items():
        q = [(lab(c, "normal"), c) for c in v[::max(1, len(v) // 600)]]
        mid = tuple(sorted(x[0][i] for x in q)[len(q) // 2] for i in range(3))
        groups[r] = [c for _, c in sorted(q, key=lambda x: math.dist(x[0], mid))[:max(1, int(len(q) * 0.6))]]
    bad = 0
    for view in VIEWS + ("gray",):
        pts = {r: [lab(c, view) for c in v[::max(1, len(v) // 400)]] for r, v in groups.items()}
        mid = {r: tuple(sorted(p[i] for p in v)[len(v) // 2] for i in range(3)) for r, v in pts.items()}
        print(f"{view}:")
        for m, n in itertools.combinations(groups, 2):
            d = 100 * math.dist(mid[m], mid[n])
            # share of the points of each side that look more like the other side
            mix_ = max(100 * sum(math.dist(p, mid[o]) < math.dist(p, mid[s_]) for p in pts[s_]) / len(pts[s_]) for s_, o in ((m, n), (n, m)))
            weak = d < 12 or mix_ > 30
            bad += weak and view != "gray"
            print(f"  {m} vs {n}: {d:.0f} {grade(d)}, {mix_:.0f}% mixed up" + ("  <-- CONFUSED" if weak and view != "gray" else "  (needs color to tell apart)" if weak else ""))
    print(f"\n{bad} confused pair(s)." + (" Change the lightness of one of them, not only the hue, and add a shape: icon, outline or pattern. Then take the shot again." if bad else " Keep a shape or icon on what matters anyway."))
    if a.out:
        out = Path(a.out); out.mkdir(parents=True, exist_ok=True)
        k = max(1, math.ceil(w / 700)); cache = {}
        for view in VIEWS[1:] + ("gray",):
            img = []
            for y in range(0, h, k):
                line = bytearray()
                for x in range(0, w, k):
                    c = tuple(v >> 2 for v in rows[y][x * bpp:x * bpp + 3])
                    if (view, c) not in cache:
                        z = simulate("#%02x%02x%02x" % tuple(min(255, v * 4 + 2) for v in c), view)
                        cache[view, c] = bytes.fromhex(z[1:])
                    line += cache[view, c]
                img.append(line)
            write_png(out / f"vision-{view}.png", len(img[0]) // 3, len(img), img)
            print("wrote", out / f"vision-{view}.png")

def cmd_catalog(a, colors, combos):
    """One self-contained page that shows a whole volume."""
    pt = a.lang == "pt"
    mpt = "Janeiro Fevereiro Março Abril Maio Junho Julho Agosto Setembro Outubro Novembro Dezembro".split()
    tpt = ["Quimono", "Roupas e acessórios", "Tapeçaria e tapetes", "Cerâmica e laca", "Livros, cartazes e papel de embrulho", "Outros desenhos"]
    groups = {}
    for n in sorted(combos, key=order_key):
        if isinstance(n, str) != (a.volume == 2):
            continue
        if month_of(n):
            g = (mpt if pt else MONTHS)[month_of(n) - 1]
        elif theme_of(n):
            g = tpt[list(THEMES).index(theme_of(n))] if pt else THEME_NAMES[theme_of(n)].capitalize()
        else:
            g = f"{len(combos[n])} " + ("cores" if pt else "colors")
        groups.setdefault(g, []).append([str(n), LEAD.get(n, 0), [[c["name"], c["print"]] for c in combos[n]]])
    page = (DATA.parent.parent / "scripts" / "catalog.html").read_text(encoding="utf-8")
    words = {"title": "Sanzo Wada, volume " + str(a.volume), "copy": "Copiar cores" if pt else "Copy colors", "copied": "Copiado" if pt else "Copied", "close": "Fechar" if pt else "Close",
             "intro": ("Toque em uma combinação para ver os nomes e copiar as cores." if pt else "Tap a combination to see the names and copy the colors.")}
    out = Path(a.out); out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(page.replace("__LANG__", "pt-BR" if pt else "en").replace("__TITLE__", words["title"]).replace("__DATA__", json.dumps({"w": words, "g": list(groups.items())}, ensure_ascii=False).replace("</", "<\\/")), encoding="utf-8")
    print("wrote", out, f"({sum(map(len, groups.values()))} combinations)")

def get_combo(combos, n):
    if n not in combos:
        sys.exit(f"Combination {n} does not exist. Volume 1 has 1 to 348, volume 2 has v2-1 to v2-233.")
    return combos[n]

def cmd_show(a, colors, combos):
    get_combo(combos, a.n)
    print(f"#{a.n}" + (f", {origin(a.n)}" if origin(a.n) else "") + (f". On the card the first color takes about {LEAD[a.n]}% and the others are thin bands, in this order" if a.n in LEAD
          else ", colors grouped by family (the book order is not in the data)" if isinstance(a.n, str) else ", colors in the order given by the data"))
    for i, c in enumerate(get_combo(combos, a.n), 1):
        print(f"{i} {c['name']}: print {c['print']}, vivid {c['vivid'] or 'none'}, also in {', '.join(str(x) for x in c['combos'] if x != a.n) or 'no other'}")

def report(named):
    lines, bad = [], 0
    for (n1, h1), (n2, h2) in itertools.combinations(named, 2):
        d, v = worst(h1, h2, "scene" in (n1, n2))
        bad += d < 12
        lines.append(f"{n1} vs {n2}: contrast {contrast(h1, h2):.1f}:1, separation {dist(h1, h2):.0f}, worst case {d:.0f} ({v}) {grade(d)}")
    return lines, bad

def cmd_check(a, *_):
    hx = [parse_hex(h) for h in a.hexes]
    if None in hx or len(hx) < 2:
        sys.exit("Pass two or more hex colors, like: check '#112233' '#ffcc00'")
    lb = a.labels.split(",") if a.labels else hx
    if len(lb) != len(hx):
        sys.exit("--labels needs one label per color")
    lines, bad = report(list(zip(lb, hx)))
    print("\n".join(lines))
    print(f"\n{bad} weak pair(s). Weak pairs need a different shape, icon or outline, not only color.")

def write(out, name, text):
    (out / name).write_text(text, encoding="utf-8")
    print("wrote", out / name)

def cmd_build(a, colors, combos):
    cs = get_combo(combos, a.n)
    out = Path(a.out); out.mkdir(parents=True, exist_ok=True)
    brand = None
    if a.brand:
        brand = parse_hex(a.brand) or sys.exit("--brand needs a hex color")
    if a.tone == "vivid" and isinstance(a.n, str):
        sys.exit("Volume 2 has only the print tone. Drop --tone vivid.")
    credit = f"Sanzo Wada combination #{a.n}, {a.tone} tone"
    if a.mode == "game":
        if len(cs) < 3:
            sys.exit(f"#{a.n} has {len(cs)} colors; a game needs scene, player and danger. Pick one with 3 or more.")
        order = None
        if a.roles:
            order = [int(x) for x in a.roles.split(",") if x.strip().isdigit()]
            if len(set(order)) != len(order) or len(order) != min(4, len(cs)) or not set(order) <= set(range(1, len(cs) + 1)):
                sys.exit(f"--roles needs {min(4, len(cs))} different positions from 1 to {len(cs)}, as scene,player,danger[,pickup]; the others become extras. Order: " + ", ".join(f"{i} {c['name']}" for i, c in enumerate(cs, 1)))
        _, roles, sc, sep = game_roles(cs, a.tone, a.scene, order)
        light = a.light or ("night" if sc == "dark" else "noon")
        ramps = {r: ramp(h, r == "scene", light) for r, (h, _) in roles.items()}
        kit = light_kit(roles, sc, light)
        kit["material_shadow"] = {m: shadow_tint(m, light) for m in MATERIALS}
        extra = {"material": list(kit["material_shadow"].values()), "light": [kit["sun"], kit["ambient"], kit["fog"]], "distance": [kit["near"], kit["mid"], kit["far"]], "rim": list(kit["rim"].values())}
        gpl = f"GIMP Palette\nName: Wada {a.n} {a.tone}\nColumns: 5\n# {credit}\n"
        for r, hs in {**ramps, **extra}.items():
            for i, h in enumerate(hs, 1):
                gpl += " ".join(f"{int(h[k:k+2], 16):3d}" for k in (1, 3, 5)) + f"\t{r}-{i}\n"
        write(out, "palette.gpl", gpl)
        write(out, "palette.hex", "\n".join(h[1:] for hs in ramps.values() for h in hs) + "\n")
        cap = lambda r: r.replace("-", "").capitalize()
        cs_code = f"// {credit}\nusing UnityEngine;\n\npublic static class WadaPalette\n{{\n"
        for r, hs in ramps.items():
            cs_code += f"    public static readonly Color32[] {cap(r)} =\n    {{\n" + "".join(
                f"        new Color32({int(h[1:3],16)}, {int(h[3:5],16)}, {int(h[5:7],16)}, 255), // {h}\n" for h in hs) + "    };\n"
        c32 = lambda h: f"new Color32({int(h[1:3],16)}, {int(h[3:5],16)}, {int(h[5:7],16)}, 255); // {h}"
        cs_code += f"\n    // Light: {light}\n" + "".join(f"    public static readonly Color32 {n} = {c32(h)}\n" for n, h in
            [("Sun", kit["sun"]), ("Ambient", kit["ambient"]), ("Fog", kit["fog"]), ("SceneMid", kit["mid"]), ("SceneFar", kit["far"])] + [("Rim" + cap(r), h) for r, h in kit["rim"].items()] + [("Shadow" + cap(m), h) for m, h in kit["material_shadow"].items()])
        write(out, "WadaPalette.cs", cs_code + "}\n")
        csv = "---,Color\n"
        for r, hs in {**ramps, **extra}.items():
            for i, h in enumerate(hs, 1):
                R, G, B = to_lin(h)
                csv += f'{cap(r)}_{i},"(R={R:.6f},G={G:.6f},B={B:.6f},A=1.000000)"\n'
        write(out, "unreal_palette.csv", csv)
        lines, bad = report([(r, h) for r, (h, _) in roles.items() if not r.startswith("extra")])
        for r, (h, _) in roles.items():
            if r.startswith("extra"):
                (d1, v1), (d2, v2) = worst(h, roles["danger"][0]), worst(roles["scene"][0], h, True)
                lines.append(f"{r}: against danger {d1:.0f} ({v1}) {grade(d1)}, against the scene {d2:.0f} ({v2}) {grade(d2)}")
        for part, shadow in (("in the light", False), ("in shadow", True)):
            seen = [(r, lit(h, light, shadow)) for r, (h, _) in roles.items() if not r.startswith("extra")]
            d, v, pair = min((*worst(x, y, "scene" in (m, n)), f"{m} vs {n}") for (m, x), (n, y) in itertools.combinations(seen, 2))
            lines.append(f"{light}, everything {part}: closest pair {pair}, {d:.0f} ({v}) {grade(d)}")
        for r, (h, _) in roles.items():
            if r != "scene" and glares(h, roles["scene"][0]):
                lines.append(f"note: {r} {h} is a strong color on a dark scene and looks brighter than measured. Keep it small, or use shade 2 for large areas")
        write(out, "palette.json", json.dumps({"combination": a.n, "tone": a.tone, "scene": sc, "light": {"name": light, **kit}, "roles": {r: {"hex": h, "source": s, "ramp": ramps[r]} for r, (h, s) in roles.items()}}, indent=2))
        write(out, "preview.html", game_preview(a, roles, ramps, lines, light, kit))
        print()
        for r, (h, s) in roles.items():
            print(f"{r}: {h} ({s})")
        print(f"light: {light}, sun {kit['sun']}, ambient {kit['ambient']}, fog {kit['fog']}")
    else:
        themes, src = site_roles(cs, a.tone, brand)
        if brand:
            d = min(dist(brand, c[a.tone]) for c in cs)
            print(f"Brand {brand} takes the place of the nearest color in #{a.n}: {closeness(d).split(':')[0]} (distance {d:.0f})")
        block = lambda t, ind: "".join(f"{ind}--{k}: {v};\n" for k, v in t.items())
        css = f"/* {credit} */\n:root {{\n  color-scheme: light;\n{block(themes['light'], '  ')}}}\n"
        css += f"@media (prefers-color-scheme: dark) {{\n  :root:not([data-theme=\"light\"]) {{\n    color-scheme: dark;\n{block(themes['dark'], '    ')}  }}\n}}\n"
        css += f":root[data-theme=\"dark\"] {{\n  color-scheme: dark;\n{block(themes['dark'], '  ')}}}\n"
        write(out, "tokens.css", css)
        write(out, "tailwind-theme.css", f"/* {credit}. Tailwind v4: import after tokens.css */\n@theme inline {{\n" + "".join(f"  --color-{k}: var(--{k});\n" for k in themes["light"]) + "}\n")
        lines, bad = [], 0
        for n, t in themes.items():
            for f, b, need in [("text", "background", 4.5), ("text", "surface", 4.5), ("text", "surface-overlay", 4.5), ("text-muted", "surface-overlay", 4.5), ("on-primary-soft", "primary-soft", 4.5), ("text-muted", "background", 4.5), ("text-muted", "surface", 4.5), ("border", "surface", 3)] + \
                    [x for r in ("primary", "secondary", "accent") for x in ((f"on-{r}", r, 4.5), (f"{r}-text", "surface", 4.5), (f"{r}-text", "background", 4.5), (f"{r}-ui", "surface", 3))]:
                v = contrast(t[f], t[b]); bad += v < need
                weak = need == 4.5 and tone_gap(t[f], t[b]) < 50
                lines.append(f"{n}: {f} on {b} {v:.1f}:1 (needs {need}) {'ok' if v >= need else 'FAIL'}" + (f", but the tone gap is {tone_gap(t[f], t[b]):.0f}, under 50: use it bold or 18px and up" if weak and v >= need else ""))
        for r in ("primary", "secondary", "accent"):
            if glares(themes["dark"][r], themes["dark"]["background"]):
                lines.append(f"note: {r} {themes['dark'][r]} is a strong color on the dark theme and looks brighter than measured. Keep it to small areas" + (", or use primary-soft" if r == "primary" else ""))
        write(out, "palette.json", json.dumps({"combination": a.n, "tone": a.tone, "sources": src, "themes": themes}, indent=2))
        write(out, "preview.html", site_preview(a, themes, src))
        print()
        for r, s in src.items():
            print(f"{r}: {themes['light'][r]} ({s})")
    print("\n" + "\n".join(lines))
    print(f"\n{bad} problem(s)." + (" Weak pairs need a different shape, icon or outline." if bad and a.mode == "game" else ""))

# ---------- previews ----------
T = {"en": dict(scene="Scene", player="Player", danger="Danger", pickup="Pickup", normal="Normal", protan="Protanopia", deutan="Deuteranopia", tritan="Tritanopia", gray="Grayscale",
                ramps="Ramps", views="The same scene in other eyes", measures="Measures", light="Light theme", dark="Dark theme", title="Shopping list", sub="3 of 8 items picked", btn="Add item", link="See history", tag="New", milk="Milk", bread="Bread", save="Saved on this device",
                lit="Under each light", mat="Shadow by material", mats=["Skin", "Cloth", "Metal", "Stone", "Plant"], kit="Light colors", lights=["Noon", "Golden hour", "Overcast", "Night", "Neon"], parts=["Sun", "Ambient", "Fog", "Mid distance", "Far", "Player edge", "Danger edge", "Pickup edge"]),
     "pt": dict(scene="Cenário", player="Jogador", danger="Perigo", pickup="Item", normal="Normal", protan="Protanopia", deutan="Deuteranopia", tritan="Tritanopia", gray="Cinza",
                ramps="Tons de cada papel", views="A mesma cena em outros olhos", measures="Medidas", light="Tema claro", dark="Tema escuro", title="Lista de compras", sub="3 de 8 itens no carrinho", btn="Adicionar item", link="Ver histórico", tag="Novo", milk="Leite", bread="Pão", save="Salvo neste aparelho",
                lit="Sob cada luz", mat="Sombra por material", mats=["Pele", "Tecido", "Metal", "Pedra", "Planta"], kit="Cores da luz", lights=["Meio-dia", "Fim de tarde", "Nublado", "Noite", "Neon"], parts=["Sol", "Ambiente", "Neblina", "Meia distância", "Longe", "Borda jogador", "Borda perigo", "Borda item"])}

BASE = """<!DOCTYPE html><html lang="{lang}"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Wada #{n}</title>
<style>*{{box-sizing:border-box}}body{{margin:0;padding:20px;font:16px/1.5 system-ui,sans-serif;background:#f4f4f2;color:#1c1c1c;max-width:960px;margin:auto}}h1{{font-size:24px;margin:0 0 16px}}h2{{font-size:18px;margin:28px 0 10px}}
svg{{width:100%;height:auto;display:block;border-radius:8px}}.g{{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,260px),1fr));gap:14px}}.r{{display:grid;grid-template-columns:repeat(5,1fr);margin-bottom:8px;border-radius:8px;overflow:hidden}}
.r div{{padding:18px 4px 6px;font:12px ui-monospace,monospace;text-align:center}}ul{{padding-left:20px;font-size:14px}}{css}</style><h1>Sanzo Wada #{n} ({tone})</h1>{body}</html>"""

def scene_svg(ramps, view, label, light=None):
    """Shades 1 and 2 are drawn as the middle shade in shadow when there is a light."""
    def f(r, i):
        h = ramps[r][i]
        if light:
            h = lit(ramps[r][2], light, True) if i < 2 and r != "scene" else lit(h, light)
        return simulate(h, view)
    dark = lch(ramps["scene"][2])[0] < 0.6
    bg, far, floor = (2, 1, 3) if dark else (3, 4, 2)
    s = f'<svg viewBox="0 0 320 180" role="img" aria-label="{label}"><rect width="320" height="180" fill="{f("scene", bg)}"/>'
    s += f'<path d="M0 95L50 55 95 90 150 45 215 95 265 60 320 92V180H0Z" fill="{f("scene", far)}"/><rect y="138" width="320" height="42" fill="{f("scene", floor)}"/>'
    s += f'<rect x="45" y="104" width="26" height="34" rx="6" fill="{f("player", 2)}"/><rect x="45" y="126" width="26" height="12" rx="4" fill="{f("player", 1)}"/><circle cx="58" cy="94" r="11" fill="{f("player", 3)}"/>'
    for x in (175, 225, 275):
        s += f'<path d="M{x} 108l17 30h-34z" fill="{f("danger", 2)}"/><path d="M{x} 108l17 30h-10z" fill="{f("danger", 1)}"/>'
    for x in (105, 125, 145):
        s += f'<path d="M{x} 104l7 9-7 9-7-9z" fill="{f("pickup", 2)}"/>'
    f = lambda r, i: simulate(ramps[r][i], view)  # the interface is not lit
    hud = simulate("#111111" if dark else "#ffffff", view); ht = "#ffffff" if dark else "#111111"
    s += f'<rect x="8" y="8" width="104" height="22" rx="5" fill="{hud}"/><path d="M20 13l4 6-4 6-4-6z" fill="{f("pickup", 2)}"/><text x="30" y="23" font-size="11" fill="{ht}">12</text><rect x="52" y="15" width="52" height="8" rx="4" fill="{f("scene", 3 if dark else 1)}"/><rect x="52" y="15" width="34" height="8" rx="4" fill="{f("player", 2)}"/>'
    return s + "</svg>"

def game_preview(a, roles, ramps, lines, light, kit):
    t = T[a.lang]
    b = scene_svg(ramps, "normal", t["normal"]) + f"<h2>{t['ramps']}</h2>"
    for r, hs in ramps.items():
        b += f"<div>{t.get(r, r.replace('extra', 'Extra'))}: {html.escape(roles[r][1])}</div><div class=r>" + "".join(f'<div style="background:{h};color:{on_color(h)}">{h}</div>' for h in hs) + "</div>"
    name = lambda k: t["lights"][list(LIGHTS).index(k)]
    b += f"<h2>{t['lit']}</h2><div class=g>" + "".join(f"<div>{scene_svg(ramps, 'normal', name(k), k)}{name(k)}{' ✓' if k == light else ''}</div>" for k in LIGHTS) + "</div>"
    row = [kit["sun"], kit["ambient"], kit["fog"], kit["mid"], kit["far"]] + list(kit["rim"].values())
    b += f"<h2>{t['kit']}: {name(light)}</h2><div class=r style='grid-template-columns:repeat(4,1fr)'>" + "".join(f'<div style="background:{h};color:{on_color(h)}">{n}<br>{h}</div>' for n, h in zip(t["parts"], row)) + "</div>"
    b += f"<h2>{t['mat']}</h2><div class=r style='grid-template-columns:repeat(5,1fr)'>" + "".join(
        f'<div style="padding:0;color:#111;background:#fff"><span style="display:block;height:34px;background:{x}"></span><span style="display:block;height:34px;background:{shade(x, tint)}"></span>{n}</div>'
        for n, (m, tint) in zip(t["mats"], kit["material_shadow"].items()) for x in ({"skin": "#d9a07c", "cloth": ramps["player"][2], "metal": "#b9bec4", "stone": ramps["scene"][4], "plant": "#7f9a4a"}[m],)) + "</div>"
    b += f"<h2>{t['views']}</h2><div class=g>" + "".join(f"<div>{scene_svg(ramps, v, t[v])}{t[v]}</div>" for v in ("protan", "deutan", "tritan", "gray")) + "</div>"
    b += f"<h2>{t['measures']}</h2><ul>" + "".join(f"<li>{html.escape(l)}</li>" for l in lines) + "</ul>"
    return BASE.format(lang=a.lang, n=a.n, tone=a.tone, css="", body=b)

def site_preview(a, themes, src):
    t = T[a.lang]; b = "<div class=g>"
    for n, th in themes.items():
        v = "".join(f"--{k}:{x};" for k, x in th.items())
        b += f'<section class=s style="{v}"><div class=hero><small>{t[n]}</small><h2>{t["title"]} <span class=tag>{t["tag"]}</span></h2><p>{t["sub"]}</p></div><div class=bar><i></i></div>'
        b += f'<div class=card><b class=dot>✓</b>{t["milk"]}</div><div class=card><b class="dot o"></b>{t["bread"]}</div><button>{t["btn"]}</button> <a href="#">{t["link"]}</a><p class=n>{t["save"]}</p></section>'
    b += "</div><div class=r>" + "".join(f'<div style="background:{themes["light"][r]};color:{on_color(themes["light"][r])}">{html.escape(s)}<br>{themes["light"][r]}</div>' for r, s in src.items()) + "</div>"
    css = (".s{background:var(--background);color:var(--text);padding:22px;border-radius:12px}.s h2{margin:6px 0}.hero{background:var(--primary);color:var(--on-primary);margin:-22px -22px 18px;padding:20px 22px 22px;border-radius:12px 12px 0 0}.hero p{margin:0}.card{background:var(--surface-raised);box-shadow:0 1px 3px color-mix(in srgb,var(--shadow) 35%,transparent);border:1px solid var(--border);border-radius:10px;padding:12px;margin:8px 0;display:flex;gap:10px;align-items:center}"
           ".dot{width:24px;height:24px;border-radius:50%;background:var(--primary);color:var(--on-primary);display:grid;place-items:center;font-size:14px}.o{background:none;border:2px solid var(--primary-ui)}.bar{height:10px;border-radius:5px;background:var(--surface);border:1px solid var(--border)}.bar i{display:block;height:100%;width:38%;border-radius:5px;background:var(--secondary-ui)}"
           "button{font:inherit;font-weight:600;border:0;border-radius:10px;padding:12px 18px;margin:8px 10px 8px 0;background:var(--primary-soft);color:var(--on-primary-soft)}.s a{color:var(--primary-text)}.tag{font-size:12px;background:var(--accent);color:var(--on-accent);border-radius:6px;padding:3px 8px;vertical-align:middle}.n{background:var(--secondary);color:var(--on-secondary);border-radius:10px;padding:10px 12px;margin:10px 0 0}.g+.r{grid-template-columns:repeat(3,1fr);margin-top:16px}")
    return BASE.format(lang=a.lang, n=a.n, tone=a.tone, css=css, body=b)

def main():
    for s in (sys.stdout, sys.stderr):
        s.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("search"); s.add_argument("--mode", choices=("game", "site"), required=True); s.add_argument("--color"); s.add_argument("--neighbors", type=int, default=3)
    s.add_argument("--mood"); s.add_argument("--size", type=int, choices=range(2, 10)); s.add_argument("--volume", type=int, choices=(1, 2)); s.add_argument("--month", type=int, choices=range(1, 13)); s.add_argument("--theme", choices=tuple(THEMES), help="design examples of volume 2"); s.add_argument("--season", choices=tuple(SEASONS), help="months of the book, which is Japanese (summer is June to August)"); s.add_argument("--limit", type=int, default=8)
    s.add_argument("--readable", action="store_true", help="site: two of its own colors reach 4.5:1"); s.add_argument("--seed", type=int, help="shuffle the better half, for variety")
    w = sub.add_parser("show"); w.add_argument("n", type=combo_id)
    b = sub.add_parser("build"); b.add_argument("n", type=combo_id); b.add_argument("--mode", choices=("game", "site"), required=True); b.add_argument("--brand"); b.add_argument("--out", required=True); b.add_argument("--lang", choices=("en", "pt"), default="en")
    b.add_argument("--light", choices=tuple(LIGHTS), help="game: default night for a dark scene, noon for a light one")
    b.add_argument("--roles", help="game: positions of the scene,player,danger,pickup colors, as listed by show")
    for x in (s, b):
        x.add_argument("--tone", choices=("print", "vivid"), default="print"); x.add_argument("--scene", choices=("dark", "light"))
    g = sub.add_parser("catalog"); g.add_argument("--volume", type=int, choices=(1, 2), default=2); g.add_argument("--out", required=True); g.add_argument("--lang", choices=("en", "pt"), default="en")
    m = sub.add_parser("material"); m.add_argument("hexes", nargs="+"); m.add_argument("--light", choices=tuple(LIGHTS), default="noon")
    v = sub.add_parser("area"); v.add_argument("image"); v.add_argument("--palette", required=True)
    v.add_argument("--top", type=float, default=0, help="percent of the image to skip at the top (interface)"); v.add_argument("--bottom", type=float, default=0, help="same, at the bottom")
    u = sub.add_parser("vision"); u.add_argument("image"); u.add_argument("--palette"); u.add_argument("--at", action="append", help="name=x,y in image pixels; repeat the name for more points")
    u.add_argument("--radius", type=int, default=5); u.add_argument("--out", help="folder for the simulated images")
    u.add_argument("--top", type=float, default=0); u.add_argument("--bottom", type=float, default=0)
    c = sub.add_parser("check"); c.add_argument("hexes", nargs="+"); c.add_argument("--labels")
    a = p.parse_args()
    colors, combos = load()
    {"search": cmd_search, "show": cmd_show, "build": cmd_build, "check": cmd_check, "catalog": cmd_catalog, "material": cmd_material, "area": cmd_area, "vision": cmd_vision}[a.cmd](a, colors, combos)

if __name__ == "__main__":
    main()
