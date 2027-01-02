"""Player and goalkeeper sheet. Every pose below is placed joint by joint, in cell pixels.
Feet stand on row 28 (bottom outline), centre column 16. Side view faces right."""
import json
from pathlib import Path

from PIL import Image

from palette import tone
from rig import CELL, Frame, limb, line, stamp

# ---------------------------------------------------------------- hand drawn stamps
HEAD_SIDE = [
    "..hhhhh..",
    ".hhhhhhh.",
    "HHHHhhhhh",
    "HHHHHHssh",
    "jHHHHssss",
    "jHHsHsses",
    ".jHzHsses",
    "..jSsssss",
    "...zzSS..",
]
# same head with the eye shut and the mouth open
HEAD_SIDE_HURT = HEAD_SIDE[:5] + [
    "jHHsHssss",
    ".jHzHsezz",
    "..jSssees",
    "...zzSS..",
]
HEAD_FRONT = [
    "..hhhhh..",
    ".HhhhhhH.",
    "HHHHhhHHH",
    "HHssHsssj",
    "zSsesSesz",
    ".SsesSeS.",
    ".SssssSS.",
    "..SSzSS..",
    "...zzz...",
]
HEAD_BACK = [
    "..hhhhh..",
    ".hhhhhhH.",
    "HhhhhHHHj",
    "HHHhHHHHj",
    "jHHHHHHjj",
    "zjHHHHjjz",
    ".jjHHjjj.",
    "..Sjjjz..",
    "...SSz...",
]
TORSO_SIDE = [
    "..qyyYr",
    "qRRRRyr",
    "qRRRRRr",
    "qRRRRRr",
    "qRRRRRr",
    ".qRRRR.",
]
TORSO_FRONT = [
    ".rryyyRR.",
    "rrrrsRRRR",
    ".rrRyRRR.",
    ".rRRRRyq.",
    ".rRRRRRq.",
    ".qRRRRqq.",
]
TORSO_BACK = [
    ".rrRRRRR.",          # the head covers this row
    "rrRYYYRRR",          # collar: the only trim on the back, no number on the sheet
    ".rRRRRRR.",
    ".rRRRRRq.",
    ".rRRRRRq.",
    ".qRRRRqq.",
]
PELVIS_SIDE = [
    "QPPPPp",
    "QPPPpp",
]
PELVIS_FRONT = [
    ".pPPPPPQ.",
    ".pPPQPPQ.",
]
# boots: (stamp, dx, dy) from the ankle
BOOTS = {
    'flat': (["kKK.", "kkkk"], -1, 1),
    'down': (["kK.", "kkk", ".kk"], -2, 0),
    'up':   (["..kK", "kkkk", "kk.."], -1, -0),
    'toe':  (["..K", ".kk", "kkk", "kk."], 0, -2),
    'kick': (["kKK.", "kkkk"], 0, 0),
    'lie':  (["kK", "kk", "kk"], 0, -1),
    'front': (["kKk", "kkk"], -1, 1),
    'strike': ([".kkk.", "kKKKk", "kKgKk", ".kkk."], -2, -1),
    'sole': (["kkk", "kKk"], -1, 1),
}
GLOVE = [".gg", "ggg", "GG."]
GLOVE_FRONT = ["gg", "gg", "GG"]
BALL_HELD = [
    ".ggg.",
    "ggdgg",
    "gdddg",
    "ggdgG",
    ".GGG.",
]

SLEEVE = [(0.65, 'shirt'), (0.82, 'trim'), (1.0, 'skin')]
SKIN = [(1.0, 'skin')]
THIGH = [(0.55, 'shorts'), (1.0, 'skin')]
SHIN = [(0.15, 'skin'), (1.0, 'socks')]


def P(x, y):
    return (x, y)


def leg(hip, knee, ankle, far=False, thigh_w=3, shin_w=2):
    return limb([hip, knee, ankle], [thigh_w, shin_w], [THIGH, SHIN], far=far)


def boot(ankle, kind, far=False):
    rows, dx, dy = BOOTS[kind]
    if far:
        rows = [r.replace('K', 'k') for r in rows]
    return stamp(rows, ankle[0] + dx, ankle[1] + dy)


