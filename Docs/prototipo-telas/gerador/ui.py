"""Mini layout flex -> SVG para os protótipos do UaiFoot (descartável)."""
from xml.sax.saxutils import escape

BG = "#0f1512"; SURF = "#17201b"; SURF2 = "#1e2a23"; SURF3 = "#25342b"
BORDER = "#2a3830"; SOFT = "#22302a"; TEXT = "#e8efea"; MUTED = "#9fb0a5"
ACC = "#4ade80"; AMBER = "#f5b841"; RED = "#f87171"; BLUE = "#93c5fd"; PURPLE = "#c4b5fd"
HOME = "#2563eb"; AWAY = "#eab308"
FONT = "Inter"
MIN_TEXT = 11  # piso de legibilidade (NFR-5)
_uid = [0]


def dim(c, a):
    """Cor com alfa (hex de 2 dígitos)."""
    return c + format(int(a * 255), "02x")


def text_w(s, size, weight):
    w = 0.0
    for ch in s:
        if ch in " ":
            w += 0.27
        elif ch in "il.,:;'|!·":
            w += 0.26
        elif ch in "mwMW":
            w += 0.85
        elif ch.isupper():
            w += 0.66
        elif ch.isdigit():
            w += 0.58
        else:
            w += 0.53
    return w * size * (1.06 if weight >= 600 else 1.0)


class Node:
    w = None  # None = hug, 'fill', ou número
    h = None
    grow = 0

    def measure(self):
        return 0, 0


class Text(Node):
    def __init__(self, s, size=13, weight=400, color=TEXT, w=None, align="l", ls=0, upper=False, h=None, deco=False):
        self.s = s.upper() if upper else s
        if not deco and size < MIN_TEXT:
            size = MIN_TEXT
        self.size, self.weight, self.color, self.w, self.align, self.ls = size, weight, color, w, align, ls
        self.h = h

    def measure(self):
        lines = self.s.split("\n")
        tw = max(text_w(l, self.size, self.weight) + self.ls * len(l) for l in lines)
        return tw, self.size * 1.35 * len(lines)

    def svg(self, x, y, w, h, out):
        lines = self.s.split("\n")
        lh = self.size * 1.35
        top = y + (h - lh * len(lines)) / 2
        anchor = {"l": "start", "c": "middle", "r": "end"}[self.align]
        tx = {"l": x, "c": x + w / 2, "r": x + w}[self.align]
        for i, l in enumerate(lines):
            by = top + i * lh + self.size * 1.0
            ls = f' letter-spacing="{self.ls}"' if self.ls else ""
            out.append(
                f'<text x="{tx:.1f}" y="{by:.1f}" font-family="{FONT}" font-size="{self.size}" '
                f'font-weight="{self.weight}" fill="{self.color}" text-anchor="{anchor}"{ls}>{escape(l)}</text>'
            )


