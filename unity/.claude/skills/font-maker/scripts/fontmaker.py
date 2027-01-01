# /// script
# requires-python = ">=3.10"
# dependencies = ["fonttools>=4.50", "skia-pathops>=0.8", "numpy", "opencv-python-headless"]
# ///
"""Makes fonts: pixel, title fonts from strokes, fonts from a drawing, and missing accents in open fonts.

  fontmaker.py strokes  --name "My Title" --out DIR [--weight 110] [--width 1] [--xheight .72] [--contrast 1] [--corner round|sharp|cut] [--radius .5]
                        [--ends flat|round] [--slant 0] [--space 1] [--stencil] [--inline] [--slice] [--worn 0-10] [--worn-size 1] [--rough 0-10] [--drip 0-10]
                        [--bounce 0-10] [--flare -10 to 10] [--letters my-letters.json]
  fontmaker.py pixel    --name "My Pixel" --out DIR [--drawing my-letters.txt] [--bold] [--wide]
  fontmaker.py template --out sheet.png                       page to print, or to draw on a tablet
  fontmaker.py trace    PHOTO --name "My Hand" --out DIR [--smooth 1] [--space 1]
  fontmaker.py complete FONT.ttf --name "New Name" --out DIR [--add "ãõº"]    accents an open font lacks
  fontmaker.py proof    FONT.ttf --out DIR [--text "..."]      page to judge the drawing

Common: --author "Your Name"  --license private|ofl
"""
import argparse, html, json, math, random, re, sys, time, unicodedata
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
try:
    import numpy as np
    import pathops
    from fontTools.agl import UV2AGL
    from fontTools.feaLib.builder import addOpenTypeFeaturesFromString
    from fontTools.fontBuilder import FontBuilder
    from fontTools.pens.basePen import BasePen
    from fontTools.pens.cu2quPen import Cu2QuPen
    from fontTools.pens.recordingPen import DecomposingRecordingPen
    from fontTools.pens.transformPen import TransformPen
    from fontTools.pens.ttGlyphPen import TTGlyphPen
    from fontTools.ttLib import TTFont, TTLibError
except ImportError as e:
    sys.exit(f"Missing package ({e.name}). Run with 'uv run', or: pip install fonttools skia-pathops numpy opencv-python-headless")
from letters import LETTERS, MARKS, STENCIL  # noqa: E402

UPM = 1000
COMBINING = {"\u0301": "acute", "\u0300": "grave", "\u0302": "circumflex", "\u0303": "tilde", "\u0308": "dieresis", "\u0327": "cedilla"}
ACCENTED = "áàâãäéèêëíìîïóòôõöúùûüçñÁÀÂÃÄÉÈÊËÍÌÎÏÓÒÔÕÖÚÙÛÜÇÑ"
ALIAS = {"\u00a0": " ", "\u2010": "-", "\u2212": "–"}
SPACING_MARKS = {"´": "acute", "¨": "dieresis", "¸": "cedilla", "ˆ": "circumflex", "˜": "tilde"}
NEEDED = "áàâãéêíóôõúüçÁÀÂÃÉÊÍÓÔÕÚÜÇ“”‘’–—…€ºª°•"


def gname(ch):
    return UV2AGL.get(ord(ch), f"uni{ord(ch):04X}")


def split(ch):
    d = unicodedata.normalize("NFD", ch)
    return (d[0], COMBINING[d[1]]) if len(d) == 2 and d[1] in COMBINING else (None, None)


def clean(p):
    p.convertConicsToQuads()
    p.simplify(fix_winding=True, clockwise=True)
    return p


def moved(p, dx=0, dy=0, sx=1, sy=1, skew=0):
    q = pathops.Path()
    p.draw(TransformPen(q.getPen(), (sx, 0, skew, sy, dx, dy)))
    return clean(q)


def joined(*paths):
    q = pathops.Path()
    for p in paths:  # same direction first, or two shapes that overlap would open a hole
        moved(p).draw(q.getPen())
    return clean(q)


def cut(a, b):
    return clean(pathops.op(a, b, pathops.PathOp.DIFFERENCE))


def rect(x0, y0, x1, y1):
    p = pathops.Path()
    p.moveTo(x0, y0); p.lineTo(x0, y1); p.lineTo(x1, y1); p.lineTo(x1, y0); p.close()
    return p


def empty(p):
    return not list(p.segments)


# ---------- assembling ----------
def accents(shapes, marks, xh, gap, plain=None):
    """Puts each mark over (or under) its letter. The dot of i and j leaves room for the mark."""
    for ch in ACCENTED:
        base, mark = split(ch)
        if ch in shapes or base not in shapes or mark not in marks:
            continue
        b, m = shapes["ı" if base == "i" else base], marks[mark]
        bx0, by0, bx1, by1 = (plain or shapes)["ı" if base == "i" else base].bounds  # where the letter ends, not where a drop ends
        mx0, my0, mx1, my1 = m.bounds
        dx = (bx0 + bx1) / 2 - (mx0 + mx1) / 2
        if mark == "cedilla":
            dy = by0 - my1 + min(gap, (my1 - my0) * .3)
        else:
            dy = by1 + gap - my0
        shapes[ch] = joined(b, moved(m, dx, dy))


def ordinals(shapes, cap, xh, thick):
    for ch, base in (("ª", "a"), ("º", "o")):
        if ch not in shapes and base in shapes:
            k = .62
            s = moved(shapes[base], sx=k, sy=k)
            x0, y0, x1, y1 = s.bounds
            s = moved(s, dy=cap - y1)
            shapes[ch] = joined(s, rect(x0, cap - (y1 - y0) - thick * 1.5, x1, cap - (y1 - y0) - thick * .8))


class Points(BasePen):
    """Collects points along the outline, close enough to read its border at each height."""
    def __init__(self, step):
        super().__init__(None)
        self.pts, self.step = [], step

    def _moveTo(self, p):
        self.first = p

    def _lineTo(self, p):
        q = self._getCurrentPoint()
        n = max(1, int(math.dist(q, p) / self.step))
        self.pts += [(q[0] + (p[0] - q[0]) * i / n, q[1] + (p[1] - q[1]) * i / n) for i in range(n + 1)]

    def _curveToOne(self, b, c, d):
        a = self._getCurrentPoint()
        self.pts += [tuple((1 - t) ** 3 * a[k] + 3 * t * (1 - t) ** 2 * b[k] + 3 * t * t * (1 - t) * c[k] + t ** 3 * d[k] for k in (0, 1)) for t in np.linspace(0, 1, 25)]

    def _closePath(self):
        if self._getCurrentPoint() != self.first:
            self._lineTo(self.first)


