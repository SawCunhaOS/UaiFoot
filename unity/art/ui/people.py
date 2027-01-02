"""Skin and hair ramps (light, mid, dark). The first four of each are the ones KitPainter has today,
in the same order, so indexes 0 to 3 keep meaning the same ramp. Players who pick by hash get a new mix,
because the lists are longer."""
import json
from pathlib import Path

PATH = Path(__file__).resolve().parents[2] / 'Assets/UaiFoot/Resources/Sprites/people.json'

SKINS = [
    ['#f6c9a0', '#e0a57d', '#ad705a'], ['#dfa272', '#bd7f55', '#8a5540'],
    ['#b0754c', '#8c5938', '#633b2c'], ['#85543a', '#684029', '#472a22'],
    # new: very fair and warm tan
    ['#ffdcbc', '#f0bb95', '#c2826c'], ['#c98a55', '#a86b3e', '#76452f'],
]
HAIRS = [
    ['#4d4658', '#2c2635', '#17131f'], ['#8a5632', '#653b22', '#3f2218'],
    ['#4d4658', '#2c2635', '#17131f'], ['#f6d878', '#d3a844', '#99702c'],
    # new: ginger, chestnut, grey, bleached
    ['#e98a45', '#c05f28', '#83381c'], ['#a8744a', '#7f5130', '#543020'],
    ['#c9c6d2', '#9d99aa', '#68647a'], ['#fbf6dc', '#e4d9a8', '#ac9c70'],
]


def write():
    PATH.write_text('{"skins":%s,\n"hairs":%s}\n' % (
        json.dumps(SKINS, separators=(',', ':')), json.dumps(HAIRS, separators=(',', ':'))))