def arm(shoulder, elbow, hand, far=False, gloves=False):
    layer = limb([shoulder, elbow, hand], [2, 2], [SLEEVE, SKIN], far=far)
    if gloves:
        layer.update(stamp(GLOVE, hand[0] - 1, hand[1] - 1))
    return layer


def tilted_torso(neck, hip):
    """Torso for poses that leave the vertical: a thick bone shaded from above."""
    mask = set()
    for t, x, y in line((neck[0], neck[1] + 1), hip):
        w = 6 if t < 0.6 else 5
        ox, oy = int(x - w / 2 + 1), int(y - w / 2 + 1)
        for i in range(w):
            for j in range(w):
                if not ((i in (0, w - 1)) and (j in (0, w - 1))):
                    mask.add((ox + i, oy + j))
    out = {}
    for (x, y) in mask:
        lit = (x, y - 1) not in mask
        dark = (x, y + 1) not in mask
        out[(x, y)] = tone('shirt', 0 if lit else 2 if dark else 1)
    # collar at the neck end
    for d in (-1, 0, 1):
        if (neck[0] + d, neck[1] + 1) in out:
            out[(neck[0] + d, neck[1] + 1)] = 'y' if d >= 0 else 'Y'
    return out


# ---------------------------------------------------------------- side view
def side(neck=(16, 13), hip=(15, 19), ln=None, lf=None, an=None, af=None,
         head=(0, 0), gloves=False, ball=None, tilt=False, face=HEAD_SIDE):
    """ln/lf: (knee, ankle, boot); an/af: (elbow, hand). n is the near side, f the far one."""
    f = Frame()
    sh_n = (neck[0] - 2, neck[1] + 1)
    sh_f = (neck[0] + 1, neck[1] + 1)
    if af:
        f.add(arm(sh_f, *af, far=True, gloves=gloves))
    hip_f = (hip[0] + 1, hip[1] + 1)
    hip_n = (hip[0], hip[1] + 1)
    f.add(leg(hip_f, lf[0], lf[1], far=True))
    f.add(boot(lf[1], lf[2], far=True))
    if tilt:
        f.add(limb([hip, hip], [5], [[(1.0, 'shorts')]]), sep=True)
        f.add(tilted_torso(neck, hip), sep=True)
    else:
        f.add(stamp(PELVIS_SIDE, hip[0] - 2, hip[1]), sep=True)
        f.add(stamp(TORSO_SIDE, neck[0] - 3, neck[1], shear=neck[0] - hip[0] - 1), sep=True)
    f.add(leg(hip_n, ln[0], ln[1]), sep=True)
    f.add(boot(ln[1], ln[2]), sep=True)
    hx, hy = neck[0] - 4 + head[0], neck[1] - 8 + head[1]
    f.add(stamp(face, hx, hy), sep=True)
    if ball:
        f.add(stamp(BALL_HELD, *ball), sep=True)
    if an:
        f.add(arm(sh_n, *an, gloves=gloves), sep='under')
    f.outline()
    return f


