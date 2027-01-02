"""Renders the sound of the two films and the seamless title loop.
python3 soundtrack.py OUTDIR  -> vinheta.wav, abertura.wav, title.wav and stems.json with the levels."""
import json
import subprocess
import sys
from pathlib import Path

import numpy as np
from scipy import ndimage, signal
from scipy.io import wavfile

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).parent))
import score as S  # noqa: E402
import synth as Y  # noqa: E402

SR = Y.SR
TARGET_LUFS = -16.0
CEILING = 10 ** (-1.6 / 20)


class Mix:
    def __init__(self, seconds):
        self.n = int(round(seconds * SR))
        self.buses = {k: np.zeros((self.n, 2)) for k in ('music', 'radio', 'fx', 'send')}

    def add(self, x, at, gain=1.0, pan=0.0, bus='fx', verb=0.0, wrap=False):
        i = int(round(at * SR))
        if i < 0:
            x, i = x[-i:], 0
        l, r = np.cos((pan + 1) * np.pi / 4) * 1.414, np.sin((pan + 1) * np.pi / 4) * 1.414
        st = np.stack([x * l, x * r], 1) * gain
        targets = [(bus, 1.0)] + ([('send', verb)] if verb else [])
        for name, k in targets:
            buf = self.buses[name]
            if wrap:      # what passes the end comes back at the start: the loop has no seam
                idx = (i + np.arange(len(st))) % self.n
                np.add.at(buf, idx, st * k)
            else:
                m = min(len(st), self.n - i)
                if m > 0:
                    buf[i:i + m] += st[:m] * k

    def reverb(self, wrap=False, seconds=1.3, level=.9):
        r = Y.rng(5)
        n = int(seconds * SR)
        t = np.arange(n) / SR
        send = self.buses['send']
        out = np.zeros((self.n, 2))
        for c in range(2):
            ir = Y.lp(r.uniform(-1, 1, n), 5200) * np.exp(-t / (seconds * .22))
            ir[:int(.012 * SR)] = 0
            ir *= level / np.sqrt((ir ** 2).sum())
            wet = signal.fftconvolve(send[:, c], ir)
            if wrap:
                tail = wet[self.n:]
                out[:, c] = wet[:self.n]
                out[:len(tail), c] += tail
            else:
                out[:, c] = wet[:self.n]
        return out


# ------------------------------------------------------------------ the band
def play_melody(m, notes, t0, gain=.2, voice='lead', octave=1.0, bus='music', pan=0.0, wrap=False, harmony=False):
    for beat, length, name in notes:
        f = Y.hz(name) * octave
        at = t0 + beat * S.BEAT
        dur = length * S.BEAT * .94
        if voice == 'lead':
            glide = Y.hz('D5') * octave if name == 'G5' and beat in (.5, 3.5) else None
            x = Y.lead(f, dur, glide_from=glide)
        elif voice == 'flute':
            x = Y.flute(f, dur)
        else:
            x = Y.pluck(f, max(.5, dur * 1.6), .7)
        m.add(x, at, gain, pan, bus, verb=.22, wrap=wrap)
        if harmony:
            m.add(Y.pluck(f / 2, max(.4, dur * 1.4), .8, 9), at, gain * .7, -.35, bus, verb=.1, wrap=wrap)


