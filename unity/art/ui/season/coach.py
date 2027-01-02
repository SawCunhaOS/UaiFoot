"""The eight coaches as 32x32 sprites, same proportions and key colours as the players, so the game
recolours them with the same rule: jacket = shirt, collar and stripe = trim, skin and hair by index.
Trousers are fixed dark and the trainers fixed white, whatever the club."""
from . import common  # noqa: F401  (sets the import path)
from rig import Frame, limb, stamp

from player import BOOTS, PELVIS_FRONT

# 11 wide, placed at column 11; row 0 is nine rows above the neck
HEADS = {
    'coach-1': [  # ponytail
        "...........",
        "...hhhhh...",
        "..hhhhhhH..",
        ".HHHHhhHHHh",
        ".HHsssHHHrH",
        ".zSsesSesHH",
        "..SsesSeSHj",
        "..SssssSSHj",
        "...SSzSS.j.",
        "....zzz....",
    ],
    'coach-2': [  # grey side part and moustache
        "...........",
        "...hhhhh...",
        "..hhhhhhH..",
        "..HHhhhhhH.",
        "..HssssssH.",
        ".zSsesSesz.",
        "..SsesSeS..",
        "..Shhhhhh..",
        "...SSzSS...",
        "....zzz....",
    ],
    'coach-3': [  # short grey curls, glasses, earrings
        "...hhhhh...",
        "..hhHhhHh..",
        ".hhhhHhhhh.",
        ".hHhhhhhHh.",
        ".HhsssssHH.",
        ".HsKeKKeKH.",
        ".gSsesSesg.",
        "..SssssSS..",
        "...SSzSS...",
        "....zzz....",
    ],
    'coach-4': [  # fade and short beard
        "...........",
        "...hhhhh...",
        "..hhhhhhh..",
        "..HHHHHHH..",
        "..jsssssj..",
        ".zSsesSesz.",
        "..SsesSeS..",
        "..jjSssjj..",
        "...jjjjj...",
        "....jjj....",
    ],
    'coach-5': [  # ginger bob
        "...........",
        "...hhhhh...",
        "..hhhhhhh..",
        ".hhhhhhhhH.",
        ".HhHhHHhHH.",
        ".HHsesSesHj",
        ".HSsesSeSHj",
        ".HHSsssSHHj",
        ".jj.SzS.jj.",
        "....zzz....",
    ],
    'coach-6': [  # bald, white sides, glasses, moustache
        "...........",
        "....sss....",
        "...sssss...",
        "..HsssssSH.",
        "..hsssssSh.",
        ".zhKeKKeKj.",
        "..SsssssS..",
        "...hhhhh...",
        "...SSzSS...",
        "....zzz....",
    ],
    'coach-7': [  # braids gathered on top
        "....hhh....",
        "...hHhHh...",
        "..HhHhHhH..",
        ".HhHhHhHhH.",
        ".hHsssssHh.",
        ".HzsesSeszH",
        ".h.SesSeS.h",
        ".H.SsssSS.H",
        ".h..SSzS..h",
        ".H...zzz..H",
    ],
    'coach-8': [  # twists and goatee
        "..h.h.h.h..",
        ".hhhhhhhhh.",
        ".hHhHhHhHh.",
        ".HHHHhHHHH.",
        "..HssssssH.",
        ".zSsesSesz.",
        "..SsesSeS..",
        "..SssssSS..",
        "...SSjSS...",
        "....jjj....",
    ],
}
MOUTH_ROW = {'coach-2': 8, 'coach-6': 8}

JACKET = [
    ".rryvyRR.",
    "rrrryRRRR",
    ".rrRGRRR.",
    ".rRRGRRq.",
    ".rRRGRRq.",
    ".qyyyyqq.",
]
SHOE = ["gGg", "GGG"]
HAND = ["sS", "SS"]
PANTS = {'p': 'K', 'P': 'k', 'Q': 'e'}
SLEEVE = [(1.0, 'shirt')]
CUFF = [(0.55, 'shirt'), (0.75, 'trim'), (1.0, 'skin')]


def face(coach, mouth=None, shut=False):
    rows = [list(r) for r in HEADS[coach]]
    if shut:
        for j in (5, 6):
            for i in range(2, 9):
                if rows[j][i] == 'e':
                    rows[j][i] = 'S' if j == 5 else 'z'
    m = MOUTH_ROW.get(coach, 7)
    if mouth == 'open':
        rows[m][5] = rows[m][6] = 'e'
    elif mouth == 'smile':
        rows[m][4] = rows[m][7] = 'z'
        rows[m][5] = rows[m][6] = 'e'
    elif mouth == 'frown':
        rows[m][5] = rows[m][6] = 'z'
    return [''.join(r) for r in rows]


def pants(layer):
    return {k: PANTS.get(v, v) for k, v in layer.items()}


def arm(shoulder, elbow, hand):
    return limb([shoulder, elbow, hand], [2, 2], [SLEEVE, CUFF])


