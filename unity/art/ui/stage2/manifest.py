"""The contract of stage2.json: every name, size, frame count and the positions the screens need.
Names are fixed; the programmers load by them. Coordinates are art pixels, origin at the top left."""

ACTIVITIES = ('finishing', 'passing', 'physical', 'setpiece', 'rest')
FACILITIES = ('academy', 'medical', 'pitch', 'shop', 'stands')
LEVELS = (1, 2, 3, 4, 5)

PIECES, STRIPS = [], []


def piece(name, w, h, slices=(0, 0, 0, 0), **extra):
    PIECES.append((name, (w, h), list(slices), extra))


def strip(name, cell, count, fps, loop, **extra):
    STRIPS.append((name, cell, count, fps, loop, extra))


# ---------------------------------------------------------------- training ground
piece('training/ground', 480, 270, layout={'slots': [[8, 40], [232, 40], [8, 140], [232, 140]]})
for a in ACTIVITIES:
    strip(f'training/{a}', (240, 135), 8, 8, True)
    piece(f'training/icon-{a}', 32, 32)

# ---------------------------------------------------------------- stadium and club
for n in LEVELS:
    piece(f'club/stadium-{n}', 480, 270)
    piece(f'club/stadium-{n}-night', 480, 270)
for f in FACILITIES:
    piece(f'club/icon-{f}', 48, 48)
    piece(f'club/icon-{f}-locked', 48, 48)
piece('club/level-pip', 12, 12)
piece('club/level-pip-off', 12, 12)

# ---------------------------------------------------------------- cup draw and bracket
piece('cup/stage', 480, 270, layout={'bowl': [240, 190], 'home': [40, 96, 140, 20], 'away': [300, 96, 140, 20],
                                     'slip': [216, 60, 48, 20]})
strip('cup/curtain', (240, 135), 8, 8, False, scale=2)                # show at 2x: closed to open, last = drapes
piece('cup/bowl', 112, 72, pivot=[56, 68])
strip('cup/bowl-mix', (112, 72), 6, 12, True, pivot=[56, 68])
piece('cup/ball', 20, 20, pivot=[10, 10])
piece('cup/ball-open', 32, 24, pivot=[16, 12])
piece('cup/slip', 48, 20)
strip('cup/hand', (96, 144), 8, 10, False, pivot=[48, 140])
piece('cup/bracket-slot', 24, 20, (6, 6, 6, 6))
piece('cup/bracket-slot-user', 24, 20, (6, 6, 6, 6))
piece('cup/bracket-slot-winner', 24, 20, (6, 6, 6, 6))
piece('cup/bracket-slot-empty', 24, 20, (6, 6, 6, 6))
piece('cup/bracket-line-h', 8, 2, (2, 0, 2, 0))
piece('cup/bracket-line-v', 2, 8, (0, 2, 0, 2))
for corner in ('tl', 'tr', 'bl', 'br'):
    piece(f'cup/bracket-corner-{corner}', 6, 6)
piece('cup/bracket-join-left', 6, 6)
piece('cup/bracket-join-right', 6, 6)
piece('cup/bracket-final', 96, 40)


# ================================================================ asked by the design documents (additive)
def _icons(prefix, names, size, **extra):
    for n in names:
        piece(f'{prefix}{n}', size, size, **extra)


# ---------------------------------------------------------------- club.md (E06): the stadium built in layers
piece('club/scene', 324, 117, layout={'stands': [0, 14, 324, 48], 'pitch': [62, 66, 200, 40],
                                      'training': [2, 56, 72, 48], 'house': [250, 56, 72, 48],
                                      'door': [142, 77, 40, 40]})
for level in (1, 2, 3, 'work'):
    tag = level if level == 'work' else str(level)
    piece(f'club/stands-{tag}', 324, 48)
    piece(f'club/pitch-{tag}', 200, 40)
    piece(f'club/training-{tag}', 72, 48)
    piece(f'club/house-{tag}', 72, 48)
    piece(f'club/door-{tag}', 40, 40)
for level in (1, 2, 3):
    piece(f'club/lockers-{level}', 480, 120)
for n in ('hammer', 'wave'):
    strip(f'club/worker-{n}', (32, 32), 6, 8, True, pivot=[16, 31])
for tone in (1, 2, 3, 4):
    for n in ('run', 'kick'):
        strip(f'club/kid-{tone}-{n}', (24, 24), 6, 10, True, pivot=[12, 23])
# Guaraná do Bigode, Colchões Soneca, Funerária Boa Viagem, Parafusos Aperta Mais, Rádio Roça,
# Supermercado Leve Dois, Tratores Devagar, Pão de Queijo da Cida
SPONSORS = ('bigode', 'soneca', 'boaviagem', 'parafuso', 'radioroca', 'levedois', 'devagar', 'cida')
for n in SPONSORS:
    piece(f'club/sponsor-{n}', 32, 16)
piece('club/mayor', 48, 48)
strip('club/ribbon', (96, 16), 6, 10, False)
strip('club/mother', (48, 48), 4, 6, True, pivot=[24, 47])
_icons('club/mini-', ('stands', 'pitch', 'training', 'academy', 'lockers', 'homegrown', 'sponsor'), 16)

