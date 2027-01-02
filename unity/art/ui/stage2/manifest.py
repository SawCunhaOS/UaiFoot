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

# ---------------------------------------------------------------- tactics board
piece('tactics/board', 480, 270, layout={'pitch': [20, 20, 372, 230], 'tray': [408, 20, 56, 230]})
for side in ('home', 'away', 'keeper'):
    piece(f'tactics/magnet-{side}', 18, 18, pivot=[9, 9])
piece('tactics/magnet-ball', 12, 12, pivot=[6, 6])
strip('tactics/magnet-ring', (26, 26), 4, 6, True, pivot=[13, 13])
piece('tactics/chalk-dot', 4, 4, pivot=[2, 2])
strip('tactics/chalk-head', (16, 16), 16, 1, False, pivot=[8, 8])     # frame i points 22.5 * i degrees, 0 = right
piece('tactics/chalk-x', 16, 16, pivot=[8, 8])
piece('tactics/chalk-o', 32, 32, pivot=[16, 16])
for name in ('straight', 'curve', 'dashed'):
    piece(f'tactics/chalk-arrow-{name}', 64, 32, pivot=[4, 16])
piece('tactics/eraser', 40, 24)
piece('tactics/chalk-stick', 24, 8)

# ---------------------------------------------------------------- transfer market
piece('market/office', 480, 270, layout={'agent': [300, 214], 'contract': [178, 206, 76, 40],
                                         'phone': [396, 196], 'fax': [20, 132]})
for mood in ('idle', 'think', 'refuse', 'agree'):
    strip(f'market/agent-{mood}', (112, 120), 6, 8, True, pivot=[56, 119])
strip('market/phone', (64, 48), 6, 10, True, pivot=[32, 44])
strip('market/fax', (80, 96), 8, 8, False, pivot=[40, 92])
piece('market/stands', 480, 270, layout={'scout': [240, 214]})
strip('market/scout', (128, 128), 6, 5, True, pivot=[64, 120])
piece('market/binocular-view', 480, 270)                              # the black mask, holes clear
strip('market/signing', (240, 135), 8, 8, False)
strip('market/medical', (240, 135), 6, 6, True)
piece('market/entrance', 480, 270, layout={'walkFrom': [40, 240], 'walkTo': [260, 240]})
strip('market/arrival', (80, 112), 8, 8, True, pivot=[40, 108])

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


# ---------------------------------------------------------------- tactics.md (E03)
STYLES = ('touch', 'press', 'counter', 'long', 'wings')       # Toque curto, Pressão, Contra-ataque, Bola longa, Pontas
PERSONAS = ('leader', 'hothead', 'vain', 'homebody', 'partygoer', 'hardworker', 'quiet')
FOCUS = ('physical', 'tactical', 'rest')
POSTURES = ('bus', 'defensive', 'balanced', 'offensive', 'allout')
_icons('tactics/style-', STYLES, 16)
for s in STYLES:
    piece(f'tactics/style-{s}-big', 32, 32)
_icons('tactics/persona-', PERSONAS, 12)
_icons('tactics/promise-', ('open', 'due'), 12)
_icons('tactics/focus-', FOCUS, 16)
for state in ('on', 'off'):
    strip(f'tactics/duel-arrow-{state}', (24, 12), 3, 8, True)
piece('tactics/prop-board', 64, 48)
piece('tactics/prop-dumbbells', 48, 24)
piece('tactics/prop-radio', 48, 24)
for p in POSTURES:
    piece(f'tactics/posture-{p}', 32, 24)

# ---------------------------------------------------------------- market.md (E04)
for n in (1, 2, 3):
    for mood in ('neutral', 'happy', 'angry'):
        piece(f'market/rep-{n}-{mood}', 48, 48)
piece('market/table', 272, 64)
strip('market/folder', (48, 32), 6, 10, False)
piece('market/stamp-closed', 48, 24)
piece('market/stamp-refused', 48, 24)
piece('market/gate', 400, 225, layout={'walkFrom': [36, 214], 'walkTo': [210, 214]})
piece('market/suitcase', 24, 24)
strip('market/clock', (48, 48), 4, 4, True)
_icons('market/icon-', ('coin', 'contract', 'loan', 'free', 'up', 'down', 'retired'), 16)
for n in ('signing', 'goodbye', 'lastday'):
    piece(f'market/photo-{n}', 120, 80)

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