# ---------------------------------------------------------------- front / back view
def upright(view, bob=0, ll=None, lr=None, al=None, ar=None, lean=0, face=None, head=0, ball=None,
            stamp_ball=None):
    """view 'down' (faces the camera) or 'up'. l/r are the screen left and right.
    face: another front head; head: extra rows for the head; ball: top left of a ball in front."""
    f = Frame()
    neck_y = 13 + bob
    hip_y = 19 + bob
    front = view == 'down'
    legs = [(14, ll), (18, lr)]
    # the foot further from the camera goes first
    legs.sort(key=lambda it: it[1][1][1], reverse=not front)
    for x, (knee, ankle, kind) in legs:
        f.add(leg((x, hip_y + 1), knee, ankle, shin_w=3), sep=True)
        f.add(boot(ankle, kind), sep=True)
    f.add(stamp(PELVIS_FRONT, 12, hip_y - 1), sep=False)
    # shorts reach over the thighs, split in the middle
    for x, (knee, ankle, kind) in legs:
        f.add(limb([(x, hip_y), ((x + knee[0]) // 2, (hip_y + knee[1]) // 2)], [3], [[(1.0, 'shorts')]]))
    f.add(stamp(TORSO_FRONT if front else TORSO_BACK, 12, neck_y), sep=True)
    f.add(arm((11, neck_y + 1), *al), sep=True)
    f.add(arm((20, neck_y + 1), *ar), sep=True)
    f.add(stamp(face or (HEAD_FRONT if front else HEAD_BACK), 12 + lean, neck_y - 8 + head), sep=True)
    if ball:
        f.add(stamp(stamp_ball or BALL_HELD, *ball), sep=True)
    f.outline()
    return f


def mirror_pose(d):
    """Swap left and right of a front/back pose around column 16."""
    m = lambda p: (32 - p[0], p[1])
    mleg = lambda l: (m(l[0]), m(l[1]), l[2])
    # arms are 2 px wide, so their mirror is one column to the left
    marm = lambda a: tuple((31 - p[0], p[1]) for p in a)
    return dict(bob=d['bob'], ll=mleg(d['lr']), lr=mleg(d['ll']), al=marm(d['ar']), ar=marm(d['al']))


# ---------------------------------------------------------------- clips
def idle_side():
    stand = dict(ln=(P(16, 22), P(16, 25), 'flat'), lf=(P(13, 22), P(12, 25), 'flat'))
    return [
        side(an=(P(13, 16), P(13, 19)), af=(P(19, 16), P(19, 19)), **stand),
        side(neck=(16, 14), an=(P(13, 17), P(13, 20)), af=(P(19, 17), P(19, 20)), **stand),
    ]


def run_side():
    a = side(neck=(17, 13), hip=(15, 19),
             ln=(P(19, 22), P(21, 24), 'up'), lf=(P(12, 21), P(9, 22), 'down'),
             an=(P(12, 16), P(10, 18)), af=(P(21, 17), P(23, 14)))
    b = side(neck=(17, 14), hip=(15, 20),
             ln=(P(18, 22), P(16, 25), 'flat'), lf=(P(15, 22), P(11, 21), 'down'),
             an=(P(13, 17), P(14, 20)), af=(P(20, 18), P(22, 17)))
    c = side(neck=(17, 12), hip=(15, 18),
             ln=(P(13, 21), P(10, 23), 'down'), lf=(P(20, 20), P(19, 23), 'flat'),
             an=(P(19, 15), P(22, 13)), af=(P(13, 14), P(11, 16)))
    d = side(neck=(17, 13), hip=(15, 19),
             ln=(P(12, 21), P(9, 22), 'down'), lf=(P(19, 22), P(21, 24), 'up'),
             an=(P(19, 17), P(22, 15)), af=(P(13, 15), P(10, 17)))
    e = side(neck=(17, 14), hip=(15, 20),
             ln=(P(16, 22), P(11, 21), 'down'), lf=(P(18, 22), P(16, 25), 'flat'),
             an=(P(16, 18), P(18, 19)), af=(P(15, 17), P(14, 19)))
    g = side(neck=(17, 12), hip=(15, 18),
             ln=(P(20, 20), P(19, 23), 'flat'), lf=(P(13, 21), P(10, 23), 'down'),
             an=(P(12, 15), P(11, 18)), af=(P(20, 14), P(23, 12)))
    return [a, b, c, d, e, g]


def upright_idle(view):
    arms = dict(al=(P(10, 16), P(10, 19)), ar=(P(21, 16), P(21, 19)))
    legs = dict(ll=(P(14, 22), P(14, 25), 'front'), lr=(P(18, 22), P(18, 25), 'front'))
    down = dict(al=(P(10, 17), P(10, 20)), ar=(P(21, 17), P(21, 20)))
    return [upright(view, 0, **legs, **arms), upright(view, 1, **legs, **down)]


def upright_run(view):
    sole = 'front' if view == 'down' else 'sole'
    contact = dict(bob=0, ll=(P(14, 22), P(14, 25), 'front'), lr=(P(19, 21), P(19, 22), sole),
                   al=(P(9, 15), P(9, 16)), ar=(P(22, 17), P(20, 19)))
    low = dict(bob=1, ll=(P(14, 23), P(14, 25), 'front'), lr=(P(19, 22), P(19, 21), sole),
               al=(P(9, 17), P(10, 19)), ar=(P(22, 17), P(22, 19)))
    high = dict(bob=-1, ll=(P(14, 21), P(14, 24), sole), lr=(P(19, 21), P(18, 22), 'front'),
                al=(P(9, 15), P(11, 17)), ar=(P(23, 13), P(23, 12)))
    seq = [contact, low, high, mirror_pose(contact), mirror_pose(low), mirror_pose(high)]
    return [upright(view, **p) for p in seq]


def kick_side():
    return [
        # wind-up: support foot planted, kicking leg cocked behind
        side(neck=(17, 13), hip=(15, 19),
             lf=(P(18, 22), P(17, 25), 'flat'), ln=(P(11, 21), P(8, 20), 'down'),
             an=(P(18, 16), P(22, 15)), af=(P(12, 14), P(10, 13))),
        side(neck=(15, 14), hip=(15, 20),
             lf=(P(18, 22), P(17, 25), 'flat'), ln=(P(15, 23), P(11, 23), 'down'),
             an=(P(17, 17), P(20, 17)), af=(P(12, 15), P(9, 14))),
        # contact
        side(neck=(13, 14), hip=(15, 19),
             lf=(P(16, 22), P(15, 25), 'flat'), ln=(P(20, 22), P(23, 23), 'kick'),
             an=(P(9, 16), P(7, 18)), af=(P(18, 15), P(20, 13))),
        # follow through
        side(neck=(12, 13), hip=(14, 18),
             lf=(P(15, 22), P(14, 25), 'flat'), ln=(P(21, 18), P(24, 15), 'toe'),
             an=(P(8, 14), P(6, 12)), af=(P(17, 13), P(19, 10))),
    ]


def kick_upright(view):
    front = view == 'down'
    stand = (P(14, 22), P(14, 25), 'front')
    wind = dict(bob=0, ll=stand, lr=(P(20, 21), P(21, 20), 'front' if front else 'sole'),
                al=(P(8, 15), P(6, 16)), ar=(P(22, 17), P(22, 19)))
    swing = dict(bob=1, ll=stand, lr=(P(19, 23), P(20, 23), 'front'),
                 al=(P(8, 16), P(6, 15)), ar=(P(23, 16), P(23, 18)))
    if front:   # the boot comes at the camera: lower and larger
        hit = dict(bob=0, ll=stand, lr=(P(18, 22), P(18, 24), 'strike'),
                   al=(P(8, 15), P(6, 13)), ar=(P(23, 15), P(25, 16)))
        follow = dict(bob=-1, ll=stand, lr=(P(16, 22), P(13, 23), 'strike'),
                      al=(P(8, 13), P(7, 11)), ar=(P(23, 16), P(24, 18)))
    else:       # away from the camera: the boot shows past the hip
        hit = dict(bob=0, ll=stand, lr=(P(21, 21), P(23, 21), 'sole'),
                   al=(P(8, 15), P(6, 13)), ar=(P(23, 15), P(25, 16)))
        follow = dict(bob=-1, ll=stand, lr=(P(20, 19), P(22, 17), 'sole'),
                      al=(P(8, 13), P(7, 11)), ar=(P(23, 16), P(24, 18)))
    return [upright(view, **p) for p in (wind, swing, hit, follow)]


def header():
    return [
        side(neck=(16, 16), hip=(13, 21),
             ln=(P(18, 22), P(15, 25), 'flat'), lf=(P(17, 22), P(11, 25), 'flat'),
             an=(P(10, 18), P(8, 20)), af=(P(12, 17), P(9, 17))),
        side(neck=(14, 11), hip=(15, 17), head=(-1, 0),
             ln=(P(16, 21), P(12, 23), 'down'), lf=(P(15, 20), P(10, 20), 'down'),
             an=(P(18, 13), P(21, 11)), af=(P(20, 11), P(23, 9))),
        side(neck=(18, 11), hip=(15, 17), head=(1, 1),
             ln=(P(13, 20), P(10, 23), 'down'), lf=(P(12, 19), P(8, 20), 'down'),
             an=(P(11, 13), P(8, 12)), af=(P(13, 11), P(10, 8))),
        side(neck=(17, 15), hip=(15, 20),
             ln=(P(18, 22), P(17, 25), 'flat'), lf=(P(15, 23), P(11, 25), 'flat'),
             an=(P(19, 18), P(21, 20)), af=(P(12, 16), P(10, 18))),
    ]


def slide():
    return [
        side(neck=(15, 15), hip=(14, 20),
             ln=(P(19, 22), P(22, 24), 'up'), lf=(P(12, 23), P(9, 24), 'down'),
             an=(P(10, 17), P(7, 19)), af=(P(19, 17), P(22, 16))),
        side(neck=(11, 17), hip=(14, 23), tilt=True,
             ln=(P(19, 23), P(23, 25), 'up'), lf=(P(18, 21), P(16, 25), 'flat'),
             an=(P(7, 21), P(6, 25)), af=(P(17, 18), P(20, 17))),
        side(neck=(9, 19), hip=(14, 24), tilt=True,
             ln=(P(20, 25), P(26, 25), 'toe'), lf=(P(19, 21), P(19, 25), 'flat'),
             an=(P(5, 23), P(3, 25)), af=(P(15, 19), P(18, 18))),
        side(neck=(13, 17), hip=(14, 23), tilt=True,
             ln=(P(20, 23), P(22, 25), 'flat'), lf=(P(12, 25), P(8, 25), 'down'),
             an=(P(10, 21), P(11, 25)), af=(P(19, 19), P(21, 21))),
    ]


def celebrate():
    return [
        # running off with one fist raised
        side(neck=(16, 13), hip=(15, 19),
             ln=(P(19, 22), P(21, 24), 'up'), lf=(P(12, 21), P(9, 22), 'down'),
             an=(P(10, 12), P(9, 7)), af=(P(21, 17), P(23, 15))),
        side(neck=(16, 16), hip=(14, 21),
             ln=(P(19, 23), P(17, 25), 'flat'), lf=(P(16, 23), P(11, 25), 'flat'),
             an=(P(10, 18), P(9, 21)), af=(P(19, 19), P(21, 21))),
        # leap, both arms to the sky
        side(neck=(15, 12), hip=(15, 18),
             ln=(P(18, 21), P(15, 23), 'down'), lf=(P(13, 20), P(10, 22), 'down'),
             an=(P(9, 10), P(8, 5)), af=(P(21, 10), P(23, 5))),
        side(neck=(15, 11), hip=(15, 17), head=(-1, 0),
             ln=(P(19, 19), P(16, 22), 'down'), lf=(P(13, 20), P(9, 20), 'down'),
             an=(P(9, 7), P(7, 3)), af=(P(21, 7), P(23, 3))),
        # landing, fist pump
        side(neck=(17, 16), hip=(14, 21),
             ln=(P(19, 23), P(17, 25), 'flat'), lf=(P(13, 25), P(8, 25), 'down'),
             an=(P(12, 20), P(17, 19)), af=(P(21, 19), P(23, 15))),
        side(neck=(15, 13), hip=(15, 19),
             ln=(P(18, 22), P(19, 25), 'flat'), lf=(P(13, 22), P(11, 25), 'flat'),
             an=(P(9, 14), P(8, 9)), af=(P(21, 14), P(22, 9))),
    ]


def hurt():
    return [
        # the knock: folds back, one leg off the ground
        side(face=HEAD_SIDE_HURT, neck=(12, 14), hip=(15, 19), head=(-1, 0),
             lf=(P(16, 22), P(15, 25), 'flat'), ln=(P(21, 20), P(20, 23), 'flat'),
             an=(P(8, 14), P(6, 11)), af=(P(17, 13), P(20, 11))),
        side(face=HEAD_SIDE_HURT, neck=(10, 18), hip=(16, 22), tilt=True, head=(-1, 0),
             lf=(P(20, 20), P(25, 21), 'toe'), ln=(P(21, 23), P(25, 25), 'up'),
             an=(P(6, 21), P(4, 25)), af=(P(13, 14), P(15, 12))),
        # on the turf holding the shin
        side(face=HEAD_SIDE_HURT, neck=(9, 21), hip=(15, 24), tilt=True,
             lf=(P(21, 25), P(26, 25), 'toe'), ln=(P(21, 19), P(23, 23), 'flat'),
             an=(P(15, 21), P(20, 21)), af=(P(15, 18), P(21, 19))),
        side(face=HEAD_SIDE_HURT, neck=(9, 20), hip=(15, 24), tilt=True, head=(0, -1),
             lf=(P(21, 25), P(26, 25), 'toe'), ln=(P(19, 18), P(22, 21), 'flat'),
             an=(P(13, 21), P(18, 19)), af=(P(14, 16), P(20, 17))),
    ]


def gk_idle():
    legs = dict(ln=(P(19, 22), P(17, 25), 'flat'), lf=(P(13, 22), P(10, 25), 'flat'), gloves=True)
    base = lambda dy, h: side(neck=(16, 14 + dy), hip=(14, 20 + (1 if dy > 1 else 0)),
                              an=(P(16, 19 + dy), P(21, 18 + h)), af=(P(21, 17 + dy), P(24, 14 + h)), **legs)
    return [base(0, 0), base(1, 0), base(2, 1), base(1, 1)]


def gk_dive():
    return [
        side(neck=(17, 17), hip=(13, 21), gloves=True,
             ln=(P(18, 23), P(14, 25), 'flat'), lf=(P(16, 22), P(9, 25), 'flat'),
             an=(P(16, 22), P(21, 21)), af=(P(21, 19), P(24, 18))),
        side(neck=(18, 15), hip=(13, 20), tilt=True, gloves=True,
             ln=(P(11, 23), P(8, 25), 'down'), lf=(P(17, 22), P(13, 24), 'down'),
             an=(P(22, 13), P(26, 10)), af=(P(23, 16), P(27, 14))),
        side(neck=(19, 14), hip=(13, 18), tilt=True, gloves=True,
             ln=(P(9, 20), P(5, 23), 'down'), lf=(P(9, 17), P(5, 19), 'down'),
             an=(P(23, 11), P(27, 8)), af=(P(24, 14), P(28, 12))),
        # full stretch, airborne
        side(neck=(19, 16), hip=(12, 17), tilt=True, gloves=True, head=(0, 1),
             ln=(P(8, 18), P(4, 19), 'down'), lf=(P(8, 14), P(4, 14), 'down'),
             an=(P(23, 16), P(28, 14)), af=(P(23, 11), P(28, 10))),
        side(neck=(19, 22), hip=(12, 24), tilt=True, gloves=True,
             ln=(P(8, 25), P(4, 25), 'down'), lf=(P(7, 22), P(4, 21), 'down'),
             an=(P(23, 25), P(28, 24)), af=(P(24, 19), P(28, 19))),
    ]


def gk_hold():
    legs = dict(ln=(P(17, 22), P(17, 25), 'flat'), lf=(P(13, 22), P(12, 25), 'flat'), gloves=True)
    return [
        side(neck=(15, 13), an=(P(15, 19), P(21, 18)), af=(P(19, 15), P(23, 15)), ball=(18, 14), **legs),
        side(neck=(15, 14), an=(P(15, 20), P(21, 19)), af=(P(19, 16), P(23, 16)), ball=(18, 15), **legs),
    ]


# ---------------------------------------------------------------- off the ball (menus and scenes)
def face_front(mouth='shut', shut=False):
    """HEAD_FRONT with another mouth, or with the eyes shut."""
    rows = list(HEAD_FRONT)
    if shut:
        rows[4] = "zSsssSssz"
        rows[5] = ".SzzsSzzS"
    if mouth == 'open':
        rows[6] = ".SsseeSS."
    elif mouth == 'wide':
        rows[6] = ".SseeeSS."
        rows[7] = "..SSeSS.."
    elif mouth == 'smile':
        rows[6] = ".SsesseS."
        rows[7] = "..SSeeS.."
    return rows


JUGGLE_BALL = [
    ".ggd.",
    "ggggd",
    "gddgg",
    "gddgG",
    ".GGd.",
]
STAND = dict(ll=(P(14, 22), P(14, 25), 'front'), lr=(P(18, 22), P(18, 25), 'front'))
REST = dict(al=(P(10, 16), P(10, 19)), ar=(P(21, 16), P(21, 19)))
LOW = dict(al=(P(10, 17), P(10, 20)), ar=(P(21, 17), P(21, 20)))
WIDE = dict(al=(P(9, 17), P(9, 20)), ar=(P(22, 17), P(22, 20)))


def breathe():
    return [
        upright('down', 0, **STAND, **REST),
        upright('down', 1, **STAND, **LOW),
        upright('down', 1, **STAND, **WIDE, lean=1),        # looks to the side
        upright('down', 0, **STAND, **REST, face=face_front(shut=True)),
    ]


def talk():
    return [
        upright('down', 0, **STAND, al=REST['al'], ar=(P(22, 17), P(23, 16)), face=face_front('smile')),
        upright('down', 0, **STAND, al=REST['al'], ar=(P(23, 16), P(24, 13)), face=face_front('open')),
        upright('down', 0, **STAND, al=(P(9, 17), P(8, 16)), ar=(P(23, 15), P(25, 12)), face=face_front('wide'),
                head=-1),
        upright('down', 1, **STAND, al=LOW['al'], ar=(P(23, 17), P(24, 15)), face=face_front('open'), lean=1),
    ]


def walk_side():
    def pose(y, ln, lf, an, af):
        return side(neck=(16, y), hip=(15, y + 6), ln=ln, lf=lf, an=an, af=af)
    fwd = (P(18, 22), P(20, 24), 'up')
    back = (P(14, 22), P(11, 24), 'down')
    load_ = (P(18, 22), P(17, 25), 'flat')
    trail = (P(13, 22), P(9, 23), 'down')
    stand = (P(16, 22), P(15, 25), 'flat')
    swing = (P(20, 21), P(12, 22), 'down')     # knee ahead, foot trailing in the air
    return [
        pose(13, fwd, back, (P(12, 16), P(11, 19)), (P(20, 16), P(22, 18))),
        pose(14, load_, trail, (P(12, 17), P(12, 20)), (P(20, 17), P(21, 20))),
        pose(12, stand, swing, (P(14, 15), P(14, 18)), (P(18, 15), P(19, 18))),
        pose(13, back, fwd, (P(18, 16), P(20, 18)), (P(15, 16), P(13, 18))),
        pose(14, trail, load_, (P(17, 17), P(19, 20)), (P(15, 17), P(14, 20))),
        pose(12, swing, stand, (P(15, 15), P(16, 18)), (P(17, 15), P(17, 18))),
    ]


def juggle():
    stand_l, stand_r = STAND['ll'], STAND['lr']
    up_r = (P(20, 22), P(20, 23), 'front')
    half_r = (P(19, 22), P(19, 24), 'front')
    out = dict(al=(P(8, 15), P(6, 16)), ar=(P(23, 15), P(25, 16)))
    mid = dict(al=(P(9, 16), P(7, 18)), ar=(P(22, 16), P(24, 18)))
    right = [
        dict(bob=0, ll=stand_l, lr=up_r, lean=1, ball=(18, 19), **out),
        dict(bob=0, ll=stand_l, lr=half_r, lean=1, ball=(17, 16), **mid),
        dict(bob=1, ll=stand_l, lr=stand_r, face=face_front('open'), ball=(14, 13), **mid),
        dict(bob=0, ll=stand_l, lr=stand_r, lean=-1, ball=(11, 16), **out),
    ]
    left = []
    for d in right:
        m = mirror_pose(d)
        m.update(face=d.get('face'), lean=-d.get('lean', 0), ball=(27 - d['ball'][0], d['ball'][1]))
        left.append(m)
    return [upright('down', stamp_ball=JUGGLE_BALL, **p) for p in right + left]


def sitting(drop):
    """On the turf, seen from the front: knees up and apart, forearms resting on them, head bowed."""
    f = Frame()
    neck_y = 16 + drop
    f.add(stamp(PELVIS_FRONT, 12, 22))
    f.add(stamp(TORSO_FRONT, 12, neck_y), sep=True)
    for hip_x, knee_x, ankle_x in ((14, 10, 11), (18, 22, 21)):
        f.add(limb([(hip_x, 24), (knee_x, 21)], [4], [[(0.75, 'shorts'), (1.0, 'skin')]]), sep=True)
        f.add(limb([(knee_x, 21), (ankle_x, 25)], [3], [[(0.25, 'skin'), (1.0, 'socks')]]), sep=True)
        f.add(boot((ankle_x, 25), 'front'), sep=True)
    # arms over the knees, hands hanging inside
    f.add(arm((11, neck_y + 1), (10, 20), (13, 22)), sep=True)
    f.add(arm((20, neck_y + 1), (21, 20), (18, 22)), sep=True)
    f.add(stamp(face_front(shut=drop > 0), 12, neck_y - 7 + drop), sep=True)
    f.outline()
    return f


def sit():
    return [sitting(0), sitting(1)]


def jump():
    joy = face_front('wide')
    return [
        # crouch, arms swung back
        upright('down', 3, ll=(P(12, 23), P(13, 25), 'front'), lr=(P(20, 23), P(19, 25), 'front'),
                al=(P(8, 19), P(8, 22)), ar=(P(23, 19), P(23, 22))),
        # push off
        upright('down', 0, **STAND, al=(P(8, 14), P(6, 13)), ar=(P(23, 14), P(25, 13)), face=face_front('open')),
        upright('down', -2, ll=(P(14, 20), P(14, 23), 'front'), lr=(P(18, 20), P(18, 23), 'front'),
                al=(P(8, 11), P(6, 7)), ar=(P(23, 11), P(25, 7)), face=joy),
        # apex: knees out, fists to the sky
        upright('down', -3, ll=(P(11, 19), P(12, 21), 'front'), lr=(P(21, 19), P(20, 21), 'front'),
                al=(P(8, 7), P(8, 3)), ar=(P(23, 7), P(23, 3)), face=joy),
        upright('down', -1, ll=(P(13, 21), P(13, 23), 'front'), lr=(P(19, 21), P(19, 23), 'front'),
                al=(P(7, 12), P(5, 9)), ar=(P(24, 12), P(26, 9)), face=joy),
        # land
        upright('down', 2, ll=(P(12, 23), P(13, 25), 'front'), lr=(P(20, 23), P(19, 25), 'front'),
                al=(P(7, 16), P(5, 17)), ar=(P(24, 16), P(26, 17)), face=face_front('smile')),
    ]


def clap():
    happy = face_front('smile')
    shout = face_front('open')
    return [
        upright('down', 0, **STAND, al=(P(8, 16), P(9, 13)), ar=(P(23, 16), P(22, 13)), face=shout),
        upright('down', 0, **STAND, al=(P(8, 18), P(12, 15)), ar=(P(23, 18), P(19, 15)), face=happy),
        upright('down', 1, **STAND, al=(P(9, 20), P(15, 16)), ar=(P(22, 20), P(16, 16)), face=happy),
        upright('down', 0, **STAND, al=(P(8, 19), P(10, 16)), ar=(P(23, 19), P(21, 16)), face=shout),
    ]


CLIPS = [
    # name, dir, fps, loop, builder
    ('idle', 'side', 2, True, idle_side),
    ('idle', 'down', 2, True, lambda: upright_idle('down')),
    ('idle', 'up', 2, True, lambda: upright_idle('up')),
    ('run', 'side', 12, True, run_side),
    ('run', 'down', 12, True, lambda: upright_run('down')),
    ('run', 'up', 12, True, lambda: upright_run('up')),
    ('kick', 'side', 12, False, kick_side),
    ('kick', 'down', 12, False, lambda: kick_upright('down')),
    ('kick', 'up', 12, False, lambda: kick_upright('up')),
    ('header', 'side', 10, False, header),
    ('slide', 'side', 10, False, slide),
    ('celebrate', 'side', 9, True, celebrate),
    ('hurt', 'side', 6, False, hurt),
    ('gk_idle', 'side', 6, True, gk_idle),
    ('gk_dive', 'side', 12, False, gk_dive),
    ('gk_hold', 'side', 2, True, gk_hold),
    # rows are only ever appended: the ones above must not move
    ('breathe', 'down', 3, True, breathe),
    ('talk', 'down', 8, True, talk),
    ('walk', 'side', 8, True, walk_side),
    ('juggle', 'down', 10, True, juggle),
    ('sit', 'down', 2, True, sit),
    ('jump', 'down', 10, True, jump),
    ('clap', 'down', 8, True, clap),
]


def build(out: Path):
    rows = [(n, d, fps, loop, fn()) for n, d, fps, loop, fn in CLIPS]
    cols = max(len(r[4]) for r in rows)
    sheet = Image.new('RGBA', (cols * CELL, len(rows) * CELL), (0, 0, 0, 0))
    clips = []
    for r, (name, direction, fps, loop, frames) in enumerate(rows):
        for c, frame in enumerate(frames):
            try:
                sheet.paste(frame.image(), (c * CELL, r * CELL))
            except ValueError as err:
                raise ValueError(f'{name} {direction} frame {c}: {err}')
        clips.append({'name': name, 'dir': direction, 'row': r, 'count': len(frames), 'fps': fps, 'loop': loop})
    sheet.save(out / 'player.png')
    (out / 'player.json').write_text(json.dumps(
        {'cell': CELL, 'pivotX': 16, 'pivotY': 28, 'clips': clips}, indent=1) + '\n')
    return sheet