# ---------------------------------------------------------------- cups.md (E05)
strip('cup/globe', (48, 48), 8, 12, True, pivot=[24, 47])
strip('cup/ball-mini', (16, 16), 6, 10, False, pivot=[8, 8])
strip('cup/lady-idle', (48, 48), 4, 5, True, pivot=[24, 47])
strip('cup/lady-show', (48, 48), 4, 8, False, pivot=[24, 47])
piece('cup/table', 280, 60)
piece('cup/night-sky', 480, 120)
strip('cup/floodlight', (32, 64), 2, 3, True, pivot=[16, 63])
strip('cup/confetti', (120, 80), 8, 10, True)
for n in ('straight', 'corner', 'join'):
    piece(f'cup/line-{n}', 8, 8)                  # straight runs left-right; corner left->down; join T from the left
piece('cup/banner-through', 192, 24)
piece('cup/banner-out', 192, 24)
piece('cup/jar', 48, 64)
_icons('cup/icon-', ('cup', 'state', 'draw', 'step'), 16)


# ================================================================ E05 to E09, the rest of docs/design/screens.md
# ---------------------------------------------------------------- ceremonies (state, national cup, continental)
for n in ('cup', 'state', 'continent'):
    piece(f'ceremony/stage-{n}', 480, 270, layout={'captain': [240, 232], 'confetti': [0, 0, 480, 200],
                                                   'name': [168, 244, 144, 12]})
    strip(f'ceremony/lift-{n}', (160, 176), 8, 8, True, pivot=[80, 170])
strip('ceremony/squad', (240, 48), 6, 9, True, pivot=[120, 44])            # teammates jumping; place two or more
# ---------------------------------------------------------------- the continental competition (invented)
piece('continent/crest', 64, 64)
piece('continent/icon', 16, 16)
# ---------------------------------------------------------------- travel: layers that scroll, the bus and the plane
piece('travel/sky', 480, 270, layout={'clouds': [0, 16], 'mountains': [0, 104], 'hills': [0, 150], 'road': [0, 214],
                                      'bus': [160, 176], 'plane': [168, 70], 'ground': [0, 174]})
piece('travel/sky-dusk', 480, 270)
piece('travel/clouds', 480, 80, scroll=6)                 # art pixels a second, all tile left to right
piece('travel/mountains', 480, 112, scroll=10)            # the continental trip: snow peaks
piece('travel/hills', 480, 80, scroll=24)
piece('travel/road', 480, 56, scroll=90)
piece('travel/ground-air', 480, 96, scroll=14)            # the land seen from the plane
strip('travel/bus', (160, 72), 4, 10, True, pivot=[80, 68])
strip('travel/plane', (144, 64), 4, 8, True, pivot=[72, 32])
# ---------------------------------------------------------------- the end of a career (E07-07)
piece('career/farewell-field', 480, 270, layout={'coach': [240, 240], 'line': [0, 168], 'name': [168, 36, 144, 14]})
for n in range(1, 9):
    strip(f'career/old-coach-{n}', (112, 144), 6, 8, True, pivot=[56, 138])
strip('career/wave-line', (480, 56), 4, 6, True, pivot=[240, 52])
strip('career/book', (192, 128), 8, 8, False, pivot=[96, 127], layout={'title': [60, 36, 72, 24]})
piece('career/book-spread', 384, 216, layout={'photo': [26, 30, 144, 104], 'caption': [26, 146, 144, 40],
                                              'text': [214, 30, 144, 156]})
# ---------------------------------------------------------------- the year recap album (E07-01)
piece('career/album-page', 480, 270, layout={'title': [60, 30, 160, 14], 'photos': [[64, 60, 152, 96], [264, 44, 152, 96]],
                                             'captions': [[64, 170, 152, 40], [264, 154, 152, 56]]})
strip('career/album-turn', (200, 112), 8, 12, False, scale=2, at=[40, 24])
piece('career/photo-frame', 24, 24, (8, 8, 8, 8))
# ---------------------------------------------------------------- hall of fame (E07-03)
HALL_FRAMES = [[30 + i * 72, 52, 60, 68] for i in range(6)] + [[66 + i * 72, 144, 60, 68] for i in range(5)]
piece('career/hall', 480, 270, layout={'frames': HALL_FRAMES,
                                       'plaques': [[x + 4, y + 74, w - 8, 10] for x, y, w, h in HALL_FRAMES]})
# ---------------------------------------------------------------- save slots as lockers (E02-01)
piece('slots/wall', 480, 270, layout={'slots': [[64, 56], [184, 56], [304, 56]]})
for n in ('empty', 'used', 'damaged'):
    piece(f'slots/locker-{n}', 112, 176, layout={'name': [24, 26, 64, 12], 'info': [24, 108, 64, 40]})
