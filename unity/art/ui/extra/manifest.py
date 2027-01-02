"""The contract of extra16.json: every name, size, frame count and the positions the screens need.
Names are fixed; the programmers load by them. Coordinates are art pixels, origin at the top left."""

PENALTY_LAYOUT = {
    'mouth': [90, 62, 300, 102],            # inside of the posts: x, y, w, h
    'line': 164,                            # goal line
    'keeper': [240, 164],                   # where the keeper pivot goes
    'spot': [240, 226],                     # centre of the resting ball
    'kickerWait': [196, 266],               # where the kicker pivot goes before the run-up
    'kickerStrike': [222, 240],             # and from the last run-up frame on
    'kickerReact': [190, 252],              # steps here to celebrate or despair, clear of the keeper
    'referee': [452, 250],                  # pivot of referee-whistle
    'targets': {                            # where the ball ends, by choice of the engine's result
        'leftLow': [120, 148], 'leftHigh': [118, 82], 'centreLow': [240, 148], 'centreHigh': [240, 84],
        'rightLow': [360, 148], 'rightHigh': [362, 82], 'postLeft': [88, 110], 'postRight': [392, 110],
        'bar': [240, 59], 'wideLeft': [56, 130], 'wideRight': [424, 130], 'over': [240, 30]},
}

KEEPER_CELL, KEEPER_PIVOT = (288, 128), [144, 118]
KICKER_CELL, KICKER_PIVOT = (128, 128), [64, 120]
NET_AT, NET_CELL = (80, 52), (320, 120)

KEEPER = (('idle', 6, 8, True), ('dive-left-low', 6, 12, False), ('dive-left-high', 6, 12, False),
          ('dive-right-low', 6, 12, False), ('dive-right-high', 6, 12, False), ('stay-centre', 6, 10, False),
          ('save-hold', 4, 6, True), ('beaten', 6, 8, False), ('celebrate', 6, 10, True))
KICKER = (('wait', 4, 4, True), ('run-up', 8, 12, False), ('strike', 4, 12, False), ('follow', 4, 10, False),
          ('celebrate-back', 6, 10, True), ('hands-on-head', 6, 8, False))
BALLS = (22, 20, 16, 14, 12)                # cells of ball-1 (at the spot) to ball-5 (far)

PHOTOS = ('goal own-goal save bench crowd red-card rain trophy signing farewell ventania mimosa ribbon '
          'empty-stadium').split()
TROPHIES = ('serie-a serie-b serie-c serie-d copa-nacional estadual supercopa continental mundial coach-month '
            'coach-year unbeaten').split()
MEDALS = ('first-win derby big-win comeback late-winner clean-sheets five-wins hat-trick survivor crowd settled '
          'parking goal-met fair-play top-scorer coach-of-year promoted champion comeback-coach top-champion').split()

PIECES, STRIPS = [], []


def piece(name, w, h, slices=(0, 0, 0, 0), **extra):
    PIECES.append((name, (w, h), list(slices), extra))


def strip(name, cell, count, fps, loop, **extra):
    STRIPS.append((name, cell, count, fps, loop, extra))


# ---------------------------------------------------------------- penalty
for suffix in ('', '-day'):
    piece(f'penalty/goal{suffix}', 480, 270, layout=PENALTY_LAYOUT)
    for side in ('left', 'centre', 'right'):
        for height in ('', '-high', '-low'):        # no height: the middle of the net
            strip(f'penalty/net-shake-{side}{height}{suffix}', NET_CELL, 6, 12, False,
                  on=[{'scene': f'penalty/goal{suffix}', 'x': NET_AT[0], 'y': NET_AT[1]}])
# hair shape 1 has no suffix; 2 curly, 3 shaved, 4 tied back
HAIR_SUFFIXES = ('', '-h2', '-h3', '-h4')
for suffix in HAIR_SUFFIXES:
    for clip, count, fps, loop in KEEPER:
        strip(f'penalty/keeper-{clip}{suffix}', KEEPER_CELL, count, fps, loop, pivot=KEEPER_PIVOT)
    for clip, count, fps, loop in KICKER:
        strip(f'penalty/kicker-{clip}{suffix}', KICKER_CELL, count, fps, loop, pivot=KICKER_PIVOT)