class Box(Node):
    def __init__(self, *children, d="v", w=None, h=None, pad=0, gap=0, fill=None, stroke=None, sw=1,
                 r=0, align="start", justify="start", name=None, shadow=False, sides=None, clip=False, dash=False, op=None):
        self.children = [c for c in children if c is not None]
        self.d, self.w, self.h, self.gap = d, w, h, gap
        if isinstance(pad, (int, float)):
            pad = (pad, pad, pad, pad)
        elif len(pad) == 2:
            pad = (pad[0], pad[1], pad[0], pad[1])
        self.pad = pad
        self.fill, self.stroke, self.sw, self.r = fill, stroke, sw, r
        self.align, self.justify, self.name, self.shadow, self.sides = align, justify, name, shadow, sides
        self.dash, self.op = dash, op

    def measure(self):
        t, r, b, l = self.pad
        main = cross = 0.0
        for c in self.children:
            cw, ch = size_of(c)
            if self.d == "h":
                main += cw; cross = max(cross, ch)
            else:
                main += ch; cross = max(cross, cw)
        main += self.gap * max(0, len(self.children) - 1)
        if self.d == "h":
            return main + l + r, cross + t + b
        return cross + l + r, main + t + b

    def svg(self, x, y, w, h, out):
        nm = f' id="{escape(self.name)}"' if self.name else ""
        opa = f' opacity="{self.op}"' if self.op else ""
        out.append(f"<g{nm}{opa}>")
        if self.shadow:
            out.append(f'<rect x="{x:.1f}" y="{y+6:.1f}" width="{w:.1f}" height="{h:.1f}" rx="{self.r}" fill="#000000" fill-opacity="0.35"/>')
        if self.fill or (self.stroke and not self.sides):
            fill = self.fill or "none"
            fa = ""
            if fill != "none" and len(fill) == 9:
                fa = f' fill-opacity="{int(fill[7:], 16)/255:.2f}"'; fill = fill[:7]
            st = ""
            if self.stroke and not self.sides:
                s = self.stroke; sa = ""
                if len(s) == 9:
                    sa = f' stroke-opacity="{int(s[7:], 16)/255:.2f}"'; s = s[:7]
                st = f' stroke="{s}" stroke-width="{self.sw}"{sa}'
                if self.dash:
                    st += ' stroke-dasharray="4 3"'
            out.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" rx="{self.r}" fill="{fill}"{fa}{st}/>')
        if self.sides:
            s = self.stroke or BORDER
            for side in self.sides:
                if side == "b": out.append(f'<rect x="{x:.1f}" y="{y+h-1:.1f}" width="{w:.1f}" height="1" fill="{s[:7]}"/>')
                if side == "t": out.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="1" fill="{s[:7]}"/>')
                if side == "r": out.append(f'<rect x="{x+w-1:.1f}" y="{y:.1f}" width="1" height="{h:.1f}" fill="{s[:7]}"/>')
                if side == "l": out.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="3" height="{h:.1f}" fill="{s[:7]}"/>')
        t, r, b, l = self.pad
        iw, ih = w - l - r, h - t - b
        sizes = [size_of(c) for c in self.children]
        mains = []
        fixed = 0.0; fills = 0
        for c, (cw, ch) in zip(self.children, sizes):
            spec = c.w if self.d == "h" else c.h
            if spec == "fill":
                fills += 1; mains.append(None)
            else:
                m = cw if self.d == "h" else ch
                mains.append(m); fixed += m
        avail = (iw if self.d == "h" else ih) - fixed - self.gap * max(0, len(self.children) - 1)
        share = max(0, avail / fills) if fills else 0
        mains = [share if m is None else m for m in mains]
        total = sum(mains) + self.gap * max(0, len(self.children) - 1)
        free = (iw if self.d == "h" else ih) - total
        pos = 0.0; gap = self.gap
        if self.justify == "center": pos = free / 2
        elif self.justify == "end": pos = free
        elif self.justify == "between" and len(self.children) > 1: gap += free / (len(self.children) - 1)
        for c, (cw, ch), m in zip(self.children, sizes, mains):
            cspec = c.h if self.d == "h" else c.w
            ccross = (ih if self.d == "h" else iw) if cspec == "fill" else (ch if self.d == "h" else cw)
            space = ih if self.d == "h" else iw
            off = 0.0
            if self.align == "center": off = (space - ccross) / 2
            elif self.align == "end": off = space - ccross
            if self.d == "h":
                c.svg(x + l + pos, y + t + off, m, ccross, out)
            else:
                c.svg(x + l + off, y + t + pos, ccross, m, out)
            pos += m + gap
        out.append("</g>")


def size_of(c):
    mw, mh = c.measure()
    w = c.w if isinstance(c.w, (int, float)) else mw
    h = c.h if isinstance(c.h, (int, float)) else mh
    return w, h