def edges(p, rows, step):
    """Left and right border of the drawing at each height, for spacing by eye instead of by box."""
    pen = Points(step / 2)
    p.draw(pen)
    lo, hi = {}, {}
    for x, y in pen.pts:
        r = round(y / step)
        lo[r], hi[r] = min(lo.get(r, 1e9), x), max(hi.get(r, -1e9), x)
    return [lo.get(r) for r in rows], [hi.get(r) for r in rows]


def space_out(shapes, cap, xh, base, mono=0, kern=True):
    """Side space of each letter, then pairs that still look loose or tight. Returns (widths, shapes, kern pairs)."""
    step = 25
    rows = range(round(-.02 * UPM / step), round(cap / step) + 1)
    reach = .22 * UPM
    out, widths, prof = {}, {}, {}
    for ch, p in shapes.items():
        if empty(p):
            out[ch], widths[ch] = p, round(cap * .36)
            continue
        x0, _, x1, y1 = p.bounds
        mine = [r for r in rows if r * step <= (xh if y1 < (xh + cap) / 2 else cap) + step]
        L, R = edges(p, mine, step)
        open_l = np.mean([min(reach, (v - x0) if v is not None else reach) for v in L])
        open_r = np.mean([min(reach, (x1 - v) if v is not None else reach) for v in R])
        left, right = max(base * .18, base - .55 * open_l), max(base * .18, base - .55 * open_r)
        out[ch] = moved(p, left - x0)
        widths[ch] = round(left + x1 - x0 + right)
    digits = [d for d in "0123456789" if d in widths]
    if digits:  # same width for every digit, so that counters do not shake
        w = max(widths[d] for d in digits)
        for d in digits:
            out[d], widths[d] = moved(out[d], (w - widths[d]) / 2), w
    pairs = []
    if kern:
        group = [c for c in "ABCDEFGHJKLOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz.,-" if c in out and not empty(out[c])]
        for ch in group:
            prof[ch] = edges(out[ch], rows, step)

        def gap(a, b):
            ds = [min(reach * 1.3, widths[a] - r + l) for r, l in zip(prof[a][1], prof[b][0]) if r is not None and l is not None]
            miss = len(rows) - len(ds)
            return (sum(ds) + miss * reach * .9) / len(rows), min(ds, default=reach)
        want = np.median([gap(a, b)[0] for a in "nHoO" for b in "nHoO" if a in prof and b in prof]) if "n" in prof and "H" in prof else base
        for a in group:
            for b in group:
                avg, close = gap(a, b)
                k = -min(max(0, (avg - want * 1.25) * .55), max(0, close - base * .7), .13 * UPM)
                if k < -.018 * UPM:
                    pairs.append((a, b, round(k)))
    return widths, out, pairs


def save(a, shapes, widths, pairs, cap, xh, up, down, credit="", extra=""):
    shapes = {" ": pathops.Path(), **shapes}
    widths = {" ": round(cap * .36), **widths}
    w = widths.get("n", 500)
    box = cut(rect(50, 0, w - 50, cap), rect(100, 50, w - 100, cap - 50)) if w > 220 else rect(20, 0, w - 20, cap)
    order, cmap, glyphs, adv = [".notdef"], {}, {}, {".notdef": w}
    pen = TTGlyphPen(None); box.draw(pen); glyphs[".notdef"] = pen.glyph()
    for ch, p in shapes.items():
        n = gname(ch)
        pen = TTGlyphPen(None)
        p.draw(Cu2QuPen(pen, .8))
        order.append(n); cmap[ord(ch)] = n; glyphs[n] = pen.glyph(round=round); adv[n] = widths[ch]
    for alias, ch in ALIAS.items():
        if ch in shapes and ord(alias) not in cmap:
            cmap[ord(alias)] = gname(ch)
    fb = FontBuilder(UPM, isTTF=True)
    fb.setupGlyphOrder(order)
    fb.setupCharacterMap(cmap)
    fb.setupGlyf(glyphs)
    g = fb.font["glyf"]
    fb.setupHorizontalMetrics({n: (adv[n], getattr(g[n], "xMin", 0) or 0) for n in order})
    up, down = round(up), round(down)
    fb.setupHorizontalHeader(ascent=up, descent=down)
    year = time.strftime("%Y")
    who = a.author or "the author"
    names = dict(familyName=a.name, styleName="Regular", uniqueFontIdentifier=f"{a.name} 1.000 {year}", fullName=a.name, psName=re.sub(r"[^A-Za-z0-9-]", "", unicodedata.normalize("NFKD", a.name)) + "-Regular", version="Version 1.000", copyright=credit or f"Copyright {year} {who}")
    if a.license == "ofl":
        names |= dict(licenseDescription="This Font Software is licensed under the SIL Open Font License, Version 1.1. This license is available with a FAQ at: https://openfontlicense.org", licenseInfoURL="https://openfontlicense.org")
    elif extra:
        names |= dict(licenseDescription=extra)
    else:
        names |= dict(licenseDescription=f"All rights reserved by {who}. Not for redistribution without permission.")
    fb.setupNameTable(names)
    fb.setupOS2(version=4, sTypoAscender=up, sTypoDescender=down, sTypoLineGap=0, usWinAscent=max(up, 0), usWinDescent=max(-down, 0), sxHeight=round(xh), sCapHeight=round(cap), fsType=0, achVendID="NONE", fsSelection=0x40 | 0x80)
    fb.setupPost()
    if pairs:
        addOpenTypeFeaturesFromString(fb.font, "feature kern {\n" + "".join(f"  pos {gname(x)} {gname(y)} {k};\n" for x, y, k in pairs) + "} kern;\n")
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    f = out / (re.sub(r"[^A-Za-z0-9-]", "", unicodedata.normalize("NFKD", a.name)) + "-Regular.ttf")
    fb.save(f)
    print(f"wrote {f}: {len(shapes)} characters, {len(pairs)} adjusted pairs")
    missing = [c for c in NEEDED if ord(c) not in cmap]
    print("Portuguese: complete" if not missing else f"still missing: {' '.join(missing)}")
    proof(f, out, a)
    return f


# ---------- title fonts from strokes ----------
def height(tok, h):
    m = re.fullmatch(r"([a-z])(-?\d*\.?\d+)?", tok)
    if not m:
        sys.exit(f"Bad height '{tok}' in a letter")
    k, v = m[1], m[2]
    if k == "b":
        return float(v or 0) * h["c"]
    if v is None:
        return h[k]
    return float(v) * (h[k] - 0)