def groove(m, t0, chord, level=1.0, parts=('surdo', 'pandeiro', 'bass', 'cavaco'), bus='music', wrap=False,
           first_beat=0, last_beat=4):
    notes, (root, fifth) = S.CHORDS[chord]
    six = S.BEAT / 4
    lo, hi = first_beat * 4, last_beat * 4

    def put(x, at, gain, pan=0.0, verb=0.0):
        m.add(x, at, gain * level, pan, bus, verb, wrap)

    for i in range(lo, hi):
        at = t0 + i * six
        swing = .012 if i % 2 else 0.0
        if 'surdo' in parts and i % 4 == 0:
            beat = i // 4
            if beat % 2:
                put(Y.surdo(False), at, .5, 0, .08)
            else:
                put(Y.surdo(True, 82), at, .24)
        if 'kick' in parts and i % 8 == 0:
            put(Y.kick(), at, .3)
        if 'pandeiro' in parts:
            a = S.PANDEIRO_ACCENT[i % 4]
            put(Y.pandeiro('jingle', 21 + i % 5), at + swing, .11 * a, .35)
            if i % 8 == 0 or i % 16 == 14:
                put(Y.pandeiro('thumb'), at, .17, .3)
            if i % 8 == 4:
                put(Y.pandeiro('slap', 25 + i), at, .14, .3, .06)
        if 'tamborim' in parts and i in S.TAMBORIM_HITS:
            put(Y.snare(11 + i, True), at + swing, .14, -.4, .08)
        if 'snare' in parts and i % 8 == 4:
            put(Y.snare(15), at, .2, -.1, .15)
        if 'cavaco' in parts and i in S.CAVACO_HITS:
            for k, name in enumerate(notes):
                put(Y.pluck(Y.hz(name), .17, .9, 3 + k), at + swing + k * .008, .085, -.45, .08)
        if 'triangle' in parts:
            put(Y.triangle(i % 4 == 2), at, .022 if i % 4 != 2 else .03, .55)
        if 'agogo' in parts:
            for pos, high in S.AGOGO_HITS:
                if pos == i:
                    put(Y.agogo(high), at, .055, -.55, .12)
    if 'bass' in parts:
        for half in (0, 2):
            for off, length, which in S.BASS_332:
                if first_beat <= half + off < last_beat:
                    put(Y.bass(Y.hz(fifth if which else root), length * S.BEAT), t0 + (half + off) * S.BEAT, .27)


def fill_roll(m, t_end, beats=1.0, gain=.16):
    n = int(beats * 4)
    for i in range(n):
        at = t_end - (n - i) * S.BEAT / 4
        m.add(Y.tom(110 + i * 28), at, gain * (.5 + .5 * i / n), -.3 + .6 * i / n, 'music', .1)


# ------------------------------------------------------------------ vinheta, 4.5 s
def vinheta():
    m = Mix(4.5)
    # three touches that climb
    for at, note, pan in ((.40, 'D5', .25), (.90, 'E5', .15), (1.40, 'G5', 0)):
        m.add(Y.ball_kick(.6), at, .55, pan, verb=.15)
        m.add(Y.bell(Y.hz(note), .7), at, .16, pan, 'music', .3)
    for i in range(16):
        m.add(Y.pandeiro('jingle', 5 + i), i * .125, .07 * S.PANDEIRO_ACCENT[i % 4], .3, 'music')
    m.add(Y.whoosh(.5, 3, 300, 2500), 1.55, .12, verb=.2)
    m.add(Y.ball_kick(1.2, 77), 2.0, .8, verb=.2)
    m.add(Y.riser(.42, 250, 7000), 2.0, .35, verb=.2)
    # the hit that becomes the name
    m.add(Y.kick(), 2.42, .9)
    m.add(Y.surdo(False, 52), 2.42, .8, verb=.3)
    m.add(Y.cymbal(1.4), 2.42, .16, verb=.4)
    for i in range(34):       # the pieces flying into place
        m.add(Y.bell(Y.hz(['G5', 'B5', 'D6', 'E6', 'A5'][i % 5]) * 2, .16), 2.52 + i * .017, .03, ((i * 7) % 11 - 5) / 6, verb=.5)
    # sound logo: G B D, then the "uai"
    for at, note in ((3.0, 'G4'), (3.125, 'B4'), (3.25, 'D5')):
        m.add(Y.bell(Y.hz(note), 1.0), at, .17, 0, 'music', .4)
        m.add(Y.pluck(Y.hz(note), .8, .8), at, .25, -.2, 'music', .2)
    m.add(Y.lead(Y.hz('D5'), .12, False), 3.375, .16, 0, 'music', .3)
    m.add(Y.lead(Y.hz('G5'), .7, True, Y.hz('D5')), 3.5, .22, 0, 'music', .4)
    m.add(Y.bell(Y.hz('G5'), 1.0), 3.5, .14, .1, 'music', .5)
    m.add(Y.pad([Y.hz('G3'), Y.hz('B3'), Y.hz('D4')], 1.2, .05), 3.25, .2, 0, 'music', .3)
    m.add(Y.bass(Y.hz('G2'), .6), 3.5, .35, 0, 'music')
    m.add(Y.surdo(False), 3.5, .55, verb=.2)
    m.add(Y.agogo(True), 3.25, .12, -.4, 'music', .3)
    m.add(Y.agogo(False), 3.375, .12, .4, 'music', .3)
    m.add(Y.ball_kick(.4), 3.62, .3, .6)
    m.add(Y.bell(Y.hz('D6'), .6), 3.9, .06, .5, verb=.6)
    return m


