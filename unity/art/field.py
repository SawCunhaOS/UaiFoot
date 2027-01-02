"""Pitch, goals, stands, ball, shadows and the small icons."""
import math
import random
from pathlib import Path

from PIL import Image, ImageDraw

from palette import KEYS, OUTLINE, rgb

W, H = 960, 600
LEFT, TOP, RIGHT, BOTTOM = 48, 60, 912, 552   # play area, right and bottom edges excluded
SX = (RIGHT - LEFT) / 105.0                   # pixels per metre along the length
SY = (BOTTOM - TOP) / 68.0                    # and across
CX, CY = (LEFT + RIGHT) // 2, (TOP + BOTTOM) // 2

LINE = rgb('#dfead2')
GRASS = [rgb('#3e8a3c'), rgb('#46963f')]
BLADE_D = [rgb('#377d37'), rgb('#3e8839')]
BLADE_L = [rgb('#4a9744'), rgb('#53a446')]
RUNOFF = rgb('#2d6a38')


def art(rows, colors):
    img = Image.new('RGBA', (len(rows[0]), len(rows)), (0, 0, 0, 0))
    for y, row in enumerate(rows):
        for x, ch in enumerate(row):
            if ch != '.':
                img.putpixel((x, y), rgb(colors[ch]) if isinstance(colors[ch], str) else colors[ch])
    return img


def ring(px, cx, cy, rx, ry, keep=lambda x, y: True, width=2):
    """Crisp elliptical line: pixels whose centre falls within the ring."""
    for y in range(int(cy - ry) - 2, int(cy + ry) + 3):
        for x in range(int(cx - rx) - 2, int(cx + rx) + 3):
            dx, dy = x + 0.5 - cx, y + 0.5 - cy
            outer = (dx / (rx + width / 2)) ** 2 + (dy / (ry + width / 2)) ** 2
            inner = (dx / (rx - width / 2)) ** 2 + (dy / (ry - width / 2)) ** 2
            if outer <= 1 < inner and keep(x, y) and 0 <= x < W and 0 <= y < H:
                px[x, y] = LINE


def pitch():
    rng = random.Random(7)
    img = Image.new('RGBA', (W, H), RUNOFF)
    px = img.load()
    d = ImageDraw.Draw(img)
    # run-off texture
    for _ in range(5200):
        x, y = rng.randrange(W), rng.randrange(H - 1)
        px[x, y] = px[x, y + 1] = rng.choice([rgb('#286033'), rgb('#33743c')])
    # mowed stripes
    n = 16
    band = (RIGHT - LEFT) / n
    for i in range(n):
        d.rectangle([LEFT + round(i * band), TOP, LEFT + round((i + 1) * band) - 1, BOTTOM - 1], fill=GRASS[i % 2])
    # blades: short vertical dashes, darker and lighter than their stripe
    for _ in range(15000):
        x, y = rng.randrange(LEFT, RIGHT), rng.randrange(TOP, BOTTOM - 2)
        s = int((x - LEFT) / band) % 2
        if rng.random() < 0.6:
            px[x, y] = px[x, y + 1] = BLADE_D[s]
        else:
            px[x, y] = BLADE_L[s]
    # worn turf in the goal mouths
    for gx in (LEFT + 16, RIGHT - 17):
        for _ in range(420):
            x, y = int(rng.gauss(gx, 9)), int(rng.gauss(CY, 17))
            if LEFT < x < RIGHT - 1:
                px[x, y] = rng.choice([rgb('#5f9140'), rgb('#738f45'), rgb('#4d8a3c')])

    def bar(x0, y0, x1, y1):
        d.rectangle([x0, y0, x1, y1], fill=LINE)

    def box(x0, y0, x1, y1):
        bar(x0, y0, x1, y0 + 1)
        bar(x0, y1 - 1, x1, y1)
        bar(x0, y0, x0 + 1, y1)
        bar(x1 - 1, y0, x1, y1)

    box(LEFT, TOP, RIGHT - 1, BOTTOM - 1)
    bar(CX - 1, TOP, CX, BOTTOM - 1)
    ring(px, CX, CY, 9.15 * SX, 9.15 * SY)
    d.ellipse([CX - 4, CY - 4, CX + 3, CY + 3], fill=LINE)
    for side in (0, 1):
        goal_x = LEFT if side == 0 else RIGHT
        s = 1 if side == 0 else -1
        for depth, half in ((16.5, 20.16), (5.5, 9.16)):
            a, b = goal_x, goal_x + s * round(depth * SX)
            box(min(a, b), CY - round(half * SY), max(a, b) - 1, CY + round(half * SY) - 1)
        spot = goal_x + s * round(11 * SX)
        d.rectangle([spot - 2, CY - 2, spot + 1, CY + 1], fill=LINE)
        area = goal_x + s * round(16.5 * SX)
        ring(px, spot, CY, 9.15 * SX, 9.15 * SY, keep=lambda x, y, s=s, area=area: (x + 0.5 - area) * s > 0)
    for cx, cy in ((LEFT + 1, TOP + 1), (RIGHT - 1, TOP + 1), (LEFT + 1, BOTTOM - 1), (RIGHT - 1, BOTTOM - 1)):
        ring(px, cx, cy, 10, 10, keep=lambda x, y: LEFT <= x < RIGHT and TOP <= y < BOTTOM)

    # dugouts and advertising boards along the near side
    for x0 in (CX - 170, CX + 86):
        d.rectangle([x0, 558, x0 + 83, 577], fill=rgb(OUTLINE))
        d.rectangle([x0 + 2, 560, x0 + 81, 575], fill=rgb('#6f7787'))
        d.rectangle([x0 + 2, 560, x0 + 81, 563], fill=rgb('#aab4c2'))
        for i in range(6):
            sx = x0 + 6 + i * 13
            d.rectangle([sx, 567, sx + 8, 575], fill=rgb('#394052'))
            d.rectangle([sx + 1, 567, sx + 7, 569], fill=rgb('#515a70'))
    boards(img, 581, 18, rng)
    return img