def outline(spec, a, w, h, t, box=None, core=None):
    """Turns the lines of a letter into a shape. box=(width, height) for marks, which use numbers in both axes.
    core draws a thinner line on the centre of the same letter."""
    t = min(t, 400)
    ty = t * a.contrast  # thickness of horizontal strokes
    ky = t / ty
    body, dots = pathops.Path(), []

    def pos(tok):
        sharp = tok.endswith("!")
        x, y = tok.rstrip("!").split(",")
        if box:
            return (float(x) * box[0], float(y) * box[1]), sharp
        v = height(y, h)
        v += -ty / 2 if y in ("x", "c") else ty / 2 if y in ("b", "d") else 0
        return (t / 2 + float(x) * w, v), sharp
    for part in spec.split("|"):
        part = part.strip()
        if part.startswith("@"):
            dots.append(pos(part[1:])[0])
            continue
        toks = part.split()
        closed = toks[-1] == "z"
        pts = [pos(x) for x in (toks[:-1] if closed else toks)]
        pts = [((x, y * ky), s) for (x, y), s in pts]
        p, n = pathops.Path(), len(pts)
        R = (.16 if a.corner == "sharp" else a.radius) * (.62 * max(w, .3 * h["x"]) if not box else box[0])

        def corner(i):
            (x, y), sharp = pts[i]
            if not closed and i in (0, n - 1):
                return None
            (x0, y0), (x1, y1) = pts[i - 1][0], pts[(i + 1) % n][0]
            d0, d1 = math.dist((x, y), (x0, y0)), math.dist((x, y), (x1, y1))
            r = 0 if sharp or not d0 or not d1 else min(R, d0 * .5, d1 * .5)
            if r < 1:
                return None
            return (x + (x0 - x) * r / d0, y + (y0 - y) * r / d0), (x, y), (x + (x1 - x) * r / d1, y + (y1 - y) * r / d1)
        for i in range(n):
            c = corner(i)
            if c is None:
                (p.moveTo if i == 0 else p.lineTo)(*pts[i][0])
            else:
                (p.moveTo if i == 0 else p.lineTo)(*c[0])
                if a.corner != "round":  # "sharp" keeps a small cut, or D and O would be the same
                    p.lineTo(*c[2])
                else:
                    k = .5523
                    (ax, ay), (cx, cy), (bx, by) = c
                    p.cubicTo(ax + (cx - ax) * k, ay + (cy - ay) * k, bx + (cx - bx) * k, by + (cy - by) * k, bx, by)
        if closed:
            p.close()
        cap = pathops.LineCap.ROUND_CAP if a.ends == "round" else pathops.LineCap.SQUARE_CAP
        join = pathops.LineJoin.ROUND_JOIN if a.ends == "round" else pathops.LineJoin.MITER_JOIN
        p.stroke(core or t, cap, join, 6)
        p.convertConicsToQuads()
        p.draw(body.getPen())
    clean(body)
    body = moved(body, sy=1 / ky)
    d = t * (.62 if a.ends == "round" else .56)
    for x, y in dots:
        if a.ends == "round" or a.corner == "round" and a.radius > .6:
            q, k = pathops.Path(), d * .7071
            q.moveTo(x + d, y)
            for i in range(1, 9):
                an, bn = math.pi / 4 * i, math.pi / 4 * (i - .5)
                q.quadTo(x + d / math.cos(math.pi / 8) * math.cos(bn), y + d / math.cos(math.pi / 8) * math.sin(bn), x + d * math.cos(an), y + d * math.sin(an))
            q.close()
        else:
            q = rect(x - d, y - d, x + d, y + d)
        body = joined(body, q)
    return body


def cmd_strokes(a):
    cap = 700
    h = {"c": cap, "x": cap * a.xheight, "d": -cap * .28}
    h["n"], h["m"] = h["x"] * .5, cap * .52
    if not 20 <= a.weight <= 230:
        sys.exit("--weight: between 20 (hairline) and 230 (very heavy)")
    letters = dict(LETTERS)
    if a.letters:
        try:
            for ch, (w, spec) in json.loads(Path(a.letters).read_text(encoding="utf-8")).items():
                letters[ch] = (w, spec)
        except (OSError, ValueError, TypeError) as e:
            sys.exit(f"--letters: a JSON file like {{\"A\": [1.08, \"0,b .5,c! 1,b\"]}} ({e})")
    unit = 430 * a.width
    shapes = {}
    for ch, (w, spec) in letters.items():
        W = w * unit
        t = a.weight * (.9 if ch.islower() else 1)
        try:
            p = outline(spec, a, W, h, t)
        except (ValueError, KeyError, IndexError) as e:
            sys.exit(f"Cannot read the lines of '{ch}': {spec} ({e})")
        # Square ends and pointed joins go past the lines of the type: trim them
        if a.ends == "flat" and ch not in ",;$¿&@":
            lo = h["d"] if re.search(r",d", spec) else 0
            hi = cap if ch.isupper() or ch.isdigit() or re.search(r",c", spec) else h["x"]
            p = clean(pathops.op(p, rect(-500, lo, 3000, hi + (.12 * t if "@" in spec else 0)), pathops.PathOp.INTERSECTION))
        shapes[ch] = p
        if ch == "i":
            shapes["ı"] = clean(pathops.op(p, rect(-500, -500, 3000, h["x"] + 1), pathops.PathOp.INTERSECTION))
    for ch in "“‘":  # opening quotes lean the other way
        if ch in shapes and ch not in (json.loads(Path(a.letters).read_text(encoding="utf-8")) if a.letters else {}):
            x0, _, x1, _ = shapes[ch].bounds
            shapes[ch] = moved(shapes[ch], dx=x0 + x1, sx=-1)
    marks = {}
    for m, (w, hh, spec) in MARKS.items():
        wide = max(unit, 400) if m == "tilde" else max(unit, 340)  # a cramped tilde turns into a blot
        marks[m] = outline(spec, a, 0, h, min(a.weight * (.56 if m == "tilde" else .74), 95), box=(w * wide, hh * h["x"]))
    if a.stencil:
        bridge = max(28, a.weight * .3)
        for ch, (lo, hi) in STENCIL.items():
            if ch in shapes:
                x0, y0, x1, y1 = shapes[ch].bounds
                x = (x0 + x1) / 2
                shapes[ch] = cut(shapes[ch], rect(x - bridge / 2, y0 + (y1 - y0) * lo - 5, x + bridge / 2, y0 + (y1 - y0) * hi + 5))
    if a.inline:
        for ch, (w, spec) in letters.items():
            spec = "|".join(s for s in spec.split("|") if "@" not in s)
            if spec and ch not in "“‘":
                line = outline(spec, a, w * unit, h, a.weight * (.9 if ch.islower() else 1), core=max(10, a.weight * .16))
                shapes[ch] = cut(shapes[ch], line)
                if ch == "i":
                    shapes["ı"] = cut(shapes["ı"], line)
    # Effects before the accents, so that "a" and "ã" carry the same marks
    clean_shapes = dict(shapes)
    shapes = {ch: effects(p, a, random.Random(f"{a.seed}{'i' if ch == 'ı' else ch}"), cap) for ch, p in shapes.items()}
    dry = argparse.Namespace(**{**vars(a), "drip": 0, "flare": 0})  # a dripping tilde would run into its letter
    marks = {m: effects(p, dry, random.Random(f"{a.seed}{m}"), cap) for m, p in marks.items()}
    accents(shapes, marks, h["x"], max(34, 74 - a.weight * .15), clean_shapes)
    ordinals(shapes, cap, h["x"], a.weight * .6)
    for ch, m in SPACING_MARKS.items():
        shapes[ch] = moved(marks[m], dy=h["x"] + 60 if m != "cedilla" else -marks[m].bounds[3])
    for ch in shapes:
        if a.bounce:
            shapes[ch] = bounce(shapes[ch], a.bounce, random.Random(f"{a.seed}{split(ch)[0] or ('i' if ch == 'ı' else ch)}"), cap)
    if a.slant:
        k = math.tan(math.radians(a.slant))
        shapes = {c: moved(p, skew=k) for c, p in shapes.items()}
    widths, shapes, pairs = space_out(shapes, cap, h["x"], (58 + 14 / max(.3, a.width)) * a.space * (1 if a.weight < 150 else .85))
    top = max(p.bounds[3] for c, p in shapes.items() if not empty(p) and c in "ÁÂÃÀÉÊÕ")
    low = max(-420, min(p.bounds[1] for c, p in shapes.items() if not empty(p) and (c.isalnum() if a.drip or a.bounce else c in "gpqçÇ")))
    save(a, shapes, widths, pairs, cap, h["x"], top + 20, low - 20)


