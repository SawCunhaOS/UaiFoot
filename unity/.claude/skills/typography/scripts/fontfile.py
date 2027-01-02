"""Reads what matters from a TTF, OTF or WOFF file. Standard library only. WOFF2 needs brotli, so it is refused."""
import struct, zlib

ACCENTS = "áàâãéêíóôõúüçÁÀÂÃÉÊÍÓÔÕÚÜÇ"
MARKS = "“”‘’–—…€ºª°•"
# How often each letter shows up in Portuguese text, in percent, rounded. Used only to average widths
FREQ = dict(zip("aeosrindmutclpvgqbfhzjx ", (14.6, 12.6, 10.7, 7.8, 6.5, 6.2, 5.1, 5, 4.7, 4.6, 4.3, 3.9, 2.8, 2.5, 1.7, 1.3, 1.2, 1, 1, 1.3, .5, .4, .2, 17)))


def u16(b, o): return struct.unpack_from(">H", b, o)[0]
def s16(b, o): return struct.unpack_from(">h", b, o)[0]
def u32(b, o): return struct.unpack_from(">I", b, o)[0]


def tables(d):
    sig, out = d[:4], {}
    if sig == b"wOF2":
        raise ValueError("WOFF2 cannot be read without extra packages. Check the TTF or OTF it came from.")
    if sig == b"wOFF":
        for i in range(u16(d, 12)):
            tag, off, clen, olen = struct.unpack_from(">4sIII", d, 44 + 20 * i)
            raw = d[off:off + clen]
            out[tag.decode("latin1")] = zlib.decompress(raw) if clen < olen else raw
        return out
    if sig not in (b"\0\1\0\0", b"OTTO", b"true", b"ttcf"):
        raise ValueError("not a TTF, OTF or WOFF font")
    base = u32(d, 12) if sig == b"ttcf" else 0
    for i in range(u16(d, base + 4)):
        tag, _, off, ln = struct.unpack_from(">4sIII", d, base + 12 + 16 * i)
        out[tag.decode("latin1")] = d[off:off + ln]
    return out


def cmap(t):
    """{code point: glyph}"""
    m = {}
    for i in range(u16(t, 2)):
        pid, eid, off = struct.unpack_from(">HHI", t, 4 + 8 * i)
        if not (pid == 0 or (pid == 3 and eid in (1, 10))):
            continue
        fmt = u16(t, off)
        if fmt == 4:
            n = u16(t, off + 6) // 2
            ends = off + 14; starts = ends + 2 * n + 2; deltas = starts + 2 * n; ranges = deltas + 2 * n
            for s in range(n):
                end, start = u16(t, ends + 2 * s), u16(t, starts + 2 * s)
                delta, ro = u16(t, deltas + 2 * s), u16(t, ranges + 2 * s)
                for c in range(start, min(end, 0xFFFE) + 1):
                    if ro:
                        p = ranges + 2 * s + ro + 2 * (c - start)
                        g = u16(t, p) if p + 2 <= len(t) else 0
                        g = (g + delta) & 0xFFFF if g else 0
                    else:
                        g = (c + delta) & 0xFFFF
                    if g:
                        m[c] = g
        elif fmt == 12:
            for k in range(u32(t, off + 12)):
                a, b, g = struct.unpack_from(">III", t, off + 16 + 12 * k)
                if a <= b <= 0x10FFFF:
                    m.update({c: g + c - a for c in range(a, b + 1) if g + c - a})
    return m


def names(t):
    count, store, best = u16(t, 2), u16(t, 4), {}
    for i in range(count):
        pid, _, lang, nid, ln, off = struct.unpack_from(">6H", t, 6 + 12 * i)
        if pid not in (0, 1, 3):
            continue
        text = t[store + off:store + off + ln].decode("mac_roman" if pid == 1 else "utf-16-be", "replace")
        rank = 0 if (pid == 3 and lang == 0x409) else 1 if pid != 1 else 2
        if nid not in best or rank < best[nid][0]:
            best[nid] = (rank, text)
    return {k: " ".join(v.split()) for k, (_, v) in best.items()}


def features(t):
    fl = u16(t, 6)
    return {t[fl + 2 + 6 * i:fl + 6 + 6 * i].decode("latin1") for i in range(u16(t, fl))}


