"""Colours of every sprite. Key colours are swapped per player at run time."""


def rgb(h, a=255):
    h = h.lstrip('#')
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), a)


# region -> (light, mid, dark); exact values are the contract in docs/technical/architecture.md
KEYS = {
    'shirt':  ('#ff0000', '#c00000', '#800000'),
    'trim':   ('#ffff00', '#c0c000', '#808000'),
    'shorts': ('#00ff00', '#00c000', '#008000'),
    'socks':  ('#0000ff', '#0000c0', '#000080'),
    'skin':   ('#ff00ff', '#c000c0', '#800080'),
    'hair':   ('#00ffff', '#00c0c0', '#008080'),
}

OUTLINE = '#17121f'
FIXED = {
    'o': OUTLINE,      # outline
    'e': '#241a2c',    # eye
    'k': '#34313f',    # boot
    'K': '#6d6a7e',    # boot highlight
    'g': '#f4f1dc',    # glove, ball light
    'G': '#b4b2c2',    # glove, ball shade
    'd': '#55505f',    # ball patch
}

# one character per pixel in the ASCII stamps
CHARS = {
    'r': ('shirt', 0), 'R': ('shirt', 1), 'q': ('shirt', 2),
    'y': ('trim', 0), 'Y': ('trim', 1), 'v': ('trim', 2),
    'p': ('shorts', 0), 'P': ('shorts', 1), 'Q': ('shorts', 2),
    'm': ('socks', 0), 'M': ('socks', 1), 'n': ('socks', 2),
    's': ('skin', 0), 'S': ('skin', 1), 'z': ('skin', 2),
    'h': ('hair', 0), 'H': ('hair', 1), 'j': ('hair', 2),
}


def color(ch):
    if ch in CHARS:
        region, tone = CHARS[ch]
        return rgb(KEYS[region][tone])
    return rgb(FIXED[ch])


def tone(region, t):
    """Character for a region at tone 0 (light), 1 (mid) or 2 (dark)."""
    for ch, (reg, i) in CHARS.items():
        if reg == region and i == t:
            return ch
    raise KeyError((region, t))


def darkest(ch):
    """Colour used for the separation line a front part casts on the part behind it."""
    if ch in CHARS:
        region, t = CHARS[ch]
        return tone(region, 2) if t < 2 else 'o'
    return 'o'


def allowed_player_colors():
    out = {rgb(c) for tones in KEYS.values() for c in tones}
    out |= {rgb(c) for c in FIXED.values()}
    return out