# ------------------------------------------------------------------ abertura, 42 s
def _radio_chain(x, opening):
    """AM speaker: narrow band, a little drive and crackle; `opening` 0..1 per sample restores the full band."""
    narrow = np.stack([np.tanh(Y.bp(x[:, c], 380, 3000) * 2.6) / 2.1 for c in range(2)], 1)
    mono = narrow.mean(1, keepdims=True)
    narrow = narrow * .25 + mono * .75
    return narrow * (1 - opening[:, None]) + x * opening[:, None]


def abertura():
    m = Mix(42.0)
    hz = Y.hz

    # ---- 0-4: dawn
    m.add(Y.pad([hz('G3'), hz('B3'), hz('D4')], 2.6, 1.0), 0.0, .17, 0, 'music', .4)
    m.add(Y.pad([hz('C3'), hz('G3'), hz('E4')], 2.4, .8), 2.0, .16, 0, 'music', .4)
    m.add(Y.bass(hz('G2'), 1.8), .1, .12, 0, 'music')
    for i, (at, note) in enumerate(((.5, 'D4'), (.75, 'G4'), (1.0, 'B4'), (1.5, 'A4'), (2.0, 'C5'), (2.25, 'B4'), (2.5, 'G4'),
                                    (3.0, 'E4'), (3.5, 'D4'))):
        m.add(Y.pluck(hz(note), 1.4, .45), at, .27, -.25 + i * .06, 'music', .35)
    m.add(Y.flute(hz('D5'), .22), 2.75, .07, .3, 'music', .6)
    m.add(Y.flute(hz('G5'), .9), 3.0, .08, .3, 'music', .6)
    m.add(Y.birds(3.6, 53, 11), .1, .07, -.4, verb=.35)
    m.add(Y.birds(3.0, 71, 6), .8, .05, .6, verb=.35)
    m.add(Y.rooster(), 2.15, .12, -.55, verb=.5)
    m.add(Y.lp(Y.noise(int(4.2 * SR), 8), 320) * np.clip(Y.tline(4.2) / 1.0, 0, 1) * np.clip((4.2 - Y.tline(4.2)) / .6, 0, 1),
          0, .14)
    # ---- 3.5-4.4 tuning, then the theme comes out of the radio
    m.add(Y.static(.85), 3.55, .14, 0, verb=.1)
    m.add(Y.static(.25, 91), 5.72, .04, 0)
    for bar, t0 in enumerate((4.0, 6.0, 8.0)):
        chord, notes = S.HOOK[bar]
        play_melody(m, notes, t0, .3, bus='radio')
        groove(m, t0, chord, .9, ('pandeiro', 'cavaco', 'bass') if bar else ('pandeiro', 'cavaco'), bus='radio',
               last_beat=3 if bar == 2 else 4)
    m.add(Y.noise(int(6.0 * SR), 33) * (Y.rng(34).random(int(6.0 * SR)) > .9985), 4.0, .10, 0, 'radio')
    # the rally against the wall
    for at in (6.5, 7.5, 8.5):
        m.add(Y.ball_kick(.8), at, .62, -.25, verb=.12)
        m.add(Y.scratch(.06, 5), at - .05, .05, -.25)
    for at in (7.0, 8.0):
        m.add(Y.wall_hit(), at, .6, .45, verb=.22)
    m.add(Y.wall_hit(30), 7.33, .16, .2)          # the bounce
    m.add(Y.wall_hit(31), 8.33, .16, .2)
    # ---- 8.5-10: the eyes, the held breath
    m.add(Y.heartbeat(), 8.55, .6)
    m.add(Y.whoosh(.28, 6, 600, 1800), 9.08, .07, .2)     # arm across the brow
    m.add(Y.riser(1.0, 200, 7000), 9.0, .33, 0, verb=.25)
    for i in range(12):
        m.add(Y.snare(3 + i, True), 9.25 + i * .0625, .05 + i * .012, -.2 + i * .03, verb=.1)
    # ---- 10: the strike, the full band
    m.add(Y.ball_kick(1.4, 99), 10.0, 1.0, verb=.3)
    m.add(Y.kick(), 10.0, .9)
    m.add(Y.cymbal(1.8), 10.0, .2, verb=.35)
    # ---- 10-26: the eight bars of the hook
    for i, (chord, notes) in enumerate(S.HOOK):
        t0 = 10.0 + i * S.BAR
        parts = ['surdo', 'pandeiro', 'bass', 'cavaco']
        if i in (2, 3):
            parts += ['tamborim', 'agogo']
        if i in (4, 5):
            parts += ['triangle']
        if i in (6, 7):
            parts += ['tamborim', 'triangle']
        level = .92 if i >= 3 else 1.0
        last = i == 7
        groove(m, t0, chord, level, tuple(parts), last_beat=2 if last else 4)
        play_melody(m, notes[:1] if last else notes, t0, .23, harmony=i < 3)
        if i in (0, 2, 4, 6):
            m.add(Y.pad([hz(n) / 2 for n in S.CHORDS[chord][0]], 2.0, .1), t0, .09, 0, 'music', .2)
    # era changes: a sweep into each and a crash on each
    for at in (12.0, 13.5, 15.0):
        m.add(Y.whoosh(.4, 40 + int(at), 500, 7000), at - .28, .16, .0, verb=.25)
        m.add(Y.cymbal(.9, int(at * 3)), at, .11, verb=.3)
        m.add(Y.surdo(False), at, .45)
    # crowds of each era
    def swell(x, a=.15, r=.25):
        t = Y.tline(len(x) / SR)[:len(x)]
        return x * np.clip(t / a, 0, 1) * np.clip((t[-1] - t) / r, 0, 1)

    m.add(swell(Y.crowd(1.7, 1, .6)), 10.4, .05, -.2)
    m.add(swell(Y.rain(1.65)), 11.95, .11)
    m.add(swell(Y.crowd(1.6, 2, .7, .2)), 12.0, .08, .2)
    m.add(Y.lp(Y.noise(int(1.2 * SR), 12), 140) * np.exp(-Y.tline(1.2) / .4), 12.64, .5, verb=.3)      # thunder
    m.add(swell(Y.crowd(1.6, 3, 1.0, .4)), 13.5, .12)
    m.add(swell(Y.crowd(1.15, 4, 1.2, .9), .1, .1), 15.0, .17)
    m.add(Y.wall_hit(44), 15.72, .7, verb=.3)      # caught
    m.add(Y.ball_kick(.9, 45), 15.72, .7, verb=.3)
    # ---- management
    for at, dur in ((16.07, .1), (16.18, .1), (16.29, .1), (16.40, .1), (16.62, .34), (17.02, .2), (17.27, .3),
                    (17.62, .18), (17.72, .22)):
        m.add(Y.scratch(dur, int(at * 100)), at, .17, .1)
    m.add(Y.stud(3), 16.0, .25, -.1)
    m.add(Y.whoosh(.3, 8, 900, 3000), 18.15, .07, .5)
    m.add(Y.stud(9), 18.55, .5, .35, verb=.25)               # hanger on the rail
    m.add(Y.bell(2637, .3), 18.55, .07, .35, verb=.4)
    m.add(Y.wall_hit(50), 19.75, .5, 0, verb=.2)             # the handshake
    m.add(Y.stud(51), 19.75, .35)
    m.add(Y.scratch(.45, 52), 19.96, .12, -.15)
    for at, note, pan in ((20.5, 'D5', -.5), (21.0, 'G5', 0), (21.5, 'B5', .5)):
        m.add(Y.bell(hz(note), .6), at, .2, pan, verb=.35)
        m.add(Y.tom(hz(note) / 4), at, .2, pan)
    m.add(swell(Y.crowd(.75, 6, 1.0, .7), .08, .3), 21.72, .1)
    m.add(Y.whistle(.16, 2600), 22.02, .09, -.5, verb=.25)
    for at, pan in ((22.0, .3), (22.5, .6), (23.0, .2), (23.5, .5), (22.6, -.6)):
        m.add(Y.ball_kick(.5, int(at * 10)), at, .33, pan, verb=.1)
    # ---- 24-29: tunnel, studs, into the light
    for at in (24.0, 24.5, 25.0, 25.5, 26.0, 26.5, 27.0, 27.375, 27.75):
        m.add(Y.heartbeat(), at, .75, 0, verb=.15)
    m.add(Y.pad([hz('E3'), hz('G3'), hz('B3')], 2.4, .3), 24.0, .2, 0, 'music', .4)
    m.add(Y.pad([hz('C3'), hz('E3'), hz('G3'), hz('C4')], 2.2, .4), 26.0, .22, 0, 'music', .4)
    m.add(Y.pad([hz('D3'), hz('F#3'), hz('A3'), hz('D4')], 1.2, .3), 28.0, .26, 0, 'music', .4)
    for i, note in enumerate(('E4', 'G4', 'B4', 'E5')):
        m.add(Y.flute(hz(note), .45), 24.0 + i * .5, .09, 0, 'music', .6)
    # the crowd: behind walls, then wide open at 28.0
    muffled = Y.crowd(4.2, 7, 1.0, .6)
    m.add(Y.lp(muffled, 420, 3) * np.linspace(.35, 1, len(muffled)), 24.0, .34, 0, verb=.3)
    for i, at in enumerate((26.0, 26.25, 26.5, 26.75)):
        m.add(Y.stud(60 + i), at, .75, -.25 if i % 2 == 0 else .25, verb=.35)
    t = 26.0
    step = .25
    while t < 29.0:
        k = (t - 26.0) / 3.0
        m.add(Y.snare(70 + int(t * 16) % 9, True), t, .03 + .19 * k ** 1.6, .2 * np.sin(t * 9), 'music', .15)
        step = .25 if t < 27.0 else .125 if t < 28.0 else .0625
        t += step
    m.add(Y.riser(1.0, 250, 8000), 27.0, .34, verb=.3)
    m.add(Y.cymbal(1.3, 14), 28.0, .2, verb=.4)
    m.add(Y.surdo(False, 50), 28.0, .85, verb=.35)
    opened = Y.crowd(1.35, 8, 1.4, 1.0)
    m.add(swell(opened, .04, .3), 28.0, .3)
    # ---- 29-30: the whistle, and everything stops
    m.add(Y.whistle(.11), 29.22, .2, .15, verb=.35)
    m.add(Y.whistle(.6), 29.36, .24, .15, verb=.45)
    m.add(swell(Y.crowd(.95, 9, .8, .3), .3, .1), 29.15, .1)
    # ---- 30-32: the groove comes back for the move
    chord, notes = S.HOOK[4]
    groove(m, 30.0, 'G', 1.0, ('surdo', 'pandeiro', 'bass', 'cavaco', 'tamborim', 'agogo'))
    play_melody(m, notes, 30.0, .21)
    m.add(swell(Y.crowd(2.1, 10, 1.0, .5), .1, .06), 30.0, .12)
    m.add(Y.ball_kick(.9, 81), 30.25, .6, -.3, verb=.15)
    m.add(Y.ball_kick(.5, 82), 30.96, .35, .35)
    for at, p in ((31.0, -.4), (31.3, -.1), (31.5, .1), (31.72, .35)):
        m.add(Y.ball_kick(.45, int(at * 100)), at, .34, p)
    m.add(swell(Y.choir_ooh(.75, 190, 320), .25, .1), 31.35, .09, verb=.2)
    m.add(Y.whoosh(.35, 83, 400, 4000), 31.42, .13, .1)
    # ---- 32-34: the break, slow motion
    m.add(Y.heartbeat(), 32.02, 1.0)
    m.add(Y.heartbeat(), 32.46, .8)
    m.add(Y.lp(Y.noise(int(2.0 * SR), 15), 600) * np.hanning(int(2.0 * SR)), 32.0, .10, 0, verb=.4)
    m.add(Y.cymbal(.7, 16)[::-1], 32.06, .13, verb=.3)
    m.add(Y.ball_kick(1.5, 100), 32.75, 1.0, verb=.5)
    m.add(Y.surdo(False, 38), 32.75, .9, verb=.5)
    m.add(Y.whoosh(1.1, 84, 150, 900), 32.85, .17, -.2, verb=.4)
    ooh = Y.choir_ooh(1.08, 170, 390, 48, 46)
    m.add(swell(ooh, .3, .05), 32.94, .15, verb=.35)
    m.add(Y.riser(.9, 300, 3000, 85), 33.1, .12, verb=.3)
    m.add(Y.heartbeat(), 33.4, .8)
    # ---- 34: GOAL
    m.add(Y.wall_hit(90), 34.0, .9, .2, verb=.4)
    m.add(Y.whoosh(.3, 91, 2000, 9000), 34.0, .3, .2)
    m.add(Y.kick(), 34.0, 1.0)
    m.add(Y.surdo(False, 42), 34.0, 1.0, verb=.4)
    m.add(Y.cymbal(2.6, 18), 34.0, .27, verb=.4)
    roar = Y.crowd(8.6, 11, 1.5, 1.0)
    e = np.interp(Y.tline(8.6)[:len(roar)], [0, .05, 1.2, 3.0, 4.0, 4.3, 5.5, 8.6], [0, 1.0, .85, .62, .5, .34, .22, .0])
    m.add(roar * e, 34.0, .42, -.15, verb=.2)
    m.add(Y.crowd(8.6, 12, 1.5, 1.0) * e, 34.0, .30, .45)
    try:                      # the goal sting the game already plays
        rate, data = read_audio(Path(__file__).resolve().parents[3] / 'game/assets/sfx/gol.ogg')
        m.add(data, 34.02, .25, 0, verb=.2)
    except (FileNotFoundError, subprocess.CalledProcessError):
        pass
    for at, pan in ((34.5, -.5), (34.75, .5)):
        m.add(Y.whistle(.14, 2900), at, .05, pan, verb=.4)
    # hook bars 5, 6 and 7 at full strength over the celebration
    for i, src in ((0, 4), (1, 6)):
        t0 = 34.0 + i * S.BAR
        chord, notes = S.HOOK[src]
        groove(m, t0, chord, 1.08, ('surdo', 'kick', 'pandeiro', 'bass', 'cavaco', 'tamborim', 'agogo', 'triangle', 'snare'))
        play_melody(m, notes, t0, .25, harmony=True)
        play_melody(m, notes, t0, .07, octave=2.0, pan=.3)
    fill_roll(m, 38.0, 1.5, .2)
    for i, at in enumerate((35.0, 35.25, 35.5, 35.75)):       # G, O, L, !
        m.add(Y.tom(100 + i * 45), at + .16, .55, -.45 + i * .3, verb=.2)
        m.add(Y.stud(95 + i), at + .16, .22, -.45 + i * .3)
    m.add(Y.bell(hz('D6'), .8), 35.82, .1, -.6, verb=.5)
    m.add(Y.bell(hz('G6'), .8), 35.9, .08, .6, verb=.5)
    m.add(Y.whoosh(.35, 96, 300, 5000), 36.82, .18, verb=.25)
    m.add(Y.surdo(False), 37.0, .6, verb=.3)
    m.add(Y.cymbal(1.0, 19), 37.42, .13, verb=.4)
    m.add(Y.surdo(False, 55), 37.42, .7, verb=.3)
    # ---- 38: the logo. "U" on the letters, "ai" on the ball, and the chord stays open for the title loop
    m.add(Y.whoosh(.3, 97, 6000, 500), 37.95, .16, verb=.2)
    m.add(Y.lead(hz('D5'), .22, False), 38.25, .25, 0, 'music', .35)
    m.add(Y.pluck(hz('D4'), .5, .9), 38.25, .4, -.2, 'music', .2)
    m.add(Y.kick(), 38.25, .9)
    m.add(Y.surdo(False, 55), 38.25, .8, verb=.3)
    m.add(Y.tom(90), 38.25, .4)
    m.add(Y.ball_kick(1.0, 101), 38.5, .8, .15, verb=.3)
    m.add(Y.surdo(False, 49), 38.5, 1.0, verb=.4)
    m.add(Y.cymbal(3.2, 20), 38.5, .22, verb=.4)
    m.add(Y.lead(hz('G5'), 2.1, True, hz('D5')), 38.5, .23, 0, 'music', .45)
    for k, note in enumerate(('G3', 'B3', 'D4', 'G4', 'B4', 'D5')):
        m.add(Y.pluck(hz(note), 3.0, .7, k), 38.5 + k * .012, .24, -.45 + k * .18, 'music', .3)
    for note in ('G5', 'B5', 'D6'):
        m.add(Y.bell(hz(note), 2.4), 38.5, .07, 0, 'music', .5)
    m.add(Y.bass(hz('G2'), 2.4), 38.5, .4, 0, 'music')
    m.add(Y.pad([hz('G3'), hz('B3'), hz('D4'), hz('G4')], 3.5, .15), 38.5, .22, 0, 'music', .3)
    # a light pandeiro keeps the pulse under the last chord, on the grid the title loop will continue
    for i in range(20):
        m.add(Y.pandeiro('jingle', 5 + i % 7), 39.5 + i * .125, .055 * S.PANDEIRO_ACCENT[i % 4], .3, 'music')
    for at in (40.0, 41.0):
        m.add(Y.surdo(True, 82), at, .14, 0, 'music')
        m.add(Y.surdo(False), at + .5, .2, 0, 'music')
    m.add(Y.pluck(hz('D5'), .6, .8), 41.5, .14, .2, 'music', .3)
    m.add(Y.pluck(hz('F#5'), .6, .8), 41.75, .14, .2, 'music', .3)
    for i in range(4):
        m.add(Y.bell(hz(['D6', 'B6', 'G6', 'E6'][i]), .5), (38.85, 39.1, 40.5, 40.85)[i], .05, (i % 2) * 1.2 - .6, verb=.6)

    # the radio opens up into the real band just before the strike
    t = np.arange(m.n) / SR
    opening = np.clip((t - 8.75) / 1.25, 0, 1) ** 2
    m.buses['radio'] = _radio_chain(m.buses['radio'], opening) * np.clip((t - 3.9) / .25, 0, 1)[:, None]
    return m