class Shape(Node):
    def __init__(self, kind, w, h, fill=None, stroke=None, sw=0, r=0, extra=""):
        self.kind, self.w, self.h, self.fill, self.stroke, self.sw, self.r, self.extra = kind, w, h, fill, stroke, sw, r, extra

    def measure(self):
        n = lambda v: v if isinstance(v, (int, float)) else 0
        return n(self.w), n(self.h)

    def paint(self):
        s = ""
        f = self.fill or "none"
        if f != "none" and len(f) == 9:
            s += f' fill-opacity="{int(f[7:],16)/255:.2f}"'; f = f[:7]
        s = f' fill="{f}"' + s
        if self.stroke:
            st = self.stroke
            if len(st) == 9:
                s += f' stroke-opacity="{int(st[7:],16)/255:.2f}"'; st = st[:7]
            s += f' stroke="{st}" stroke-width="{self.sw}"'
        return s

    def svg(self, x, y, w, h, out):
        if self.kind == "circle":
            out.append(f'<circle cx="{x+w/2:.1f}" cy="{y+h/2:.1f}" r="{min(w,h)/2:.1f}"{self.paint()}/>')
        elif self.kind == "rect":
            out.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" rx="{self.r}"{self.paint()}/>')
        elif self.kind == "fade":
            _uid[0] += 1
            gid = f"fd{_uid[0]}"
            c = self.fill[:7]
            out.append(f'<defs><linearGradient id="{gid}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{c}" stop-opacity="0"/>'
                       f'<stop offset="1" stop-color="{c}" stop-opacity="1"/></linearGradient></defs>'
                       f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" fill="url(#{gid})"/>')
        elif self.kind == "icon":
            k = w / 24
            st = self.stroke or MUTED
            out.append(f'<path d="{self.extra}" transform="translate({x:.1f} {y:.1f}) scale({k:.3f})" fill="none" stroke="{st[:7]}" '
                       f'stroke-width="{(self.sw or 1.8):.2f}" stroke-linecap="round" stroke-linejoin="round"/>')
        elif self.kind == "dashline":
            out.append(f'<line x1="{x:.1f}" y1="{y:.1f}" x2="{x+w:.1f}" y2="{y:.1f}" stroke="{self.fill[:7]}" stroke-width="1.5" stroke-dasharray="8 6"/>')
        elif self.kind == "shirt":
            sx, sy = w / 48, h / 44
            pts = [(16,1),(5,6),(0,17),(9,21),(11,17),(11,44),(37,44),(37,17),(39,21),(48,17),(43,6),(32,1)]
            d = "M" + " L".join(f"{x+px*sx:.1f} {y+py*sy:.1f}" for px, py in pts)
            d += f" C{x+29*sx:.1f} {y+6*sy:.1f} {x+19*sx:.1f} {y+6*sy:.1f} {x+16*sx:.1f} {y+1*sy:.1f} Z"
            out.append(f'<path d="{d}"{self.paint()} stroke-linejoin="round"/>')


class Abs(Node):
    """Caixa de tamanho fixo com filhos em posição absoluta: [(x, y, node), ...]."""
    def __init__(self, w, h, items, fill=None, r=0, stroke=None):
        self.w, self.h, self.items, self.fill, self.r, self.stroke = w, h, items, fill, r, stroke

    def measure(self):
        return self.w, self.h

    def svg(self, x, y, w, h, out):
        out.append("<g>")
        if self.fill:
            st = f' stroke="{self.stroke}"' if self.stroke else ""
            out.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" rx="{self.r}" fill="{self.fill}"{st}/>')
        for ix, iy, n in self.items:
            nw, nh = size_of(n)
            n.svg(x + ix, y + iy, nw, nh, out)
        out.append("</g>")


def render(root, w, h, path):
    w, h = size_of(root)
    out = []
    root.svg(0, 0, w, h, out)
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">'
           f'<rect width="{w}" height="{h}" fill="{BG}"/>' + "\n".join(out) + "</svg>")
    open(path, "w").write(svg)
