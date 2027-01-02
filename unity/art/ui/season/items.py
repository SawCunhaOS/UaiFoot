"""What the cast holds or wears, from the one line of looks in inbox-events.md, and the hands that hold it."""
from .common import OUTLINE, SKINS, col, edge, ellipse_set, line_set, paint, poly_set, rect_set, shade, stamp_map
from draw import SHIRT, TRIM

# a fist seen from the front: thumb folded over the top, four fingers; a light, m mid, d dark, o outline
FIST = [
    '..oooooo..',
    '.oaaaaamo.',
    'oaoooooamo',
    'oaaaaaaomo',
    'odddddddmo',
    'oaaaaaaamo',
    'odddddddmo',
    '.oaaaaamdo',
    '..oooooo..',
]


def fist(img, p, x, y, flip=False):
    light, mid, deep = SKINS[p['skin']]
    stamp_map(img, FIST, x, y, {'o': OUTLINE, 'a': light, 'm': mid, 'd': deep if p['skin'] != 3 else OUTLINE}, flip)


def solid(img, mask, ramp, dark=(1, 1)):
    paint(img, edge(mask) & rect_set(0, 0, 48, 48), OUTLINE)
    shade(img, mask, ramp, dark=dark)


def sleeve(img, points, ramp):
    solid(img, poly_set(points), ramp, (2, 1))


def thermos(img, p, expr, top):
    body = rect_set(36, 35, 9, 13)
    solid(img, body, ('#5fb0e4', '#1a5189', '#1b3644'), (2, 1))
    cap_ = rect_set(37, 31, 7, 4)
    solid(img, cap_, ('#eef4f6', '#b8ccd6', '#556b80'))
    solid(img, rect_set(38, 28, 5, 3), ('#dd3333', '#9c1f2c', '#8e0f24'))
    paint(img, rect_set(36, 38, 9, 1) | rect_set(36, 44, 9, 1), '#b8ccd6')
    sleeve(img, [(34, 43), (47, 41), (48, 46), (36, 48)], SHIRT)     # the arm that pins it
    paint(img, line_set((37, 45), (46, 43)), TRIM[0])


def spoon(img, p, expr, top):
    handle = poly_set([(36, 43), (39, 45), (44, 32), (41.5, 31)])
    solid(img, handle, ('#c9854c', '#a9683a', '#6f4024'))
    bowl = ellipse_set(42, 27, 5, 5.8)
    solid(img, bowl, ('#c9854c', '#a9683a', '#6f4024'), (2, 2))
    inner = ellipse_set(42, 27.5, 3, 3.8)
    paint(img, inner, '#8a5030')
    paint(img, {q for q in inner if q[1] > 28 and q[0] > 41}, '#a9683a')
    paint(img, {(40, 24), (41, 23), (42, 23)}, '#fbf4d8')
    fist(img, p, 32, 39)