def bend(p, fn, size=45):
    """Moves every point with fn(x, y), cutting long lines first so that they can curve."""
    q = pathops.Path()

    class Bend(BasePen):
        def _moveTo(self, z):
            q.moveTo(*fn(*z)); self.first = z

        def _lineTo(self, z):
            a = self._getCurrentPoint()
            n = max(1, round(math.dist(a, z) / size))
            for i in range(1, n + 1):
                q.lineTo(*fn(a[0] + (z[0] - a[0]) * i / n, a[1] + (z[1] - a[1]) * i / n))

        def _curveToOne(self, b, c, d):
            q.cubicTo(*fn(*b), *fn(*c), *fn(*d))

        def _qCurveToOne(self, b, c):
            q.quadTo(*fn(*b), *fn(*c))

        def _closePath(self):
            if self._getCurrentPoint() != self.first:
                self._lineTo(self.first)
            q.close()
    p.draw(Bend(None))
    return clean(q)


def effects(p, a, rnd, cap):
    if empty(p):
        return p
    x0, y0, x1, y1 = p.bounds
    cx = (x0 + x1) / 2
    if a.slice and y1 - y0 > cap * .3:  # a blade through the letter, and the top half slips
        y, k, far = cap * .43, .16, 4000
        def half(up):
            q, s = pathops.Path(), 1 if up else -1
            g = 9 * s
            q.moveTo(-far, y - far * k + g); q.lineTo(far, y + far * k + g); q.lineTo(far, y + far * k + far * s); q.lineTo(-far, y - far * k + far * s); q.close()
            return clean(pathops.op(p, clean(q), pathops.PathOp.INTERSECTION))
        slip = min(60, a.weight * .6)
        p = joined(moved(half(True), slip, slip * k), half(False))
    if a.flare:
        f = a.flare * .085
        p = bend(p, lambda x, y: (cx + (x - cx) * (1 + f * (.5 - y / cap)), y))
    if a.worn:
        p = wear(p, a.worn, a.weight, rnd, a.worn_size)
    if a.rough:  # short, uneven bites and splinters along the border
        r = a.rough * a.weight * .013
        def shake(x, y):
            return x + rnd.uniform(-r, r), y + rnd.uniform(-r, r)
        p = bend(p, shake, max(16, 46 - a.rough * 3))
    if a.drip:
        p = drip(p, a.drip, a.weight, rnd)
    return p


def bounce(p, level, rnd, cap):
    if empty(p):
        return p
    an, dy, s = math.radians(rnd.uniform(-1.3, 1.3) * level), rnd.uniform(-5, 5) * level, 1 + rnd.uniform(-.011, .011) * level
    c, z, cy, cx = math.cos(an) * s, math.sin(an) * s, cap * .35, (p.bounds[0] + p.bounds[2]) / 2
    return bend(p, lambda x, y: (cx + (x - cx) * c - (y - cy) * z, cy + dy + (x - cx) * z + (y - cy) * c), 1e9)


def drip(p, level, weight, rnd):
    """Drops that run down from the lowest border, each with its own length."""
    pen = Points(6)
    p.draw(pen)
    low = {}
    for x, y in pen.pts:
        k = round(x / 12)
        low[k] = min(low.get(k, 1e9), y)
    keys = sorted(low)
    drops, x, end = [p], keys[0] + 2, keys[-1] - 2
    while x <= end:
        if x in low and rnd.random() < .16 + level * .035:
            w = weight * rnd.uniform(.15, .27)
            flat = [low[k] for k in range(x - 1, x + 2) if k in low]
            if max(flat) - min(flat) < 14:  # only where the border is nearly flat
                top, size = max(flat), rnd.uniform(.25, 1) ** 2 * level * 36 + w
                q, cxx = pathops.Path(), x * 12
                q.moveTo(cxx - w * 2.1, top + 6); q.quadTo(cxx - w * .8, top, cxx - w * .62, top - size * .35)
                q.lineTo(cxx - w * .8, top - size); q.cubicTo(cxx - w * 1.15, top - size - w * 2.2, cxx + w * 1.15, top - size - w * 2.2, cxx + w * .8, top - size)
                q.lineTo(cxx + w * .62, top - size * .35); q.quadTo(cxx + w * .8, top, cxx + w * 2.1, top + 6)
                q.lineTo(cxx + w * 1.2, top + weight * .3); q.lineTo(cxx - w * 1.2, top + weight * .3); q.close()
                drops.append(clean(q))
                x += round(w * 2.4 / 12)
        x += rnd.randint(2, 5)
    return joined(*drops)