strip('penalty/digits', (10, 14), 10, 1, False)
for i, size in enumerate(BALLS, 1):
    strip(f'penalty/ball-{i}', (size, size), 8, 16, True, pivot=[size // 2, size // 2])
piece('penalty/ball-shadow', 18, 6, pivot=[9, 3])
strip('penalty/dust', (40, 20), 6, 14, False, pivot=[20, 18])
strip('penalty/referee-whistle', (80, 96), 6, 10, False, pivot=[46, 95])
for mark in ('scored', 'missed', 'pending'):
    piece(f'penalty/mark-{mark}', 16, 16)

# ---------------------------------------------------------------- newspaper
piece('paper/sheet', 300, 225, layout={
    'masthead': [14, 10, 272, 34], 'dateline': [14, 47, 272, 9], 'headline': [14, 60, 272, 26],
    'photo': [17, 92, 120, 80], 'caption': [14, 176, 126, 10], 'column1': [148, 92, 66, 120],
    'column2': [220, 92, 66, 120], 'below': [14, 190, 126, 24]})
piece('paper/slice', 32, 32, (12, 12, 12, 12))
piece('paper/photo-frame', 16, 16, (5, 5, 5, 5))
piece('paper/column-rule', 3, 16, (0, 4, 0, 4))
piece('paper/headline-rule', 16, 5, (4, 0, 4, 0))
piece('paper/coffee-stain', 56, 52)
for p in PHOTOS:
    piece(f'paper/photo-{p}', 120, 80)
piece('paper/photo-continent', 120, 80)       # the shirt keys stay over the sepia print (T031)
strip('paper/spin', (300, 225), 6, 12, False, pivot=[150, 112])      # the last frame is paper/sheet itself
strip('paper/boy', (80, 64), 6, 10, True, pivot=[40, 62])

# ---------------------------------------------------------------- presentation
piece('presentation/press-room', 480, 270, layout={'coach': [240, 174], 'president': [320, 174],
                                                   'handshake': [240, 190]})
piece('presentation/table', 400, 104, on=[{'scene': 'presentation/press-room', 'x': 40, 'y': 132}])
piece('presentation/shirt-up', 128, 128, layout={'name': [38, 52, 52, 11], 'number': [46, 66, 36, 30]})
strip('presentation/flash', (64, 64), 6, 12, False, pivot=[32, 32])
strip('presentation/photographers', (480, 88), 4, 5, True,
      on=[{'scene': 'presentation/press-room', 'x': 0, 'y': 194}])
strip('presentation/handshake', (176, 144), 6, 8, True, pivot=[88, 143])

# ---------------------------------------------------------------- farewell
piece('farewell/office', 480, 270, layout={'coach': [120, 240], 'president': [240, 178]})
piece('farewell/gate', 480, 270, layout={'walkFrom': [210, 236], 'walkTo': [420, 250], 'tortoise': [150, 246],
                                         'lamp': [356, 62]})
piece('farewell/letter', 240, 216, layout={'text': [22, 26, 196, 150], 'signature': [104, 180, 68, 18]})
piece('farewell/letter-folded', 64, 48)
strip('farewell/coach-walk', (64, 112), 8, 8, True, pivot=[28, 108])
strip('farewell/tortoise-walk', (56, 40), 4, 4, True, pivot=[28, 38])
strip('farewell/lamp-glow', (64, 48), 4, 3, True, pivot=[32, 8])

# ---------------------------------------------------------------- gallery
piece('gallery/room', 480, 270, layout={
    'shelves': [[46, 106], [102, 106], [158, 106], [46, 184], [102, 184], [158, 184]],   # trophy pivots
    'cabinet': [[236, 106], [292, 106], [236, 184], [292, 184]],                         # trophy pivots
    'pedestal': [400, 220], 'spotlight': [400, 214],                                     # pedestal pivot, trophy pivot
    'frames': [[336, 28, 60, 48], [408, 28, 60, 48], [336, 84, 60, 48], [408, 84, 60, 48]],
    'medals': [[30 + 28 * (i % 10), 208 + 28 * (i // 10)] for i in range(20)]})          # top left of each medal
piece('gallery/frame', 24, 24, (8, 8, 8, 8))
piece('gallery/plate', 20, 14, (6, 5, 6, 5))
piece('gallery/ribbon', 40, 18, (16, 0, 16, 0))
piece('gallery/pedestal', 64, 32, pivot=[32, 6])
for t in TROPHIES:
    piece(f'gallery/trophy-{t}', 48, 64, pivot=[24, 63])
    piece(f'gallery/trophy-{t}-locked', 48, 64, pivot=[24, 63])
for m in MEDALS:
    piece(f'gallery/medal-{m}', 24, 24)
    piece(f'gallery/medal-{m}-big', 48, 48)
piece('gallery/medal-locked', 24, 24)
piece('gallery/medal-locked-big', 48, 48)
strip('gallery/shine', (48, 64), 8, 10, True, pivot=[24, 63])

# ---------------------------------------------------------------- one drawing per chosen coach (season16 ids)
COACH_IDS = tuple(range(1, 9))
for n in COACH_IDS:
    strip(f'farewell/coach-walk-coach-{n}', (64, 112), 8, 8, True, pivot=[28, 108])
    strip(f'presentation/handshake-coach-{n}', (176, 144), 6, 8, True, pivot=[88, 143])
    piece(f'presentation/shirt-up-coach-{n}', 128, 128, layout={'name': [38, 52, 52, 11], 'number': [46, 66, 36, 30]})
    piece(f'paper/photo-farewell-coach-{n}', 120, 80)
    piece(f'paper/photo-signing-coach-{n}', 120, 80)


def _icons(prefix, names, size, **extra):
    for n in names:
        piece(f'{prefix}{n}', size, size, **extra)


# ================================================================ E03, locker room and tactics (task T016)
# ---- the tactics board
piece('locker/board', 480, 270, layout={'pitch': [20, 20, 372, 230], 'tray': [408, 20, 56, 230]})
for side in ('home', 'away', 'keeper'):
    piece(f'locker/magnet-{side}', 18, 18, pivot=[9, 9])
piece('locker/magnet-ball', 12, 12, pivot=[6, 6])
strip('locker/magnet-ring', (26, 26), 4, 6, True, pivot=[13, 13])
piece('locker/chalk-dot', 4, 4, pivot=[2, 2])
strip('locker/chalk-head', (16, 16), 16, 1, False, pivot=[8, 8])     # frame i points 22.5 * i degrees, 0 = right
piece('locker/chalk-x', 16, 16, pivot=[8, 8])
piece('locker/chalk-o', 32, 32, pivot=[16, 16])
for name in ('straight', 'curve', 'dashed'):
    piece(f'locker/chalk-arrow-{name}', 64, 32, pivot=[4, 16])
piece('locker/eraser', 40, 24)
piece('locker/chalk-stick', 24, 8)

# ---- asked by docs/design/tactics.md
STYLES = ('touch', 'press', 'counter', 'long', 'wings')       # Toque curto, Pressão, Contra-ataque, Bola longa, Pontas
PERSONAS = ('leader', 'hothead', 'vain', 'homebody', 'partygoer', 'hardworker', 'quiet')
FOCUS_DAYS = ('physical', 'tactical', 'rest')
POSTURES = ('bus', 'defensive', 'balanced', 'offensive', 'allout')
_icons('locker/style-', STYLES, 16)
for s in STYLES:
    piece(f'locker/style-{s}-big', 32, 32)
_icons('locker/persona-', PERSONAS, 12)
_icons('locker/promise-', ('open', 'due'), 12)
_icons('locker/focus-', FOCUS_DAYS, 16)
for state in ('on', 'off'):
    strip(f'locker/duel-arrow-{state}', (24, 12), 3, 8, True)
piece('locker/prop-board', 64, 48)
piece('locker/prop-dumbbells', 48, 24)
piece('locker/prop-radio', 48, 24)
for p in POSTURES:
    piece(f'locker/posture-{p}', 32, 24)


# ================================================================ E04, transfer market (task T020)
# ---- the scenes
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

# ---- asked by docs/design/market.md
for n in (1, 2, 3):
    for mood in ('neutral', 'happy', 'angry'):
        piece(f'market/rep-{n}-{mood}', 48, 48)
piece('market/table', 272, 64)
strip('market/folder', (48, 32), 6, 12, False)
piece('market/stamp-closed', 48, 24)
piece('market/stamp-refused', 48, 24)
piece('market/gate', 400, 225, layout={'walkFrom': [36, 214], 'walkTo': [210, 214]})
piece('market/suitcase', 24, 24)
strip('market/clock', (48, 48), 4, 4, True)
_icons('market/icon-', ('coin', 'contract', 'loan', 'free', 'up', 'down', 'retired'), 16)
for n in ('signing', 'goodbye', 'lastday'):
    piece(f'market/photo-{n}', 120, 80)