def apron_checks(img, p, expr, top):
    """Gingham in 2 pixel squares over the red of the bib."""
    for x, y in rect_set(15, 42, 19, 6):
        if img.getpixel((x, y)) in (col('#9c1f2c'), col('#dd3333')):
            odd = (x // 2) % 2 + (y // 2) % 2
            img.putpixel((x, y), col(('#8e0f24', '#dd3333', '#fbf4d8')[odd]))


def clipboard(img, p, expr, top):
    board = poly_set([(2, 36), (15, 35), (17, 48), (4, 48)])
    solid(img, board, ('#c9854c', '#a9683a', '#6f4024'))
    sheet = poly_set([(4, 38), (13.5, 37.5), (15, 48), (5.5, 48)])
    paint(img, sheet, '#ffffff')
    for y in (40, 42, 44, 46):
        paint(img, line_set((6, y), (12, y)) & sheet, '#7f9aac')
    paint(img, {(6, 42), (6, 46)}, '#dd3333')
    clip = rect_set(7, 34, 5, 3)
    solid(img, clip, ('#eef4f6', '#b8ccd6', '#556b80'))
    fist(img, p, 11, 41, True)


def pens(img, p, expr, top):
    pocket = rect_set(32, 44, 9, 4)
    for x, c in ((33, '#dd3333'), (36, '#1a5189'), (39, '#17121f')):
        paint(img, edge(rect_set(x, 40, 2, 5)), '#c9c5bd')
        paint(img, rect_set(x, 40, 2, 5), c)
        paint(img, {(x, 40)}, '#b8ccd6')
    paint(img, edge(pocket), '#85828e')
    paint(img, pocket, '#eef4f6')
    paint(img, rect_set(32, 44, 9, 1), '#b8ccd6')


def handkerchief(img, p, expr, top):
    m = poly_set([(31, 43), (33, 40), (34, 42), (36, 39.5), (37, 42), (39, 41), (38, 45), (31, 45)])
    paint(img, edge(m) & rect_set(0, 0, 48, 45), OUTLINE)
    paint(img, m, '#ffffff')
    paint(img, {q for q in m if q[1] > 42}, '#eef4f6')
    paint(img, rect_set(30, 45, 10, 1), '#0c1f29')


def keys(img, p, expr, top):
    """A caretaker sized ring, held from the top, with three keys fanned under it."""
    ring = ellipse_set(9, 38, 6.4, 6.4) - ellipse_set(9, 38, 4, 4)
    solid(img, ring, ('#eef4f6', '#b8ccd6', '#556b80'))
    gold, silver = ('#ffd21f', '#d57f24', '#7f4100'), ('#eef4f6', '#b8ccd6', '#556b80')
    for (x0, y0), (x1, y1), teeth, ramp in (((5, 42), (2, 46), ((3, 47), (4, 47)), gold),
                                            ((9, 44), (9, 47), ((11, 45), (11, 47)), silver),
                                            ((13, 42), (17, 45), ((16, 47), (18, 47)), gold)):
        k = line_set((x0, y0), (x1, y1)) | line_set((x0 + 1, y0), (x1 + 1, y1)) | set(teeth)
        solid(img, k, ramp)
    fist(img, p, 4, 27)


def needle(img, p, expr, top):
    """A needle tucked behind the ear, its red thread hanging."""
    pin = line_set((34, top + 16), (43, top + 9))
    paint(img, edge(pin) - pin, OUTLINE)
    paint(img, pin, '#eef4f6')
    paint(img, {(42, top + 10)}, '#556b80')                    # the eye of the needle
    paint(img, line_set((43, top + 10), (44, top + 13), (43, top + 17), (44, top + 21)), '#dd3333')


def boot_in_lap(img, p, expr, top):
    """A football boot seen from the side: high heel with its opening, round toe, stripes and studs."""
    boot = poly_set([(13, 34), (21, 34), (23, 39), (28, 40), (33, 41.5), (36, 43), (36, 45.5), (13, 45.5)])
    solid(img, boot, ('#c9854c', '#8a5030', '#4f2c1e'), (2, 1))
    paint(img, ellipse_set(17, 35.4, 3.6, 1.5), OUTLINE)                   # the opening
    for x, y in ((22, 38), (25, 39), (28, 40)):                             # crossed laces
        paint(img, {(x, y), (x + 1, y + 1), (x + 2, y + 2), (x + 2, y), (x, y + 2)}, '#fbf4d8')
    for x in (15, 19):
        paint(img, line_set((x, 44), (x + 4, 40)) | line_set((x + 1, 44), (x + 5, 40)), '#ffffff')
    paint(img, line_set((13, 45), (35, 45)), '#ebd999')                     # sole
    paint(img, line_set((12, 46), (36, 46)), OUTLINE)
    for x in (14, 20, 27, 33):
        paint(img, rect_set(x - 1, 47, 4, 1), OUTLINE)
        paint(img, rect_set(x, 47, 2, 1), '#b8ccd6')
    fist(img, p, 3, 39, True)


def horn(img, p, expr, top):
    """The supporter's horn, bell up, and the arm with club paint up to the elbow."""
    tube = poly_set([(38, 40), (42, 41), (45, 26), (42, 25)])
    solid(img, tube, ('#ffd21f', '#d57f24', '#7f4100'))
    bell = poly_set([(42, 27), (45, 28), (48, 20), (37, 18)])
    solid(img, bell, ('#ffd21f', '#d57f24', '#7f4100'), (2, 1))
    mouth = ellipse_set(42.5, 19.5, 5.2, 2.4)
    paint(img, edge(mouth), OUTLINE)
    paint(img, mouth, '#f7c62f')
    paint(img, ellipse_set(42.5, 19.5, 3.4, 1.2), '#7a3e00')
    arm = poly_set([(36, 42), (44, 40), (47, 48), (39, 48)])
    solid(img, arm, ('#ffffff', '#eef4f6', '#b8ccd6'), (2, 1))      # whitewash base of the banner
    for x, y in arm:
        if y >= 46 + (x % 3 == 0):                                  # ragged end at the elbow: bare skin
            img.putpixel((x, y), col(SKINS[p['skin']][1]))
        elif (x // 2 + y // 3) % 3 == 0:
            img.putpixel((x, y), col(SHIRT[0]))
    fist(img, p, 34, 36)
    for q in ((36, 37), (37, 37), (41, 39), (38, 42)):
        img.putpixel(q, col('#ffffff'))


def old_shirt(img, p, expr, top):
    """Years of wear: a patch, loose threads."""
    patch = rect_set(12, 43, 6, 4)
    paint(img, patch, '#77993a')
    for x, y in edge(patch):
        if (x + y) % 2 == 0 and y < 48:
            img.putpixel((x, y), col('#fbf4d8'))
    paint(img, {(29, 45), (30, 46), (31, 46), (20, 46), (21, 47)}, '#fbf4d8')


def red_mic(img, p, expr, top):
    stem = poly_set([(8, 40), (11, 39), (15, 48), (11, 48)])
    solid(img, stem, ('#85828e', '#4a4855', '#262134'))
    head = ellipse_set(8, 35.5, 5, 5.5)
    solid(img, head, ('#ff7a66', '#dd3333', '#9c1f2c'), (2, 2))
    for x, y in head:
        if (x + y) % 2 == 0 and x > 7 and y > 34:
            img.putpixel((x, y), col('#9c1f2c'))
    fist(img, p, 7, 40, True)


def glasses_chain(img, p, expr, top):
    ey = top + 12
    chain = line_set((11, ey + 3), (10, ey + 12), (13, ey + 18), (17, ey + 20))
    for i, q in enumerate(sorted(chain | {(47 - x, y) for x, y in chain}, key=lambda q: q[1])):
        paint(img, {q}, '#ffd21f' if q[1] % 2 else '#d57f24')


def knitting_bag(img, p, expr, top):
    """A big handbag with its clasp, and the needles and wool sticking out of it."""
    for x0, y0, x1, y1 in ((40, 43, 46, 29), (45, 43, 39, 31)):
        stick = line_set((x0, y0), (x1, y1))
        paint(img, edge(stick) - stick, OUTLINE)
        paint(img, stick, '#eef4f6')
        head = ellipse_set(x1 + 0.5, y1 + 0.5, 1.6, 1.6)
        solid(img, head, ('#ffd21f', '#d57f24', '#7f4100'))
    yarn = ellipse_set(42.5, 40, 4, 3.8)
    solid(img, yarn, (SHIRT[0], SHIRT[1], SHIRT[2]))
    paint(img, line_set((40, 39), (45, 41)) | line_set((41, 43), (44, 37)), SHIRT[0])
    handle = line_set((27, 42), (28, 37), (31, 35), (34, 35), (37, 37), (38, 42))
    paint(img, edge(handle) - handle, OUTLINE)
    paint(img, handle, '#c9854c')
    bag = poly_set([(24, 41), (43, 41), (46, 48), (21, 48)])
    solid(img, bag, ('#86b7a2', '#075a49', '#0c1f29'), (2, 1))
    paint(img, line_set((24, 43), (42, 43)), '#86b7a2')
    solid(img, rect_set(31, 42, 4, 3), ('#ffd21f', '#d57f24', '#7f4100'))


def notebook(img, p, expr, top):
    book = poly_set([(25, 38), (39, 36), (41, 48), (27, 48)])
    solid(img, book, ('#86e3bd', '#075a49', '#0c1f29'))
    page = poly_set([(27, 39.5), (38, 38), (39.5, 48), (28.5, 48)])
    paint(img, page, '#fbf4d8')
    for y in (42, 44, 46):
        paint(img, line_set((29, y), (37, y - 1)) & page, '#7f9aac')
    for x in range(27, 39, 3):
        paint(img, {(x, 38), (x, 39)}, '#b8ccd6')
    fist(img, p, 36, 40)


def pencil_ear(img, p, expr, top):
    x = 33 if p['head'] in ('child', 'long') else 34
    y = top + 8 if p['head'] == 'child' else top + 10
    stick = line_set((x, y), (x + 5, y + 8)) | line_set((x + 1, y), (x + 6, y + 8))
    paint(img, edge(stick) - stick, OUTLINE)
    paint(img, stick, '#ffd21f')
    paint(img, {(x + 5, y + 8), (x + 6, y + 8)}, '#f0bb95')
    paint(img, {(x, y), (x + 1, y)}, '#ff7a66')


def scissors(img, p, expr, top):
    """Big ribbon cutting scissors, held open under the chin line so they never cross the face."""
    for (x0, y0), (x1, y1) in (((7, 38), (2, 27)), ((7, 38), (13, 28))):
        blade = line_set((x0, y0), (x1, y1)) | line_set((x0 + 1, y0), (x1 + 1, y1))
        solid(img, blade, ('#eef4f6', '#b8ccd6', '#7f9aac'))
    for cx in (3.5, 12):
        loop = ellipse_set(cx, 43, 3.8, 4) - ellipse_set(cx, 43, 1.6, 1.8)
        solid(img, loop, ('#ffd21f', '#d57f24', '#7f4100'))
    paint(img, rect_set(7, 36, 2, 2), '#17121f')
    fist(img, p, 9, 39)
