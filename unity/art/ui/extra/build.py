"""Writes every extra piece to Resources/UI16/extra with its entry in extra16.json."""
import json

from PIL import Image

from . import manifest
from .common import OUT, canvas, keyed

MODULES = ('penalty', 'keeper', 'kicker', 'paper', 'photos', 'presentation', 'farewell', 'gallery', 'locker', 'market')


def painters():
    import importlib
    paint, extras = {}, {}
    for name in MODULES:
        try:
            module = importlib.import_module(f'.{name}', __package__)
        except ModuleNotFoundError as error:
            if error.name != f'{__package__}.{name}':
                raise
            continue
        paint.update(module.PAINT)
        extras.update(getattr(module, 'EXTRA', {}))
    return paint, extras


def placeholder(w, h, n=0):
    """First version of a piece that has no painter yet: a framed slate box, a notch per frame."""
    img = canvas(w, h, '#1b3644')
    if w < 8 or h < 8:
        return img
    for x in range(w):
        img.putpixel((x, 0), img.getpixel((0, 0))), img.putpixel((x, h - 1), img.getpixel((0, 0)))
    for x in range(1, w - 1):
        for y in (1, h - 2):
            img.putpixel((x, y), (235, 217, 153, 255))
    for y in range(1, h - 1):
        for x in (1, w - 2):
            img.putpixel((x, y), (235, 217, 153, 255))
    for x in range(3, min(w - 3, 5 + n * 2)):
        img.putpixel((x, 3), (184, 94, 0, 255))
    return img


def build():
    paint, extras = painters()
    pieces, strips = [], []

    def save(name, img):
        path = OUT / f'{name}.png'
        path.parent.mkdir(parents=True, exist_ok=True)
        part = path.with_suffix('.tmp')     # the tree is committed at any moment: never a half written file
        img.save(part, format='PNG')
        part.replace(path)

    for name, (w, h), slices, extra in manifest.PIECES:
        img = paint[name]() if name in paint else placeholder(w, h)
        assert img.size == (w, h), f'{name}: painted {img.size}, manifest {(w, h)}'
        save(name, img)
        entry = {'name': name, 'w': w, 'h': h, 'slice': slices}
        if keyed(img):
            entry['keyed'] = True
        entry.update(extra)
        entry.update(extras.get(name, {}))
        pieces.append(entry)
    for name, (w, h), count, fps, loop, extra in manifest.STRIPS:
        frames = paint[name]() if name in paint else [placeholder(w, h, i) for i in range(count)]
        assert len(frames) == count and all(f.size == (w, h) for f in frames), \
            f'{name}: {len(frames)} frames of {frames[0].size}, manifest {count} of {(w, h)}'
        sheet = Image.new('RGBA', (w * count, h), (0, 0, 0, 0))
        for i, f in enumerate(frames):
            sheet.paste(f, (i * w, 0))
        save(name, sheet)
        entry = {'name': name, 'cell': [w, h], 'count': count, 'fps': fps, 'loop': loop}
        if keyed(sheet):
            entry['keyed'] = True
        entry.update(extra)
        entry.update(extras.get(name, {}))
        strips.append(entry)

    def rows(items):
        return ',\n'.join('  ' + json.dumps(i, separators=(',', ':'), ensure_ascii=False) for i in items)

    names = {name for name, *_ in manifest.PIECES} | {name for name, *_ in manifest.STRIPS}
    for png in OUT.rglob('*.png'):          # a renamed piece must not leave its old file behind (.meta files stay)
        if png.relative_to(OUT).with_suffix('').as_posix() not in names:
            png.unlink()
    (OUT / 'extra16.json').write_text(f'{{"pieces":[\n{rows(pieces)}\n],\n"strips":[\n{rows(strips)}\n]}}\n')
    return len(pieces), len(strips)