def inspect(path, text=""):
    with open(path, "rb") as f:
        raw = f.read()
    try:
        T = tables(raw)
        n, m, upm = names(T["name"]), cmap(T["cmap"]), u16(T["head"], 18)
        hhea, hmtx = T["hhea"], T["hmtx"]
    except (KeyError, struct.error, zlib.error) as e:
        raise ValueError(f"damaged or unusual font file ({e})")
    count = u16(hhea, 34)

    def width(ch):
        g = m.get(ord(ch), 0)
        return u16(hmtx, 4 * min(g, count - 1)) / upm

    def box(ch):
        """(yMin, yMax, xMin, xMax) of the drawing, or None. Only TrueType outlines store it."""
        g = m.get(ord(ch))
        if g is None or "glyf" not in T:
            return None
        long = s16(T["head"], 50)
        a, b = ((u32(T["loca"], 4 * g), u32(T["loca"], 4 * g + 4)) if long else (2 * u16(T["loca"], 2 * g), 2 * u16(T["loca"], 2 * g + 2)))
        return tuple(s16(T["glyf"], a + o) / upm for o in (4, 8, 2, 6)) if b > a else None

    def bar(ch):
        """True when the letter is a bare upright bar: one contour, four points."""
        g = m.get(ord(ch))
        if g is None or "glyf" not in T or not box(ch):
            return False
        long = s16(T["head"], 50)
        a = u32(T["loca"], 4 * g) if long else 2 * u16(T["loca"], 2 * g)
        lo, hi, left, right = box(ch)
        return s16(T["glyf"], a) == 1 and u16(T["glyf"], a + 10) <= 7 and right - left < 0.3 * (hi - lo) and lo > -0.02

    r = {"family": n.get(16) or n.get(1), "copyright": n.get(0, ""), "license": n.get(13, ""), "license_url": n.get(14, ""),
         "missing": "".join(c for c in dict.fromkeys(ACCENTS + MARKS + "".join(text.split())) if ord(c) not in m), "kb": max(1, len(raw) // 1024),
         "metrics": [round(s16(hhea, o) / upm, 4) for o in (4, 6, 8)],
         "avg": round(sum(width(c) * f for c, f in FREQ.items()) / sum(FREQ.values()), 4),
         "zero": round(width("0"), 4), "even_digits": max(map(width, "0123456789")) - min(map(width, "0123456789")) < 0.002,
         "tnum": "GSUB" in T and "tnum" in features(T["GSUB"]), "axes": {}, "weight": None, "embedding": 0}
    x, cap, up, down = box("x"), box("X"), [box(c) for c in "bdhkl"], [box(c) for c in "gpqy"]
    if x and cap and all(up) and all(down):
        r["x"], r["cap"] = round(x[1], 3), round(cap[1], 3)
        r["body"] = round(max(b[1] for b in up) - min(b[0] for b in down), 3)
        r["caps_only"] = all(box(c.lower())[1] > 0.93 * box(c)[1] for c in "AEMRX")
        tall, low = [box(c) for c in "ÁÂÃÉÕ"], [box(c) for c in "gpçÇ"]
        if all(tall) and all(low):  # from the top of an accented capital to the bottom of the line above it
            r["span"] = round(max(b[1] for b in tall) - min(b[0] for b in low), 3)
        # Pixel fonts sit on a coarse grid: the size at which one font pixel is one screen pixel
        edges = [v for c in "abdeghknopstuxyzABEHMOPRSTX0123456789" for v in box(c) or ()]
        r["grid"] = next((n for n in range(5, 33) if all(abs(v * n - round(v * n)) < 0.03 for v in edges)), 0)
    r["alike"] = bar("I") and bar("l")
    if "OS/2" in T:
        o = T["OS/2"]
        r["weight"], r["embedding"] = u16(o, 4), u16(o, 8)
        if "x" not in r and u16(o, 0) >= 2 and len(o) >= 90 and s16(o, 86) > 0:
            r["x"], r["cap"] = round(s16(o, 86) / upm, 3), round(s16(o, 88) / upm, 3)
            r["caps_only"] = False
    if "fvar" in T:
        v = T["fvar"]; off, cnt, size = u16(v, 4), u16(v, 8), u16(v, 10)
        for i in range(cnt):
            lo, _, hi = (z / 65536 for z in struct.unpack_from(">3i", v, off + i * size + 4))
            r["axes"][v[off + i * size:off + i * size + 4].decode("latin1")] = [round(lo), round(hi)]
    return r
