"""Every scenery piece. The third value of a piece says it carries the shirt key colours."""
from pathlib import Path

import outdoors
import rooms

ZERO = [0, 0, 0, 0]


def all_pieces():
    pieces = {
        'sky': outdoors.sky(), 'cloud-1': outdoors.cloud_1(), 'cloud-2': outdoors.cloud_2(),
        'lights': outdoors.lights(), 'dither-h': outdoors.dither_h(), 'dither-v': outdoors.dither_v(),
        'grass-band': outdoors.grass_band(), 'tunnel': rooms.tunnel(), 'lockers': rooms.lockers(),
        'office': rooms.office(), 'sign': rooms.sign(), 'medbag': rooms.medbag(), 'logo': rooms.logo(),
    }
    return {n: (img, ZERO, None) for n, img in pieces.items()}
