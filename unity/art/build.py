#!/usr/bin/env python3
"""Regenerates every sprite in Assets/UaiFoot/Resources/Sprites. Needs Pillow."""
import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).parent))

import field  # noqa: E402
import player  # noqa: E402

OUT = Path(__file__).resolve().parents[1] / 'Assets/UaiFoot/Resources/Sprites'

if __name__ == '__main__':
    OUT.mkdir(parents=True, exist_ok=True)
    player.build(OUT)
    field.build(OUT)
    print(f'sprites written to {OUT}')
