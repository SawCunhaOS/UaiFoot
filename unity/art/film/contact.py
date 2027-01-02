"""Contact sheet of chosen instants: python3 contact.py OUT.png SCENE t t t ... (scene-local seconds)."""
import importlib
import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).parent))
from PIL import Image, ImageDraw  # noqa: E402

import timeline  # noqa: E402


def sheet(out, picks, cols=3, scale=1):
    cells = []
    for name, t in picks:
        fn = timeline.scene(name)
        img = Image.fromarray(fn(t, int(round(t * 30))))
        d = ImageDraw.Draw(img)
        d.rectangle([0, 0, 74, 11], fill=(0, 0, 0))
        d.text((2, 1), f'{name} {t:.2f}', fill=(255, 255, 0))
        cells.append(img)
    rows = (len(cells) + cols - 1) // cols
    big = Image.new('RGB', (cols * 484 - 4, rows * 274 - 4), (255, 0, 255))
    for i, c in enumerate(cells):
        big.paste(c, ((i % cols) * 484, (i // cols) * 274))
    if scale != 1:
        big = big.resize((int(big.width * scale), int(big.height * scale)), Image.NEAREST)
    big.save(out)


if __name__ == '__main__':
    picks = []
    name = None
    for a in sys.argv[2:]:
        try:
            picks.append((name, float(a)))
        except ValueError:
            name = a
    sheet(sys.argv[1], picks)
