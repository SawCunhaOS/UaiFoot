#!/usr/bin/env python3
"""Checks the sprites against the contract in docs/technical/architecture.md. Exit code 1 on any failure."""
import json
import sys
from pathlib import Path

from PIL import Image

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).parent))
from palette import KEYS, OUTLINE, allowed_player_colors, rgb  # noqa: E402

SPRITES = Path(__file__).resolve().parents[1] / 'Assets/UaiFoot/Resources/Sprites'
THREE = ['idle', 'run', 'kick']
SIDE_ONLY = ['header', 'slide', 'celebrate', 'hurt', 'gk_idle', 'gk_dive', 'gk_hold']
# clips off the ball, appended after the match ones
SCENE_CLIPS = {('breathe', 'down'), ('talk', 'down'), ('walk', 'side'), ('juggle', 'down'), ('sit', 'down'),
               ('jump', 'down'), ('clap', 'down')}
GROUNDED = {'idle', 'kick', 'gk_idle', 'gk_hold', 'breathe', 'talk', 'sit', 'clap'}   # a foot on the pivot line in every frame
SIZES = {'pitch': (960, 600), 'goal_left': (32, 104), 'goal_right': (32, 104), 'stands': (960, 112),
         'ball': (32, 8), 'shadow': (16, 6), 'ball_shadow': (6, 3), 'flag': (16, 16), 'cards': (16, 10),
         'star': (8, 8)}

failures = []
checks = 0


def check(ok, message):
    global checks
    checks += 1
    if not ok:
        failures.append(message)


def load(name):
    return Image.open(SPRITES / f'{name}.png').convert('RGBA')


def colors(img):
    return {c for _, c in img.getcolors(img.width * img.height)}


def main():
    meta = json.loads((SPRITES / 'player.json').read_text())
    sheet = load('player')
    check((meta['cell'], meta['pivotX'], meta['pivotY']) == (32, 16, 28), 'player.json: cell/pivot')
    clips = meta['clips']
    wanted = {(n, d) for n in THREE for d in ('side', 'down', 'up')} | {(n, 'side') for n in SIDE_ONLY} | SCENE_CLIPS
    got = [(c['name'], c['dir']) for c in clips]
    check(set(got) == wanted and len(got) == len(wanted), f'clip list differs: {set(got) ^ wanted}')
    check(sorted(c['row'] for c in clips) == list(range(len(clips))), 'rows are not 0..n-1')
    cols = max(c['count'] for c in clips)
    check(sheet.size == (cols * 32, len(clips) * 32), f'sheet size {sheet.size}')

    allowed = allowed_player_colors()
    outline = rgb(OUTLINE)
    alphas = {c[3] for c in colors(sheet)}
    check(alphas <= {0, 255}, f'half transparent pixels: {alphas}')
    stray = {c for c in colors(sheet) if c[3] and c not in allowed}
    check(not stray, f'colours outside the palette: {sorted(stray)[:8]}')

    frames = 0
    for clip in clips:
        label = f"{clip['name']}/{clip['dir']}"
        check(clip['fps'] > 0 and isinstance(clip['loop'], bool), f'{label}: fps/loop')
        previous = None
        for col in range(cols):
            cell = sheet.crop((col * 32, clip['row'] * 32, col * 32 + 32, clip['row'] * 32 + 32))
            box = cell.getchannel('A').getbbox()
            if col >= clip['count']:
                check(box is None, f'{label}: pixels after the last frame (column {col})')
                continue
            frames += 1
            check(box is not None, f'{label} {col}: empty frame')
            if box is None:
                continue
            left, top, right, bottom = box
            check(left > 0 and top > 0 and right < 32 and bottom < 32, f'{label} {col}: touches the border {box}')
            lowest = bottom - 1
            check(lowest <= 28, f'{label} {col}: pixels below the pivot line (row {lowest})')
            if clip['name'] in GROUNDED:
                check(lowest == 28, f'{label} {col}: feet at row {lowest}, not 28')
            if clip['name'] in ('idle', 'run'):
                check(abs((left + right) / 2 - 16) <= 2.5, f'{label} {col}: off centre {box}')
            px = cell.load()
            holes = sum(1 for y in range(1, 31) for x in range(1, 31)
                        if px[x, y][3] and px[x, y] != outline
                        and any(not px[i, j][3] for i, j in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1))))
            check(holes == 0, f'{label} {col}: {holes} pixels without outline')
            data = cell.tobytes()
            check(data != previous, f'{label} {col}: same as the previous frame')
            previous = data

    # every clip a field player uses must show all the recolourable regions
    for clip in clips:
        row = sheet.crop((0, clip['row'] * 32, sheet.width, clip['row'] * 32 + 32))
        present = colors(row)
        for region, tones in KEYS.items():
            check(any(rgb(t) in present for t in tones), f"{clip['name']}/{clip['dir']}: no {region} key colour")

    for name, size in SIZES.items():
        img = load(name)
        check(img.size == size, f'{name}.png is {img.size}, expected {size}')
        check(img.getchannel('A').getbbox() is not None, f'{name}.png is empty')

    keys = {r: {rgb(t) for t in tones} for r, tones in KEYS.items()}
    every_key = set().union(*keys.values())
    for name in SIZES:
        found = colors(load(name)) & every_key
        if name == 'stands':
            check(found and found <= keys['shirt'], 'stands.png: people must use shirt key colours only')
        else:
            check(not found, f'{name}.png: uses key colours')
    stands = load('stands')
    for i in range(2):
        check(colors(stands.crop((0, 56 * i, 960, 56 * i + 56))) & keys['shirt'], f'stands frame {i}: no crowd')
    check(stands.crop((0, 0, 960, 56)).tobytes() != stands.crop((0, 56, 960, 112)).tobytes(), 'stands: equal frames')
    ball = load('ball')
    check(len({ball.crop((i * 8, 0, i * 8 + 8, 8)).tobytes() for i in range(4)}) == 4, 'ball: frames repeat')
    for name in ('shadow', 'ball_shadow'):
        cs = colors(load(name))
        check(all(c[:3] == (0, 0, 0) and c[3] < 255 for c in cs), f'{name}.png: must be black with alpha')
    pitch = load('pitch')
    check(pitch.getchannel('A').getextrema() == (255, 255), 'pitch.png: not opaque')
    line = rgb('#dfead2')
    for point in ((48, 200), (911, 200), (300, 60), (300, 551), (479, 200), (183, 200), (776, 200)):
        check(pitch.getpixel(point) == line, f'pitch.png: no line at {point}')
    for point in ((47, 200), (912, 200), (300, 59), (300, 552)):
        check(pitch.getpixel(point) != line, f'pitch.png: line spills outside the play area at {point}')

    for message in failures:
        print('FAIL', message)
    print(f'{checks} checks, {len(failures)} failures; {len(clips)} clips, {frames} frames, sheet {sheet.size[0]}x{sheet.size[1]}')
    return 1 if failures else 0


if __name__ == '__main__':
    sys.exit(main())