def wear(p, level, weight, rnd, size=1):
    """Scratches and chips, the same on every run with the same --seed. Bigger ones come in smaller number, so small text shows them without dissolving."""
    if empty(p):
        return p
    x0, y0, x1, y1 = p.bounds
    holes = pathops.Path()
    for _ in range(round(level * (x1 - x0) * (y1 - y0) / 42000 / size)):
        x, y, r = rnd.uniform(x0, x1), rnd.uniform(y0, y1), rnd.uniform(.05, .16) * weight * size
        long = rnd.random() < .3
        pts = [(x + math.cos(i / 7 * math.tau) * r * rnd.uniform(.5, 1.2) * (2.6 if long else 1), y + math.sin(i / 7 * math.tau) * r * rnd.uniform(.4, 1.2) * (.45 if long else 1)) for i in range(7)]
        q = pathops.Path()
        q.moveTo(*pts[0])
        for z in pts[1:]:
            q.lineTo(*z)
        q.close()
        clean(q).draw(holes.getPen())
    return cut(p, clean(holes)) if not empty(holes) else p


# ---------- pixel ----------
def read_pixels(path, into):
    names = {"acute", "grave", "circumflex", "tilde", "dieresis", "cedilla"}
    for n, line in enumerate(Path(path).read_text(encoding="utf-8").splitlines(), 1):
        if not line.strip() or line.startswith("##"):
            continue
        key, *rows = line.split()
        if len(key) > 1 and key not in names or not rows or any(set(r) - set("#.") for r in rows):
            sys.exit(f"{path}, line {n}: write the character, then rows made of # and . separated by spaces")
        wide = max(map(len, rows))
        if any(len(r) != wide for r in rows):
            sys.exit(f"{path}, line {n}: the rows of '{key}' have different lengths")
        if len(rows) > 9:
            sys.exit(f"{path}, line {n}: '{key}' has {len(rows)} rows; the limit is 9 (7 above the baseline, 2 below)")
        into[key] = rows
    return into


def cmd_pixel(a):
    global UPM
    UPM = 1200
    px, cap_rows = 100, 7
    g = read_pixels(HERE.parent / "assets" / "pixel-base.txt", {})
    if a.drawing:
        read_pixels(a.drawing, g)
    marks = {k: g.pop(k) for k in list(g) if len(k) > 1}

    def bitmap(rows, top=cap_rows):
        return {(x, top - 1 - y) for y, r in enumerate(rows) for x, c in enumerate(r) if c == "#"}
    bits = {ch: bitmap(rows) for ch, rows in g.items()}
    for ch in ACCENTED:
        base, mark = split(ch)
        if ch in bits or base not in bits or mark not in marks:
            continue
        b = {p for p in bits[base] if not (base == "i" and p[1] >= 6)}
        m = bitmap(marks[mark], 0)
        w, mw = max(x for x, _ in b) + min(x for x, _ in b), max(x for x, _ in m)
        dx = math.ceil((w - mw) / 2)
        top = max(y for _, y in b)
        if mark == "cedilla":
            dy = -1 - max(y for _, y in m)
        else:
            dy = top + 2 - min(y for _, y in m)
        bits[ch] = b | {(x + dx, y + dy) for x, y in m}
    shapes, widths = {}, {}
    for ch, b in bits.items():
        x0 = min(x for x, _ in b)
        b = {(x - x0, y) for x, y in b}
        if a.wide:
            b = {(2 * x + i, y) for x, y in b for i in (0, 1)}
        if a.bold:
            b |= {(x + 1, y) for x, y in b}
        w = max(x for x, _ in b) + 1
        p = pathops.Path()
        for x, y in b:
            rect(x * px, y * px, (x + 1) * px, (y + 1) * px).draw(p.getPen())
        shapes[ch], widths[ch] = clean(p), (w + 1) * px
    d = max(widths[c] for c in "0123456789")
    for c in "0123456789":
        widths[c] = d
    widths[" "] = 4 * px if not a.wide else 7 * px
    shapes[" "] = pathops.Path()
    print(f"native size: {UPM // px} px. Use it and whole multiples ({UPM // px * 2}, {UPM // px * 3}...), with no smoothing")
    save(a, shapes, widths, [], cap_rows * px, 5 * px, 10 * px, -2 * px)


# ---------- drawing ----------
SHEET = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.,!?:;-'\"()/&%$´`^~¨¸"
COLS, CELL, MARGIN = 10, 200, 110
BASE, XLINE, CAPLINE = 142, 82, 42  # heights inside a cell


def sheet_size():
    rows = math.ceil(len(SHEET) / COLS)
    return COLS * CELL + 2 * MARGIN, rows * CELL + 2 * MARGIN