# ------------------------------------------------------------------ title loop, 32 s
def title():
    m = Mix(16 * S.BAR)
    for i, (chord, notes) in enumerate(S.HOOK + S.BRIDGE):
        t0 = i * S.BAR
        a = i < 8
        parts = ['surdo', 'pandeiro', 'bass', 'cavaco']
        if not a:
            parts += ['triangle']
        if i in (6, 7, 14, 15):
            parts += ['tamborim']
        groove(m, t0, chord, .72, tuple(parts), wrap=True)
        if a:
            play_melody(m, notes, t0, .15, wrap=True)
            if i >= 4:
                play_melody(m, notes, t0, .1, voice='pluck', pan=.4, wrap=True)
        else:
            play_melody(m, notes, t0, .17, voice='flute', wrap=True)
        m.add(Y.pad([Y.hz(n) / 2 for n in S.CHORDS[chord][0]], 2.1, .15), t0, .1, 0, 'music', .25, wrap=True)
        if i in (3, 11):
            for k in range(4):
                m.add(Y.tom(120 + k * 30), t0 + 3 * S.BEAT + k * S.BEAT / 4, .1, -.3 + k * .2, 'music', .1, wrap=True)
    return m


# ------------------------------------------------------------------ master
def read_audio(path):
    if not Path(path).exists():
        raise FileNotFoundError(path)
    raw = subprocess.run(['ffmpeg', '-v', 'error', '-i', str(path), '-ac', '1', '-ar', str(SR), '-f', 'f32le', '-'],
                         capture_output=True, check=True).stdout
    return SR, np.frombuffer(raw, np.float32).astype(float)


