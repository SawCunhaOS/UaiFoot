"""Writes every season piece to Resources/UI16/season with its entry in season16.json."""

from . import anim, animals, coach, days, icons, scenes, trophies
from .bust import bust
from .common import OUT, Out
from .people48 import CAST, COACHES

EXPRESSIONS = ('neutral', 'happy', 'angry', 'worried')


def portraits(out):
    people = [('coach', p, {'skin': p['skin'], 'hair': p['hair']}) for p in COACHES]
    people += [('cast', p, {'code': p['code']}) for p in CAST]
    for group, p, extra in people:
        for expr in EXPRESSIONS:
            out.piece(f'portrait/{p["id"]}-{expr}', bust(p, expr), group=group, **extra)
        out.strip(f'portrait/{p["id"]}-talk', [bust(p, 'neutral'), bust(p, 'talk')], 8, True, group=group, **extra)


def build():
    if OUT.exists():            # a renamed piece must not leave its old file behind (.meta files stay)
        for png in OUT.rglob('*.png'):
            png.unlink()
    out = Out()
    portraits(out)
    coach.build(out)
    animals.build(out)
    trophies.build(out)
    icons.build(out)
    for name, fn in scenes.SCENES:
        out.piece(f'scene/{name}', fn())
    anim.build(out)
    days.build(out)
    out.write()
    return len(out.pieces), len(out.strips)