def boards(img, y, h, rng):
    """Advertising boards with invented shapes only, no lettering and no brands."""
    d = ImageDraw.Draw(img)
    colors = ['#7d3f45', '#33567e', '#8a7040', '#514776', '#356a68', '#8d8a8a']
    x, last = 0, None
    while x < img.width:
        w = 96
        c = rng.choice([c for c in colors if c != last])
        last = c
        ink = rgb('#262134') if c == '#8d8a8a' else rgb('#c9c5bd')
        d.rectangle([x, y, x + w - 1, y + h - 1], fill=rgb(OUTLINE))
        d.rectangle([x + 1, y + 1, x + w - 2, y + h - 2], fill=rgb(c))
        mid = y + h // 2
        kind = rng.randrange(3)
        for i in range(5):
            bx = x + 30 + i * 9
            if kind == 0:
                d.rectangle([bx, mid - 3, bx + 5, mid + 2], fill=ink)
                d.point((bx + 2, mid - 1), fill=rgb(c))
            elif kind == 1:
                d.polygon([(bx, mid + 3), (bx + 3, mid - 4), (bx + 6, mid + 3)], fill=ink)
            else:
                d.rectangle([bx, mid - 3 + i % 2 * 2, bx + 6, mid - 2 + i % 2 * 2], fill=ink)
                d.rectangle([bx, mid + 1 + i % 2, bx + 6, mid + 2 + i % 2], fill=ink)
        d.ellipse([x + 10, mid - 5, x + 20, mid + 4], fill=ink)
        x += w