strip('slots/locker-open', (112, 176), 5, 12, False)
piece('slots/locker-focus', 24, 24, (10, 10, 10, 10))
# ---------------------------------------------------------------- loading: Ventania crosses the screen (E08-01)
piece('loading/bg', 480, 270, layout={'path': [24, 196, 456], 'ball': [140, 228, 340], 'phrase': [80, 238, 320, 24]})
strip('loading/ventania', (56, 40), 4, 5, True, pivot=[28, 38])
piece('loading/flag', 24, 40, pivot=[4, 39])
# ---------------------------------------------------------------- first visit tips (E08-03)
piece('tips/card', 64, 64, (20, 24, 20, 20))
piece('tips/pin', 16, 16)
TIPS = ('home', 'squad', 'locker', 'match', 'market', 'cup', 'club', 'gallery')
for n in TIPS:
    piece(f'tips/pic-{n}', 96, 64)
# ---------------------------------------------------------------- credits (E09-01): the cast walks behind
piece('credits/bg', 480, 270, layout={'walk': 252, 'text': [96, 16, 288, 184]})
WALKERS = ('tiao', 'cida', 'pacheco', 'presi', 'ze', 'juca', 'katia', 'lourdes', 'bia', 'prefeito', 'player')
for n in WALKERS:
    strip(f'credits/walk-{n}', (32, 32), 6, 8, True, pivot=[16, 28])
strip('credits/walk-ventania', (56, 40), 4, 6, True, pivot=[28, 38])
# ---------------------------------------------------------------- empty and error states
EMPTY = ('cup-draw', 'academy', 'sponsor', 'promises', 'season-end', 'market-none', 'market-closed')
for n in EMPTY:
    piece(f'empty/{n}', 96, 72)
piece('empty/error', 128, 96, layout={'sign': [66, 18, 52, 30]})       # Ventania holding the blank sign (E08-06)
# ---------------------------------------------------------------- video review at the pitch (E01-12, E05-07)
piece('video/monitor', 480, 270, layout={'screen': [232, 60, 176, 99]})
strip('video/screen', (176, 99), 6, 6, True)


# ================================================================ second pass over E06 to E08 (additive)
TARPS = {'stands': (324, 48), 'pitch': (200, 40), 'training': (72, 48), 'house': (72, 48), 'door': (40, 40)}
for n, (w, h) in TARPS.items():
    piece(f'club/tarp-{n}', w, h)                      # over the -work layer while the works are stopped
piece('club/plaque', 24, 16, pivot=[12, 15], at=[92, 100])    # stands in club/scene
piece('club/plaque-window', 32, 32, (8, 8, 8, 8))
piece('club/shirt', 64, 64, layout={'brand': [18, 24, 28, 14]})        # club/chest-* goes in 'brand'
for n in SPONSORS:
    piece(f'club/chest-{n}', 28, 14)
    piece(f'club/tag-{n}', 6, 4)                       # on a 32 px match player's chest
    piece(f'club/board-{n}', 56, 14, pivot=[28, 13])   # pitch side hoarding
_icons('club/demand-', ('none', 'position', 'wins', 'goals', 'attack', 'homegrown', 'nored', 'cup'), 16)
for t in (1, 2, 3, 4):
    strip(f'club/kid-{t}-dribble', (24, 24), 6, 10, True, pivot=[12, 23])
    strip(f'club/kid-{t}-save', (32, 24), 6, 10, False, pivot=[16, 23])
    strip(f'club/mother-{t}', (48, 48), 4, 6, True, pivot=[24, 47])    # same tone as kid-t
piece('club/snack', 32, 32)
piece('club/handshake', 32, 32)
strip('props/piggy', (48, 48), 6, 8, True, pivot=[24, 44])             # E04-08
strip('props/stretcher', (96, 48), 4, 8, True, pivot=[48, 44])         # E01-11, walks right
RECAP = ('win', 'worst', 'scorer', 'deal', 'newcomer', 'bia')
for n in RECAP:
    piece(f'career/photo-{n}', 152, 96)                # the photo slots of career/album-page
strip('career/record-badge', (24, 24), 6, 8, True)
for t in (1, 2, 3, 4):
    strip(f'career/legend-{t}', (80, 112), 6, 8, False, pivot=[40, 108])
    piece(f'career/ex-coach-{t}', 112, 144, pivot=[56, 138])
piece('career/photo-excoach', 120, 80)                 # for the newspaper sheet
strip('career/wave-cast', (480, 56), 4, 6, True, pivot=[240, 55])
for n in ('argental', 'paraqui', 'uruvia', 'mexara', 'estadana'):
    piece(f'continent/crest-{n}', 48, 56)
    piece(f'continent/mini-{n}', 24, 28)
WINDOWS = ('report', 'save-export', 'save-import', 'private-tab', 'small-screen', 'slot-full', 'update')
for n in WINDOWS:
    piece(f'empty/{n}', 96, 72)
piece('slots/locker-retired', 112, 176, layout={'name': [24, 26, 64, 12], 'info': [24, 108, 64, 40]})

# ---------------------------------------------------------------- T031
piece('career/bia-notebook', 16, 16)
piece('empty/records', 96, 72)
piece('empty/legends', 96, 72)