def coach_frame(coach, bob=0, al=None, ar=None, head=0, lean=0, mouth=None, shut=False, front_arms=False,
                hl=None, hr=None, knees=0):
    """al/ar: (elbow, hand) of the screen left and right arm. hl/hr: extra hand stamps (rows, x, y).
    front_arms: the arms go over the head (head in hands, fists up)."""
    f = Frame()
    neck_y = 13 + bob
    hip_y = 19 + bob
    for x, knee_x in ((14, 14 - knees), (18, 18 + knees)):
        f.add(pants(limb([(x, hip_y + 1), (knee_x, 22 + bob // 2), (x, 25)], [3, 3],
                         [[(1.0, 'shorts')], [(1.0, 'shorts')]])), sep=True)
        f.add(stamp(SHOE, x - 1, 26), sep=True)
    f.add(pants(stamp(PELVIS_FRONT, 12, hip_y - 1)))
    f.add(stamp(JACKET, 12, neck_y), sep=True)
    sl, sr = (11, neck_y + 1), (20, neck_y + 1)
    head_layer = stamp(face(coach, mouth, shut), 11 + lean, neck_y - 9 + head)
    if not front_arms:
        f.add(arm(sl, *al), sep=True)
        f.add(arm(sr, *ar), sep=True)
        f.add(head_layer, sep=True)
    else:
        f.add(head_layer, sep=True)
        f.add(arm(sl, *al), sep=True)
        f.add(arm(sr, *ar), sep=True)
    for h in (hl, hr):
        if h:
            f.add(stamp(h[0], h[1], h[2]), sep=True)
    f.outline()
    return f


def idle(c):
    up = (((10, 16), (10, 19)), ((21, 16), (21, 19)))
    down = (((10, 17), (10, 20)), ((21, 17), (21, 20)))
    return [coach_frame(c, 0, *up), coach_frame(c, 1, *down), coach_frame(c, 0, *up, shut=True),
            coach_frame(c, 1, *down)]


def point(c):
    rest = ((10, 16), (10, 19))
    hip = ((8, 17), (11, 19))               # the other hand on the hip
    finger = ["sss", "SS."]
    return [
        coach_frame(c, 0, rest, ((22, 17), (21, 15)), mouth='open'),
        coach_frame(c, 0, hip, ((24, 15), (26, 14)), hr=(finger, 27, 13), mouth='open', lean=1),
        coach_frame(c, 1, hip, ((24, 15), (27, 13)), hr=(finger, 28, 12), mouth='smile', lean=1),
        coach_frame(c, 0, hip, ((24, 15), (26, 14)), hr=(finger, 27, 13), mouth='open', lean=1),
    ]


def clap(c):
    return [
        coach_frame(c, 0, ((8, 18), (10, 15)), ((23, 18), (21, 15)), mouth='open'),
        coach_frame(c, 0, ((8, 18), (12, 16)), ((23, 18), (19, 16)), mouth='smile'),
        coach_frame(c, 1, ((9, 20), (14, 17)), ((22, 20), (17, 17)), mouth='smile', hl=(HAND, 14, 16),
                    hr=(HAND, 16, 16)),
        coach_frame(c, 0, ((8, 19), (11, 16)), ((23, 19), (20, 16)), mouth='open'),
    ]


def arms_up(c):
    return [
        coach_frame(c, 1, ((8, 17), (8, 13)), ((23, 17), (23, 13)), mouth='open', knees=1),
        coach_frame(c, 0, ((7, 12), (6, 7)), ((24, 12), (25, 7)), mouth='smile', front_arms=True,
                    hl=(HAND, 5, 5), hr=(HAND, 25, 5)),
        coach_frame(c, -1, ((7, 10), (7, 4)), ((24, 10), (24, 4)), mouth='open', shut=True, front_arms=True,
                    hl=(HAND, 6, 2), hr=(HAND, 24, 2)),
        coach_frame(c, 0, ((7, 12), (6, 7)), ((24, 12), (25, 7)), mouth='smile', front_arms=True,
                    hl=(HAND, 5, 5), hr=(HAND, 25, 5)),
    ]


def head_in_hands(c):
    def pose(bob, lean, head):
        # palms against the temples, fingers up into the hair, elbows wide
        left = (["s.", "Ss", "SS"], 10 + lean, 9 + bob + head - 1)
        right = ([".s", "sS", "SS"], 20 + lean, 9 + bob + head - 1)
        return coach_frame(c, bob, ((6, 15 + bob), (10 + lean, 12 + bob)), ((25, 15 + bob), (21 + lean, 12 + bob)),
                           head=head, lean=lean, mouth='frown', shut=True, front_arms=True, hl=left, hr=right)
    return [pose(1, 0, 1), pose(1, -1, 1), pose(1, 0, 1), pose(1, 1, 1)]


# name, fps, loop, builder
CLIPS = [('idle', 3, True, idle), ('point', 8, True, point), ('clap', 10, True, clap),
         ('arms-up', 8, True, arms_up), ('head-in-hands', 4, True, head_in_hands)]


def build(out):
    for coach in HEADS:
        for name, fps, loop, fn in CLIPS:
            frames = [f.image() for f in fn(coach)]
            out.strip(f'coach/{coach}-{name}', frames, fps, loop, pivot=[16, 28])