def measure(path):
    """Integrated loudness and true peak from ffmpeg's ebur128."""
    err = subprocess.run(['ffmpeg', '-nostats', '-i', str(path), '-af', 'ebur128=peak=true', '-f', 'null', '-'],
                         capture_output=True, text=True).stderr
    tail = err[err.rfind('Summary:'):]
    lufs = float(tail.split('I:')[1].split('LUFS')[0])
    peak = float(tail.split('Peak:')[1].split('dBFS')[0])
    return lufs, peak


def limit(x, ceiling=CEILING, wrap=False):
    mode = 'wrap' if wrap else 'nearest'
    peak = np.abs(x).max(1)
    win = int(.006 * SR)
    env = ndimage.maximum_filter1d(peak, win, mode=mode)
    gain = np.minimum(1.0, ceiling / np.maximum(env, 1e-9))
    gain = ndimage.minimum_filter1d(gain, int(.02 * SR), mode=mode)
    gain = ndimage.uniform_filter1d(gain, int(.02 * SR), mode=mode)
    return np.clip(x * gain[:, None], -ceiling, ceiling)


def master(m, path, wrap=False, fade_in=0.0):
    x = m.buses['music'] + m.buses['radio'] + m.buses['fx'] + m.reverb(wrap)
    if wrap:     # a zero-phase high pass on a tiled copy keeps both ends identical
        big = np.concatenate([x, x, x])
        sos = signal.butter(2, 32, 'highpass', fs=SR, output='sos')
        x = signal.sosfiltfilt(sos, big, axis=0)[len(x):2 * len(x)]
    else:
        sos = signal.butter(2, 32, 'highpass', fs=SR, output='sos')
        x = signal.sosfiltfilt(sos, x, axis=0)
        x[:64] *= np.linspace(0, 1, 64)[:, None]
    gain = .5 / np.abs(x).max()
    for _ in range(4):
        y = limit(x * gain, wrap=wrap)
        wavfile.write(path, SR, (y * 32767).astype(np.int16))
        lufs, peak = measure(path)
        if abs(lufs - TARGET_LUFS) < .25:
            break
        gain *= 10 ** ((TARGET_LUFS - lufs) / 20)
    return lufs, peak


if __name__ == '__main__':
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    only = sys.argv[2:] or ['vinheta', 'abertura', 'title']
    for name in only:
        m = {'vinheta': vinheta, 'abertura': abertura, 'title': title}[name]()
        lufs, peak = master(m, out / f'{name}.wav', wrap=name == 'title')
        print(json.dumps({'file': f'{name}.wav', 'seconds': m.n / SR, 'lufs': lufs, 'true_peak_dbfs': peak}))