def cmd_template(a):
    import cv2
    W, H = sheet_size()
    im = np.full((H, W, 3), 255, np.uint8)
    for x, y in ((30, 30), (W - 80, 30), (30, H - 80), (W - 80, H - 80)):
        cv2.rectangle(im, (x, y), (x + 50, y + 50), (0, 0, 0), -1)
    soft = (255, 226, 190)  # light blue: vanishes when reading the photo
    for i, ch in enumerate(SHEET):
        x, y = MARGIN + i % COLS * CELL, MARGIN + i // COLS * CELL
        cv2.rectangle(im, (x, y), (x + CELL, y + CELL), soft, 2)
        for yy in (BASE, XLINE, CAPLINE):
            cv2.line(im, (x + 10, y + yy), (x + CELL - 10, y + yy), soft, 1)
        label = {"´": "acute", "¨": "2 dots", "¸": "cedilla"}.get(ch, ch)
        cv2.putText(im, label, (x + 8, y + 24), cv2.FONT_HERSHEY_SIMPLEX, .6, (255, 190, 130), 1, cv2.LINE_AA)
    out = Path(a.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    ok, buf = cv2.imencode(".png", im)
    out.write_bytes(buf.tobytes())
    print(f"wrote {out}. Draw each letter in black inside its box, standing on the lowest line. Keep the 4 black squares in the photo.")


def flatten_photo(im):
    """Finds the 4 black squares and straightens the page."""
    import cv2
    W, H = sheet_size()
    gray = cv2.cvtColor(im, cv2.COLOR_BGR2GRAY)
    small = max(gray.shape) / 1600
    g = cv2.resize(gray, None, fx=1 / small, fy=1 / small, interpolation=cv2.INTER_AREA) if small > 1 else gray
    small = max(1, small)
    bw = cv2.adaptiveThreshold(cv2.GaussianBlur(g, (5, 5), 0), 255, cv2.ADAPTIVE_THRESH_MEAN_C, cv2.THRESH_BINARY_INV, 101 if min(g.shape) > 200 else 51, 18)
    found = []
    for c in cv2.findContours(bw, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_SIMPLE)[0]:
        area = cv2.contourArea(c)
        (cx, cy), (w, h), _ = cv2.minAreaRect(c)
        if area > g.size * .00008 and w and h and .7 < w / h < 1.4 and area > .85 * w * h:
            found.append((cx * small, cy * small, area))
    hh, ww = gray.shape
    corners = []
    for tx, ty in ((0, 0), (ww, 0), (0, hh), (ww, hh)):
        near = [f for f in found if abs(f[0] - tx) < ww * .4 and abs(f[1] - ty) < hh * .4]
        if not near:
            sys.exit("Could not find the 4 black squares. Take the photo from above, with the whole page, even light and no shadow over the corners.")
        corners.append(min(near, key=lambda f: math.dist(f[:2], (tx, ty)))[:2])
    to = [(55, 55), (W - 55, 55), (55, H - 55), (W - 55, H - 55)]
    M = cv2.getPerspectiveTransform(np.float32(corners), np.float32([(x * 2, y * 2) for x, y in to]))
    return cv2.warpPerspective(im, M, (W * 2, H * 2), flags=cv2.INTER_LINEAR, borderValue=(255, 255, 255))


def trace_cell(ink, smooth, scale):
    """Contours of the drawing as smooth curves, y upwards from the baseline."""
    import cv2
    p = pathops.Path()
    contours, tree = cv2.findContours(ink, cv2.RETR_CCOMP, cv2.CHAIN_APPROX_NONE)
    for c, (_, _, _, parent) in zip(contours, tree[0] if tree is not None else []):
        if cv2.contourArea(c) < 60:
            continue
        pts = c[:, 0, :].astype(float)
        k = max(1, int(round(3 * smooth)))
        if len(pts) > 6 * k:
            ker = np.ones(2 * k + 1) / (2 * k + 1)
            wrap = np.vstack([pts[-k:], pts, pts[:k]])
            pts = np.stack([np.convolve(wrap[:, i], ker, "valid") for i in (0, 1)], 1)
        pts = cv2.approxPolyDP(pts.astype(np.float32)[:, None], .8 + .5 * smooth, True)[:, 0]
        if len(pts) < 3:
            continue
        q, n = pathops.Path(), len(pts)
        pt = lambda v: (float(v[0]) * scale, (BASE * 2 - float(v[1])) * scale)
        mid = lambda i: (pts[i % n] + pts[(i + 1) % n]) / 2
        q.moveTo(*pt(mid(-1)))
        for i in range(n):
            u, v = pts[i] - pts[i - 1], pts[(i + 1) % n] - pts[i]
            turn = np.dot(u, v) / (np.linalg.norm(u) * np.linalg.norm(v) + 1e-6)
            if turn < .35:  # a real corner stays a corner
                q.lineTo(*pt(pts[i])); q.lineTo(*pt(mid(i)))
            else:
                q.quadTo(*pt(pts[i]), *pt(mid(i)))
        q.close()
        clean(q)
        p = joined(p, q) if parent < 0 else cut(p, q)
    return p


def cmd_trace(a):
    import cv2
    raw = np.fromfile(a.photo, np.uint8) if Path(a.photo).is_file() else sys.exit(f"File not found: {a.photo}")
    im = cv2.imdecode(raw, cv2.IMREAD_COLOR)
    if im is None:
        sys.exit("This file is not an image that can be read. Use JPG or PNG.")
    page = flatten_photo(im)
    gray = cv2.cvtColor(page, cv2.COLOR_BGR2GRAY)
    paper = cv2.medianBlur(cv2.dilate(gray, np.ones((31, 31))), 31).astype(float)
    norm = np.clip(gray / np.maximum(paper, 1) * 255, 0, 255).astype(np.uint8)
    ink = cv2.threshold(cv2.GaussianBlur(norm, (5, 5), 0), a.ink, 255, cv2.THRESH_BINARY_INV)[1]
    scale = 700 / (2 * (BASE - CAPLINE))
    shapes, marks, blank = {}, {}, []
    for i, ch in enumerate(SHEET):
        x, y = (MARGIN + i % COLS * CELL) * 2, (MARGIN + i // COLS * CELL) * 2
        cell = ink[y + 8:y + CELL * 2 - 8, x + 8:x + CELL * 2 - 8].copy()
        cell = cv2.copyMakeBorder(cell, 8, 8, 8, 8, cv2.BORDER_CONSTANT, value=0)
        p = trace_cell(cell, a.smooth, scale)
        if empty(p):
            blank.append(ch)
            continue
        kind = {"´": "acute", "`": "grave", "^": "circumflex", "~": "tilde", "¨": "dieresis", "¸": "cedilla"}.get(ch)
        if kind:
            marks[kind] = p
        else:
            shapes[ch] = p
    if len(shapes) < 10:
        sys.exit(f"Only {len(shapes)} drawings found. Use a darker pen, or raise --ink (now {a.ink}).")
    if blank:
        print("empty boxes: " + " ".join(blank))
    for need, src in (("grave", "acute"), ("acute", "grave")):
        if need not in marks and src in marks:
            x0, _, x1, _ = marks[src].bounds
            marks[need] = moved(marks[src], dx=x0 + x1, sx=-1)
    tops = [shapes[c].bounds[3] for c in "xzvnuaeo" if c in shapes]
    xh = float(np.median(tops)) if tops else 420
    cap = float(np.median([shapes[c].bounds[3] for c in "HEXTIZ" if c in shapes] or [700]))
    if "i" in shapes:
        parts = [c for c in shapes["i"].contours]
        body = pathops.Path()
        for c in parts:
            if c.bounds[1] < xh * .6:
                c.draw(body.getPen())
        shapes["ı"] = clean(body) if len(parts) > 1 else shapes["i"]
    small = {k: (moved(m, sx=.8, sy=.8) if m.bounds[2] - m.bounds[0] > 260 else m) for k, m in marks.items()}
    accents(shapes, small, xh, 45)
    stem = 40
    ordinals(shapes, cap, xh, stem)
    if "-" in shapes:
        x0, y0, x1, y1 = shapes["-"].bounds
        for ch, k in (("–", 1.5), ("—", 2.4)):
            shapes[ch] = moved(shapes["-"], sx=k)
    if "." in shapes:
        d = shapes["."]
        gap = (d.bounds[2] - d.bounds[0]) * 2
        shapes["…"] = joined(d, moved(d, gap), moved(d, 2 * gap))
        shapes["•"] = moved(d, dy=xh * .5, sx=1.6, sy=1.6)
    if "'" in shapes:
        q = shapes["'"]
        gap = (q.bounds[2] - q.bounds[0]) + 70
        shapes["’"] = shapes["‘"] = q
        shapes["”"] = shapes["“"] = joined(q, moved(q, gap))
    if "o" in shapes:
        o = moved(shapes["o"], sx=.55, sy=.55)
        shapes["°"] = moved(o, dy=cap - o.bounds[3])
    if "C" in shapes and "-" in shapes:
        c, b = shapes["C"], shapes["-"]
        s = (c.bounds[2] - c.bounds[0]) * .75 / max(1, b.bounds[2] - b.bounds[0])
        bar = moved(b, sx=s)
        dx = c.bounds[0] - bar.bounds[0] - 50
        my = (c.bounds[1] + c.bounds[3]) / 2 - (bar.bounds[1] + bar.bounds[3]) / 2
        shapes["€"] = joined(c, moved(bar, dx, my + 60), moved(bar, dx, my - 60))
    widths, shapes, pairs = space_out(shapes, cap, xh, 62 * a.space)
    hi = max(p.bounds[3] for p in shapes.values() if not empty(p))
    lo = min(p.bounds[1] for p in shapes.values() if not empty(p))
    save(a, shapes, widths, pairs, cap, xh, min(hi, 1250) + 10, max(lo, -500) - 10)


# ---------- missing accents ----------
OPEN = ("open font license", "openfontlicense", "scripts.sil.org/ofl", "apache")


def cmd_complete(a):
    try:
        f = TTFont(a.font)
    except (OSError, TTLibError) as e:
        sys.exit(f"Cannot open {a.font}: {e}")
    nm = lambda i: (f["name"].getDebugName(i) or "")
    lic = " ".join(nm(i) for i in (0, 13, 14)).lower()
    if not any(k in lic for k in OPEN):
        sys.exit("No open license found inside this font, so it is not changed here. Ask who made it, or see whether the contract allows changes.")
    if "glyf" not in f:
        sys.exit("This font has PostScript outlines (OTF). Use its TTF version.")
    if "fvar" in f:
        sys.exit("This is a variable font. First cut a fixed weight: uvx --from fonttools fonttools varLib.instancer FONT.ttf wght=400")
    old = nm(16) or nm(1)
    if a.name.lower().replace(" ", "") == old.lower().replace(" ", ""):
        sys.exit("Give the changed font a new name: the license may reserve the old one, and two fonts with one name clash.")
    cmap, gs, upm = f.getBestCmap(), f.getGlyphSet(), f["head"].unitsPerEm

    def shape(ch=None, name=None):
        name = name or cmap.get(ord(ch))
        if not name:
            return None
        rec, p = DecomposingRecordingPen(gs), pathops.Path()
        gs[name].draw(rec); rec.replay(p.getPen())
        return clean(p)
    want = a.add or "".join(c for c in ACCENTED + "ºª" if ord(c) not in cmap)
    if not want:
        sys.exit("This font already has every accent this skill builds. Use --add to name one.")
    xh, cap = (shape(c).bounds[3] if ord(c) in cmap else upm * d for c, d in (("x", .5), ("H", .7)))
    H = shape("l") or shape("I")
    stem = min(H.bounds[2] - H.bounds[0], upm * .16) if H else upm * .08
    where = {"acute": "´\u0301", "grave": "`\u0300", "circumflex": "^\u0302ˆ", "tilde": "\u0303˜~", "dieresis": "¨\u0308", "cedilla": "¸\u0327"}

    def mark(kind):
        # Best source: an accented letter of this very font
        for ch in ACCENTED:
            b, m = split(ch)
            if m == kind and ord(ch) in cmap and b not in "ij" and ord(b) in cmap:
                p, base = shape(ch), shape(b)
                q = pathops.Path()
                lim = base.bounds[3] + 1 if kind != "cedilla" else None
                parts = [c for c in p.contours if (c.bounds[1] >= lim if lim else c.bounds[3] < base.bounds[1] + stem)]
                for c in parts:
                    c.draw(q.getPen())
                if parts:
                    return clean(q), f"taken from {ch}"
        for ch in where[kind]:
            if ord(ch) in cmap and ch not in "^~":
                p = shape(ch)
                if not empty(p):
                    return p, "from the font's own mark"
        w, hh, spec = MARKS[kind]
        n = argparse.Namespace(contrast=1, corner="round", radius=.4, ends="flat")
        return outline(spec, n, 0, {"c": cap, "x": xh}, stem * .7, box=(w * upm * .43, hh * xh)), "drawn by the skill: look at it closely"
    added, cannot = [], []
    order, glyf, hmtx = f.getGlyphOrder(), f["glyf"], f["hmtx"]
    cache = {}
    for ch in dict.fromkeys(want):
        base, kind = split(ch)
        if ch in "ºª" and ord("oa"["ºª".index(ch)]) in cmap:
            tmp = {"oa"["ºª".index(ch)]: shape("oa"["ºª".index(ch)])}
            ordinals(tmp, cap, xh, stem * .6)
            p, wd, how = tmp[ch], None, "reduced from the letter: a bit thinner than the rest"
        elif base and ord(base) in cmap:
            b = shape("ı") if base == "i" and ord("ı") in cmap else shape(base)
            if base == "i" and ord("ı") not in cmap:
                q = pathops.Path()
                for c in b.contours:
                    if c.bounds[1] < xh * .6:
                        c.draw(q.getPen())
                b = clean(q)
            m, how = cache.setdefault(kind, mark(kind))
            tmp = {"ı" if base == "i" else base: b, base: b}
            accents(tmp, {kind: m}, xh, upm * .05)
            p, wd = tmp[ch], hmtx[cmap[ord(base)]][0]
        else:
            cannot.append(ch)
            continue
        name = gname(ch)
        if name in order and ord(ch) not in cmap:
            name += ".new"
        pen = TTGlyphPen(None); p.draw(Cu2QuPen(pen, .8))
        g = pen.glyph(round=round)
        if name not in order:
            order.append(name)
        glyf[name] = g
        g.recalcBounds(glyf)
        x0, _, x1, _ = p.bounds
        hmtx[name] = (wd or round(x1 + max(x0, 0)), g.xMin)
        for t in f["cmap"].tables:
            if t.isUnicode():
                t.cmap[ord(ch)] = name
        added.append((ch, how))
        if "vmtx" in f:
            f["vmtx"][name] = f["vmtx"][cmap.get(ord(base or "o"), order[1])]
    if not added:
        sys.exit(f"Nothing to add. This skill builds accents, º and ª, not {' '.join(cannot)}.")
    f.setGlyphOrder(order)
    f["maxp"].numGlyphs = len(order)
    for t in ("DSIG", "hdmx", "LTSH", "VDMX"):
        if t in f:
            del f[t]
    ps = re.sub(r"[^A-Za-z0-9-]", "", unicodedata.normalize("NFKD", a.name))
    style = nm(17) or nm(2) or "Regular"
    for i, v in {1: a.name if style in ("Regular", "Bold", "Italic", "Bold Italic") else f"{a.name} {style}", 3: f"{a.name} {time.strftime('%Y')}", 4: a.name if style == "Regular" else f"{a.name} {style}", 6: f"{ps}-{style.replace(' ', '')}", 16: a.name, 17: style, 18: None, 21: None, 22: None, 25: None}.items():
        f["name"].removeNames(nameID=i)
        if v and i not in (16, 17):
            f["name"].setName(v, i, 3, 1, 0x409); f["name"].setName(v, i, 1, 0, 0)
    who = f" by {a.author}" if a.author else ""
    note = f"{nm(0)} Changed in {time.strftime('%Y')}{who}: added {' '.join(c for c, _ in added)}. Based on {old}."
    f["name"].removeNames(nameID=0)
    f["name"].setName(note, 0, 3, 1, 0x409)
    if "OS/2" in f:
        top = max(glyf[f.getBestCmap()[ord(c)]].yMax for c, _ in added)
        f["OS/2"].usWinAscent = max(f["OS/2"].usWinAscent, top)
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    to = out / f"{ps}-{style.replace(' ', '')}.ttf"
    f.save(to)
    print(f"wrote {to}")
    for ch, how in added:
        print(f"  {ch}  {how}")
    if cannot:
        print(f"not built: {' '.join(cannot)}. Only accents, º and ª")
    print(f"The license is still the one of {old}: ship its text with this file, and do not sell the font by itself")
    proof(to, out, a, " ".join(c for c, _ in added))


# ---------- proof ----------
def proof(font, out, a, text=""):
    text = getattr(a, "text", None) or text
    name = html.escape(TTFont(font)["name"].getDebugName(4) or "Font")
    big = html.escape(text or "Ação às três da manhã")
    rows = ["ABCDEFGHIJKLMNOPQRSTUVWXYZ", "abcdefghijklmnopqrstuvwxyz", "0123456789 R$ 1.250,90", "ÁÀÂÃ ÉÊ Í ÓÔÕ ÚÜ Ç áàâã éê í óôõ úü ç", "“aspas” ‘simples’ – — … ! ? & % @ # ( ) [ ] / + = 1ª 2º 30° €", "AVATAR Tomo Você LTDA Yakult Fazer Toque P.A. rio", "HHOHOO nnonoo HaHeHo", "Il1 O0 rn m cl d"]
    words = "Sucata Onda Início Força Não há munição Reparar Missão Próxima Avó Chão Pão Coração Última Prêmio Água Trânsito"
    page = f"""<!doctype html><html lang="pt-BR"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>{name}</title><style>
@font-face{{font-family:P;src:url('{Path(font).name}')}}body{{margin:0;padding:24px;background:#fff;color:#111;font-family:P,monospace}}h1{{font-weight:400;font-size:72px;line-height:1.25;margin:0 0 20px}}p{{font-size:34px;line-height:1.45;margin:0 0 8px;overflow-wrap:anywhere}}
.s p{{font-size:var(--z)}}.k{{background:#111;color:#fff;padding:20px;margin-top:20px}}</style><h1>{big}</h1>{''.join(f'<p>{html.escape(r)}</p>' for r in rows)}<div class="k"><p>{words}</p></div>
<div class="s" style="--z:24px"><p>{words}</p></div><div class="s" style="--z:16px"><p>{words}</p></div></html>"""
    (Path(out) / "proof.html").write_text(page, encoding="utf-8")
    print(f"wrote {Path(out) / 'proof.html'}: open it and look at every letter before delivering")


def cmd_proof(a):
    Path(a.out).mkdir(parents=True, exist_ok=True)
    src, to = Path(a.font), Path(a.out) / Path(a.font).name
    if not src.is_file():
        sys.exit(f"File not found: {src}")
    if src.resolve() != to.resolve():
        to.write_bytes(src.read_bytes())
    proof(to, a.out, a)


def main():
    for s in (sys.stdout, sys.stderr):
        s.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)

    def cmd(n, named=True):
        s = sub.add_parser(n)
        s.add_argument("--out", required=True)
        if named:
            s.add_argument("--name", required=True); s.add_argument("--author"); s.add_argument("--license", choices=("private", "ofl"), default="private")
        return s
    s = cmd("strokes")
    s.add_argument("--weight", type=float, default=110); s.add_argument("--width", type=float, default=1); s.add_argument("--xheight", type=float, default=.72)
    s.add_argument("--contrast", type=float, default=1, help="horizontal strokes compared with vertical ones")
    s.add_argument("--corner", choices=("round", "sharp", "cut"), default="round"); s.add_argument("--radius", type=float, default=.5)
    s.add_argument("--ends", choices=("flat", "round"), default="flat"); s.add_argument("--slant", type=float, default=0); s.add_argument("--space", type=float, default=1)
    s.add_argument("--stencil", action="store_true"); s.add_argument("--inline", action="store_true"); s.add_argument("--slice", action="store_true"); s.add_argument("--worn", type=float, default=0); s.add_argument("--worn-size", type=float, default=1); s.add_argument("--rough", type=float, default=0); s.add_argument("--drip", type=float, default=0); s.add_argument("--bounce", type=float, default=0); s.add_argument("--flare", type=float, default=0); s.add_argument("--seed", type=int, default=1); s.add_argument("--letters")
    s = cmd("pixel"); s.add_argument("--drawing"); s.add_argument("--bold", action="store_true"); s.add_argument("--wide", action="store_true")
    cmd("template", False)
    s = cmd("trace"); s.add_argument("photo"); s.add_argument("--smooth", type=float, default=1); s.add_argument("--space", type=float, default=1); s.add_argument("--ink", type=int, default=140)
    s = cmd("complete"); s.add_argument("font"); s.add_argument("--add")
    s = cmd("proof", False); s.add_argument("font"); s.add_argument("--text")
    a = p.parse_args()
    globals()["cmd_" + a.cmd](a)


if __name__ == "__main__":
    main()
