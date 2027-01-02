"""Every colour the interface art may use. art.md's table first, then the few chrome shades the
approved prototypes already use, then the scenery ramps (same light and greens as the pitch)."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from palette import KEYS, rgb  # noqa: E402

CLEAR = (0, 0, 0, 0)

# art.md
IVORY, SLATE, OLIVE, SIENNA = '#ebd999', '#1b3644', '#58771e', '#b85e00'
ZEBRA, TAN, FIELD = '#f7eec8', '#c3aa55', '#fbf4d8'
INK, SUPPORT, DEEP = '#08222f', '#324b59', '#0c1f29'
OLIVE_BAND, OLIVE_2, OLIVE_LIGHT = '#506c1b', '#3a5011', '#77993a'
SIENNA_TEXT, SIENNA_SHADE, SIENNA_LIGHT = '#7f4100', '#7a3e00', '#d57f24'
DANGER, WARN, SUCCESS, INFO = '#8e0f24', '#ffd21f', '#075a49', '#1a5189'
# prototypes
SLATE_LIGHT, OLIVE_SHADE, DIMMED = '#37576a', '#283a0b', '#d8cc9c'
PRESSED, PRESSED_SHADE, MINT = '#8f4900', '#5c2f00', '#86e3bd'
SIENNA_HOVER, SIENNA_HOVER_LIGHT = '#c96f0c', '#e8993c'
# tintable pieces (multiplied by the club colour)
WHITE, GREY_1, GREY_2, GREY_3 = '#ffffff', '#d6d6d6', '#ababab', '#6e6e6e'

CHROME = [IVORY, SLATE, OLIVE, SIENNA, ZEBRA, TAN, FIELD, INK, SUPPORT, DEEP, OLIVE_BAND, OLIVE_2,
          OLIVE_LIGHT, SIENNA_TEXT, SIENNA_SHADE, SIENNA_LIGHT, DANGER, WARN, SUCCESS, INFO, SLATE_LIGHT,
          OLIVE_SHADE, DIMMED, PRESSED, PRESSED_SHADE, MINT, SIENNA_HOVER, SIENNA_HOVER_LIGHT, WHITE,
          GREY_1, GREY_2, GREY_3]

# scenery: one character per colour in the ASCII stamps and the painters
SCENE = {
    # sky and far land
    'A': '#5fb0e4', 'B': '#7cc6ea', 'C': '#9ad3ee', 'D': '#b9e3f3', 'E': '#dcf1f4',
    'F': '#86b7a2', 'G': '#6a9f7e', 'H': '#4f8a55', 'I': '#3d7440', 'J': '#2f5d35',
    # pitch (exact greens of field.py)
    'g': '#46963f', 'h': '#3e8a3c', 'i': '#377d37', 'j': '#53a446', 'k': '#2d6a38', 'l': '#dfead2',
    # walls: painted plaster, cream and shadowed
    'm': '#f3e6c4', 'n': '#e2cd9c', 'o': '#c4a874', 'p': '#9c805a', 'q': '#6f5842', 'r': '#4a3a34',
    # concrete and floor
    's': '#c9c5bd', 't': '#a6a3a8', 'u': '#85828e', 'v': '#65626f', 'w': '#4a4855', 'x': '#34313f',
    'y': '#262134', 'z': '#17121f',
    # wood
    '1': '#c9854c', '2': '#a9683a', '3': '#8a5030', '4': '#6f4024', '5': '#4f2c1e',
    # clay
    '6': '#d8794a', '7': '#b85a36', '8': '#8c3f2c',
    # metal, glass, water
    '9': '#eef4f6', '0': '#b8ccd6', 'a': '#7f9aac', 'b': '#556b80',
    # accents
    'c': '#f7c62f', 'd': '#dd3333', 'e': '#9c1f2c', 'f': '#f4f1dc', 'R': '#ff7a66',
}


def allowed():
    keys = {rgb(c) for tones in KEYS.values() for c in tones}
    return {rgb(c) for c in CHROME} | {rgb(c) for c in SCENE.values()} | keys