def goal(left=True):
    """3/4 view. The mouth sits on the right edge (left goal) and is centred on y 52."""
    img = Image.new('RGBA', (32, 104), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    shade, net = rgb('#10202a', 70), rgb('#c9d1da', 235)
    # ground feet of the posts (f* at the back of the screen, n* in front), their tops, the net frame
    fb, nb = (29, 25), (29, 80)
    ft, nt = (23, 5), (23, 60)
    back_fg, back_ng = (4, 28), (4, 75)
    back_ft, back_nt = (7, 13), (7, 60)
    d.polygon([fb, nb, back_ng, back_fg], fill=shade)

    # net: a square mesh on the back and on the roof, lines every 4 px
    mesh = Image.new('RGBA', img.size, (0, 0, 0, 0))
    md = ImageDraw.Draw(mesh)
    for x in range(0, 32, 4):
        md.line([(x, 0), (x, 103)], fill=net)
    for y in range(1, 104, 4):
        md.line([(0, y), (31, y)], fill=net)
    mask = Image.new('L', img.size, 0)
    m = ImageDraw.Draw(mask)
    m.polygon([ft, nt, back_nt, back_ft], fill=255)              # roof
    m.polygon([back_ft, back_nt, back_ng, back_fg], fill=255)    # back
    m.polygon([nt, nb, back_ng, back_nt], fill=255)              # near side
    m.polygon([ft, fb, back_fg, back_ft], fill=255)              # far side
    haze = Image.new('RGBA', img.size, rgb('#dfe6ee', 45))
    img.paste(Image.alpha_composite(img, haze), (0, 0), mask)
    img.paste(Image.alpha_composite(img, mesh), (0, 0), mask)
    d = ImageDraw.Draw(img)
    rim = rgb('#8f9bab')
    for a, b in ((back_ft, back_nt), (back_fg, back_ft), (back_ng, back_nt), (back_ft, ft), (back_nt, nt),
                 (back_fg, fb), (back_ng, nb)):
        d.line([a, b], fill=rim)

    def tube(a, b):
        d.line([a, b], fill=rgb(OUTLINE), width=5)
        d.line([a, b], fill=rgb('#f6f7f2'), width=3)

    tube(fb, ft)
    tube(ft, nt)
    tube(nt, nb)
    # shaded side of the bar
    d.line([(ft[0] - 1, ft[1] + 1), (nt[0] - 1, nt[1] - 1)], fill=rgb('#b9c0cc'))
    return img if left else img.transpose(Image.FLIP_LEFT_RIGHT)


def stands():
    """960x56, two frames stacked: the second has people on their feet and arms in the air."""
    shirt = KEYS['shirt']
    skins = ['#eab48c', '#c78a61', '#9a6244', '#6e452f']
    hairs = ['#231d28', '#4a2c20', '#231d28', '#d3a54a', '#8a8794']
    others = [('#e8e4d6', '#b7b2a6'), ('#5a6488', '#404766'), ('#d8d3c4', '#a9a597'), ('#8b8794', '#65616f')]
    sheet = Image.new('RGBA', (W, 112), (0, 0, 0, 0))
    people = []
    rng = random.Random(11)
    for row, y in enumerate((1, 11, 21, 31)):
        x = (row % 2) * 4
        while x < W - 7:
            if not 112 <= (x % 120) + 3 <= 121 and rng.random() > 0.04:   # aisles and empty seats
                key = rng.random() < 0.8
                body = (shirt[0], shirt[1]) if key else rng.choice(others)
                if key and rng.random() < 0.3:
                    body = (shirt[1], shirt[2])
                people.append((x, y, body, rng.choice(skins), rng.choice(hairs), rng.random(), rng.random()))
            x += 8
    for frame in range(2):
        img = Image.new('RGBA', (W, 56), rgb('#3b3a4c'))
        d = ImageDraw.Draw(img)
        d.rectangle([0, 0, W, 1], fill=rgb(OUTLINE))
        for y in (11, 21, 31, 41):
            d.rectangle([0, y - 1, W, y], fill=rgb('#57566b'))
            d.rectangle([0, y + 1, W, y + 1], fill=rgb('#2a2938'))
        for x in range(112, W, 120):
            d.rectangle([x, 2, x + 8, 45], fill=rgb('#6b6a7f'))
            for y in range(4, 45, 4):
                d.rectangle([x, y, x + 8, y], fill=rgb('#4a495c'))
        for x, y, (body, dark), skin, hair, phase, style in people:
            up = frame == 1 and phase < 0.45
            if frame == 1 and phase > 0.75:
                y += 1
            y -= 1 if up else 0
            rows = [
                ".hhhh..",
                ".hsss..",
                ".ssss..",
                "..zs...",
                ".BBBBD.",
                "BBBBBDD",
                "BBBBBDD",
                "sBBBDDs",
                ".BBBDD.",
            ]
            if up:
                rows = [
                    "shhhh.s",
                    "shsss.s",
                    "Bssss.D",
                    "B.zs..D",
                    ".BBBBD.",
                    ".BBBBD.",
                    ".BBBBD.",
                    ".BBBDD.",
                    ".BBBDD.",
                ]
            person = art(rows, {'h': hair, 's': skin, 'z': '#5a3a30', 'B': body, 'D': dark})
            if not up and style < 0.5:
                person = person.transpose(Image.FLIP_LEFT_RIGHT)
            img.alpha_composite(person, (x, y))
        # banners and flags held by the fans, in the shirt colours; they wave on the second frame
        for k, bx in enumerate(range(46, W - 40, 240)):
            y = 13 + (k % 2) * 10
            for i in range(30):
                wave = (i // 5 + frame) % 2
                d.line([(bx + i, y + wave), (bx + i, y + wave + 8)], fill=rgb(shirt[1]))
                d.line([(bx + i, y + wave + 3), (bx + i, y + wave + 5)], fill=rgb('#f2eedf'))
                d.point((bx + i, y + wave), fill=rgb(shirt[0]))
                d.point((bx + i, y + wave + 8), fill=rgb(shirt[2]))
                d.point((bx + i, y + wave - 1), fill=rgb(OUTLINE))
                d.point((bx + i, y + wave + 9), fill=rgb(OUTLINE))
            fx = bx + 150
            d.line([(fx, 6), (fx, 30)], fill=rgb('#cfcabc'))
            lift = (k + frame) % 2
            d.polygon([(fx + 1, 6 + lift), (fx + 13, 8 + 2 * lift), (fx + 12, 15 + lift), (fx + 1, 14)],
                      fill=rgb(shirt[0] if k % 2 else shirt[1]), outline=rgb(OUTLINE))
        # front wall, rail and boards
        d.rectangle([0, 40, W, 55], fill=rgb(OUTLINE))
        d.rectangle([0, 41, W, 43], fill=rgb('#9aa0b4'))
        boards(img, 44, 12, random.Random(3))
        sheet.paste(img, (0, frame * 56))
    return sheet


BALL = [
    ["..oooo..", ".oggggo.", "oggddggo", "oggdddgo", "ogggdgGo", "odgggGdo", ".odgGGo.", "..oooo.."],
    ["..oooo..", ".oddggo.", "odgggggo", "ogggddgo", "oggdddGo", "ogggdGGo", ".ogGGdo.", "..oooo.."],
    ["..oooo..", ".ogggdo.", "ogggggdo", "oddgggGo", "oddggGGo", "ogggdGGo", ".ogddGo.", "..oooo.."],
    ["..oooo..", ".oggddo.", "odgggdgo", "oddggggo", "ogggggGo", "oggddGGo", ".ogdGGo.", "..oooo.."],
]


def ball():
    sheet = Image.new('RGBA', (32, 8), (0, 0, 0, 0))
    for i, rows in enumerate(BALL):
        sheet.paste(art(rows, {'o': OUTLINE, 'g': '#f7f5e8', 'G': '#b9b7c8', 'd': '#3d3850'}), (i * 8, 0))
    return sheet


def shadow():
    return art([
        "....aaaaaaaa....",
        "..aabbbbbbbbaa..",
        ".abbbbbbbbbbbba.",
        ".abbbbbbbbbbbba.",
        "..aabbbbbbbbaa..",
        "....aaaaaaaa....",
    ], {'a': (0, 0, 0, 55), 'b': (0, 0, 0, 95)})


def ball_shadow():
    return art([".abba.", "abbbba", ".abba."], {'a': (0, 0, 0, 60), 'b': (0, 0, 0, 100)})


def flag():
    sheet = Image.new('RGBA', (16, 16), (0, 0, 0, 0))
    frames = [
        ["oo......", "ogoooo..", "ogyyrro.", "ogyyrrro", "ogrryyo.", "ogrroo..", "ogoo....", "og......",
         "og......", "og......", "og......", "og......", "og......", "og......", "og......", "oo......"],
        ["oo......", "ogoo....", "ogyyoo..", "ogyyrrro", "ogrryyro", "ogoryyo.", "og.ooo..", "og......",
         "og......", "og......", "og......", "og......", "og......", "og......", "og......", "oo......"],
    ]
    for i, rows in enumerate(frames):
        sheet.paste(art(rows, {'o': OUTLINE, 'g': '#d9d9d0', 'y': '#f4c430', 'r': '#d83a34'}), (i * 8, 0))
    return sheet


def cards():
    rows = [".oooooo.", "olllllmo", "olmmmmmo", "olmmmmmo", "olmmmmmo", "olmmmmmo", "olmmmmmo", "ommmmmdo",
            "ommmmddo", ".oooooo."]
    sheet = Image.new('RGBA', (16, 10), (0, 0, 0, 0))
    sheet.paste(art(rows, {'o': OUTLINE, 'l': '#fff08a', 'm': '#f7c62f', 'd': '#c98b1c'}), (0, 0))
    sheet.paste(art(rows, {'o': OUTLINE, 'l': '#ff7a66', 'm': '#dd3333', 'd': '#9c1f2c'}), (8, 0))
    return sheet


def star():
    return art(["...oo...", "..olmo..", "ooolmooo", "olllmmmo", ".ommmmo.", ".ommdmo.", "ommooddo", "ooo..ooo"],
               {'o': OUTLINE, 'l': '#fff3a0', 'm': '#f7c62f', 'd': '#c98b1c'})


def build(out: Path):
    for name, img in (('pitch', pitch()), ('goal_left', goal(True)), ('goal_right', goal(False)),
                      ('stands', stands()), ('ball', ball()), ('shadow', shadow()),
                      ('ball_shadow', ball_shadow()), ('flag', flag()), ('cards', cards()), ('star', star())):
        img.save(out / f'{name}.png')
