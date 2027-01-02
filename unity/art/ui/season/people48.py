"""Who the busts are. Coaches are the eight choices of a new career; the cast writes to the inbox."""
from . import hair as H
from . import items as I
from .common import col


def worn_cap(img, p, expr, top):
    """A sewn on patch and loose stitches on Tião's old cap."""
    for y in range(9, 12):
        for x in range(14, 18):
            img.putpixel((x, y), col('#c3aa55' if (x, y) != (14, 9) else '#ebd999'))
    for q in ((14, 8), (16, 8), (13, 10), (18, 10), (15, 12), (17, 12), (30, 9), (32, 10)):
        img.putpixel(q, col('#fbf4d8'))

# skin 0..5 and hair 0..7 follow the ramps of people.json
COACHES = [
    dict(id='coach-1', head='oval', skin=1, hair=0, style=H.PONY, body='jacket', nose='small', lashes=True,
         iris='#4f2c1e', lip='#b85a36', extras=[H.whistle]),
    dict(id='coach-2', head='square', skin=0, hair=6, style=H.SIDE_PART, body='jacket', nose='long', age=1,
         iris='#556b80', moustache=H.moustache_full, neck=6, broad=1, thick=True),
    dict(id='coach-3', head='round', skin=3, hair=6, style=H.SHORT_CURLS, body='jacket', nose='wide', age=2,
         lip='#8e0f24', lashes=True, extras=[H.glasses_old, H.earrings], brow='#17121f'),
    dict(id='coach-4', head='square', skin=2, hair=0, style=H.FADE, body='jacket', nose='button', neck=6,
         beard=H.short_beard, broad=1),
    dict(id='coach-5', head='heart', skin=4, hair=4, style=H.BOB, body='jacket', nose='small', lashes=True,
         freckles=True, iris='#3d7440', lip='#b85a36', neck=4, broad=-1),
    dict(id='coach-6', head='round', skin=5, hair=6, style=H.TUFTS, body='jacket', nose='hook', age=2,
         moustache=H.moustache_handle, thick=True, extras=[H.glasses_rect], neck=6),
    dict(id='coach-7', head='long', skin=2, hair=1, style=H.BRAIDS, body='jacket', nose='wide', age=1,
         lashes=True, lip='#8c3f2c', extras=[H.hoops], brow='#3f2218', neck=4),
    dict(id='coach-8', head='oval', skin=3, hair=0, style=H.TWISTS, body='jacket', nose='button',
         beard=H.goatee, extras=[H.whistle], brow='#17121f'),
]

# the ten writers of inbox-events.md ("Quem escreve"); the id is the sender code in lower case
CAST = [
    dict(id='tiao', code='TIAO', head='round', skin=5, hair=6, style=H.TUFTS, body='jersey', nose='wide', age=1,
         moustache=H.moustache_full, extras=[H.cap, worn_cap, H.whistle, I.thermos], neck=6, thick=True),
    dict(id='cida', code='CIDA', head='round', skin=2, hair=6, style=None, body='apron:wine', nose='button', age=2,
         lashes=True, lip='#8c3f2c', extras=[I.apron_checks, H.headscarf, H.earrings, I.spoon], blush=True, broad=1),
    dict(id='pacheco', code='PACHECO', head='long', skin=0, hair=1, style=H.NEAT, body='coat:grey',
         nose='long', iris='#3f2218', extras=[H.glasses_rect, I.pens, I.clipboard], mouth={'happy': 'smile'}),
    dict(id='presi', code='PRESI', head='square', skin=0, hair=0, style=H.SLICK, body='suit', nose='hook', age=1,
         moustache=H.moustache_pencil, broad=2, neck=7, tie=('#ffd21f', '#d57f24'), thick=True,
         cloth=('#5fb0e4', '#1a5189', '#1b3644'), extras=[I.handkerchief, I.keys]),
    dict(id='ze', code='ZE', head='long', skin=3, hair=6, style=H.TUFTS, body='polo:olive', nose='wide', age=2,
         stubble='#9d99aa', extras=[H.bucket_hat, I.needle, H.towel, I.boot_in_lap], brow='#c9c6d2', thick=True,
         neck=4),
    dict(id='juca', code='JUCA', head='round', skin=1, hair=1, style=H.SHORT_CURLS, body='jersey', nose='wide',
         beard=H.full_beard, extras=[I.old_shirt, H.bandana, I.horn], neck=7, broad=2, thick=True,
         mouth={'neutral': 'grin', 'happy': 'open'}),
    dict(id='katia', code='KATIA', head='oval', skin=1, hair=5, style=H.LONG, body='tee:teal', nose='small',
         lashes=True, lip='#9c1f2c', iris='#3d7440', extras=[H.headphones, I.red_mic], raised=True),
    dict(id='lourdes', code='LOURDES', head='round', skin=4, hair=6, style=H.BUN, body='polo:wine', nose='button',
         age=2, lashes=True, lip='#b85a36', blush=True, broad=1,
         extras=[H.glasses_old, I.glasses_chain, H.earrings, I.knitting_bag], mouth={'neutral': 'smile'}),
    dict(id='bia', code='BIA', head='child', top=13, skin=2, hair=0, style=H.PUFFS, body='jersey', nose='small',
         neck=4, broad=0, chin=35, blush=True, lashes=True, extras=[I.pencil_ear, I.notebook]),
    dict(id='prefeito', code='PREFEITO', head='round', skin=0, hair=1, style=H.COMB, body='suit', nose='button',
         age=1, moustache=H.moustache_handle, extras=[H.sash, I.scissors], neck=7, broad=2,
         mouth={'neutral': 'smile'}),
]
