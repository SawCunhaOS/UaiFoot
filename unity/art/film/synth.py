"""Synthesizers of the film's music and effects: numpy only, no samples of anything."""
import numpy as np
from scipy import signal

SR = 48000
NOTE_INDEX = {'C': 0, 'C#': 1, 'D': 2, 'D#': 3, 'E': 4, 'F': 5, 'F#': 6, 'G': 7, 'G#': 8, 'A': 9, 'A#': 10, 'B': 11}


def hz(name):
    """'G4' -> frequency."""
    midi = NOTE_INDEX[name[:-1]] + 12 * (int(name[-1]) + 1)
    return 440.0 * 2 ** ((midi - 69) / 12)


def rng(seed):
    return np.random.default_rng(seed)


def tline(dur):
    return np.arange(int(dur * SR)) / SR


def env(n, a=.003, d=.08, s=0.0, r=.02):
    """Attack, exponential decay towards the sustain level s, linear release at the end."""
    t = np.arange(n) / SR
    e = s + (1 - s) * np.exp(-np.maximum(0, t - a) / max(1e-4, d))
    e[t < a] = t[t < a] / max(1e-4, a)
    rn = min(n, int(r * SR))
    if rn > 1:
        e[-rn:] *= np.linspace(1, 0, rn)
    return e


def phase_of(freq, n):
    f = np.broadcast_to(freq, (n,))
    return np.cumsum(f) / SR


def _polyblep(t, dt):
    out = np.zeros_like(t)
    a = t < dt
    x = t[a] / dt[a]
    out[a] = 2 * x - x * x - 1
    b = t > 1 - dt
    x = (t[b] - 1) / dt[b]
    out[b] = x * x + 2 * x + 1
    return out


def pulse(freq, n, duty=.5):
    ph = phase_of(freq, n) % 1.0
    dt = np.broadcast_to(freq, (n,)) / SR
    y = np.where(ph < duty, 1.0, -1.0)
    y += _polyblep(ph, dt) - _polyblep((ph - duty) % 1.0, dt)
    return y - (2 * duty - 1)


def tri(freq, n):
    ph = phase_of(freq, n) % 1.0
    return 4 * np.abs(ph - .5) - 1


def sine(freq, n):
    return np.sin(2 * np.pi * phase_of(freq, n))


def noise(n, seed=1):
    return rng(seed).uniform(-1, 1, n)


def filt(x, kind, cut, order=2):
    sos = signal.butter(order, cut, kind, fs=SR, output='sos')
    return signal.sosfilt(sos, x)


def lp(x, f, order=2):
    return filt(x, 'lowpass', f, order)


def hp(x, f, order=2):
    return filt(x, 'highpass', f, order)


def bp(x, lo, hi, order=2):
    return filt(x, 'bandpass', [lo, hi], order)


# ------------------------------------------------------------------ pitched voices
def lead(freq, dur, vib=True, glide_from=None, duty=.25):
    """Square lead doubled by a soft triangle an octave below; vibrato enters late."""
    n = int(dur * SR) + int(.05 * SR)
    t = np.arange(n) / SR
    f = np.full(n, freq)
    if glide_from:
        f = freq + (glide_from - freq) * np.exp(-t / .028)
    if vib:
        f = f * (1 + .007 * np.sin(2 * np.pi * 5.6 * t) * np.clip((t - .12) / .15, 0, 1))
    y = .62 * pulse(f, n, duty) + .38 * tri(f, n) + .16 * sine(f * 2.003, n)
    return lp(y, 5200) * env(n, .006, .16, .62, .06)


def flute(freq, dur):
    n = int(dur * SR) + int(.08 * SR)
    t = np.arange(n) / SR
    f = freq * (1 + .006 * np.sin(2 * np.pi * 5 * t) * np.clip((t - .2) / .3, 0, 1))
    y = sine(f, n) + .22 * sine(f * 2, n) + .07 * sine(f * 3, n) + bp(noise(n, 5), freq, min(20000, freq * 4)) * .08
    return y * env(n, .035, .4, .75, .1)


def bass(freq, dur):
    n = int(dur * SR) + int(.02 * SR)
    y = tri(freq, n) + .35 * sine(freq, n) + .16 * lp(pulse(freq, n, .5), 900)
    return y * env(n, .004, .2, .5, .03)


def pluck(freq, dur, bright=.6, seed=3):
    """Karplus-Strong string (viola and cavaquinho)."""
    period = int(round(SR / freq - .5))
    n = int(dur * SR)
    x = np.zeros(n)
    burst = rng(seed + period).uniform(-1, 1, period)
    burst = lp(burst, 1500 + bright * 9000, 1)
    x[:period] = burst - burst.mean()
    g = .996
    a = np.zeros(period + 2)
    a[0] = 1
    a[period] = -g / 2
    a[period + 1] = -g / 2
    y = signal.lfilter([1.0], a, x)
    return y * env(n, .001, dur * .55, 0, .04)


def pad(freqs, dur, attack=.5):
    n = int(dur * SR)
    t = np.arange(n) / SR
    y = np.zeros(n)
    for k, f in enumerate(freqs):
        for det in (-.18, .21):
            y += tri(f + det, n) * .5 + .18 * sine(f * 2 + det * 2, n)
    y = lp(y / len(freqs), 2400)
    e = np.clip(t / attack, 0, 1) * np.clip((dur - t) / min(attack, dur * .4), 0, 1)
    return y * e * (1 + .08 * np.sin(2 * np.pi * .7 * t))


def bell(freq, dur=1.2):
    n = int(dur * SR)
    y = np.zeros(n)
    for ratio, amp, dec in ((1, 1.0, .5), (2.0, .45, .3), (2.76, .3, .18), (5.4, .16, .07), (8.9, .08, .04)):
        if freq * ratio < SR / 2:
            y += amp * sine(freq * ratio, n) * np.exp(-tline(dur)[:n] / (dec * dur))
    return y * env(n, .002, dur, 1.0, .05)


# ------------------------------------------------------------------ percussion
def surdo(muted=False, low=68.0):
    dur = .16 if muted else .5
    n = int(dur * SR)
    t = np.arange(n) / SR
    f = low + 55 * np.exp(-t / .022)
    y = sine(f, n) + .25 * sine(f * 1.6, n) * np.exp(-t / .05) + lp(noise(n, 7), 900) * np.exp(-t / .012) * .5
    return y * env(n, .002, .04 if muted else .17, 0, .03)


def kick():
    n = int(.28 * SR)
    t = np.arange(n) / SR
    f = 48 + 120 * np.exp(-t / .03)
    return (sine(f, n) + hp(noise(n, 2), 2000) * np.exp(-t / .004) * .35) * env(n, .001, .09, 0, .02)


def snare(seed=11, tight=False):
    n = int((.09 if tight else .18) * SR)
    t = np.arange(n) / SR
    y = bp(noise(n, seed), 1200, 7800) * np.exp(-t / (.025 if tight else .055)) + .5 * sine(190, n) * np.exp(-t / .03)
    return y * env(n, .001, .2, 1.0, .01)


def pandeiro(kind, seed=21):
    """'jingle' (fingers), 'thumb' (low skin), 'slap'."""
    if kind == 'thumb':
        n = int(.2 * SR)
        t = np.arange(n) / SR
        return (sine(110 + 40 * np.exp(-t / .03), n) * np.exp(-t / .06) + .3 * hp(noise(n, seed), 6000) * np.exp(-t / .05))
    if kind == 'slap':
        n = int(.14 * SR)
        t = np.arange(n) / SR
        return bp(noise(n, seed), 900, 5000) * np.exp(-t / .02) * 1.4 + .4 * hp(noise(n, seed + 1), 7000) * np.exp(-t / .05)
    n = int(.08 * SR)
    t = np.arange(n) / SR
    y = hp(noise(n, seed), 7500, 3)
    for f in (7800, 9300, 11200):
        y += .25 * sine(f, n)
    return y * np.exp(-t / .018) * env(n, .002, 1, 1, .01)


def agogo(high=True):
    f = 1180.0 if high else 880.0
    n = int(.22 * SR)
    t = np.arange(n) / SR
    y = sine(f, n) + .6 * sine(f * 1.47, n) + .3 * sine(f * 2.09, n) + .2 * sine(f * 2.56, n)
    return y * np.exp(-t / .055) * env(n, .001, 1, 1, .02)


def triangle(open_=True):
    n = int((.4 if open_ else .06) * SR)
    t = np.arange(n) / SR
    y = sine(4380, n) + .7 * sine(6010, n) + .5 * sine(8840, n)
    return y * np.exp(-t / (.14 if open_ else .016)) * env(n, .001, 1, 1, .01)


def tom(f):
    n = int(.25 * SR)
    t = np.arange(n) / SR
    return (sine(f + f * .6 * np.exp(-t / .03), n) + bp(noise(n, 31), 300, 3000) * np.exp(-t / .02) * .4) * env(n, .001, .08, 0, .02)


def cymbal(dur=1.6, seed=13):
    n = int(dur * SR)
    t = np.arange(n) / SR
    y = hp(noise(n, seed), 4500, 2) + .4 * bp(noise(n, seed + 1), 2500, 5200)
    return y * np.exp(-t / (dur * .3)) * env(n, .002, 10, 1, .1)


def riser(dur, f0=300, f1=6000, seed=17):
    """Noise and tone sweeping up, growing."""
    n = int(dur * SR)
    k = np.linspace(0, 1, n)
    x = noise(n, seed)
    out = np.zeros(n)
    step = 2048
    zi = None
    for i in range(0, n, step):
        f = f0 * (f1 / f0) ** k[i]
        sos = signal.butter(2, [f * .75, min(f * 1.35, SR / 2 - 100)], 'bandpass', fs=SR, output='sos')
        if zi is None:
            zi = np.zeros((sos.shape[0], 2))
        out[i:i + step], zi = signal.sosfilt(sos, x[i:i + step], zi=zi)
    tone = tri(f0 / 2 * (4 ** k), n) * .22
    return (out + tone) * k ** 2


def whoosh(dur=.35, seed=19, lo=400, hi=5000):
    n = int(dur * SR)
    k = np.linspace(0, 1, n)
    up = riser(dur, lo, hi, seed)
    return (up / (k ** 2 + 1e-3)).clip(-3, 3) * np.sin(np.pi * k) ** 2


# ------------------------------------------------------------------ football and places
def ball_kick(power=1.0, seed=23):
    n = int(.22 * SR)
    t = np.arange(n) / SR
    body = sine(70 + 130 * np.exp(-t / .016), n) * np.exp(-t / .05)
    skin = bp(noise(n, seed), 250, 3200) * np.exp(-t / .018)
    return (body + .8 * skin) * env(n, .001, 1, 1, .02) * power


def wall_hit(seed=29):
    n = int(.25 * SR)
    t = np.arange(n) / SR
    y = bp(noise(n, seed), 500, 2600) * np.exp(-t / .02) + sine(150, n) * np.exp(-t / .03) * .6
    y += lp(noise(n, seed + 1), 1200) * np.exp(-t / .07) * .25
    return y * env(n, .001, 1, 1, .02)


def whistle(dur=.7, f=2350.0, seed=37):
    """A pea whistle: two close tones shaken by the pea, plus breath."""
    n = int(dur * SR)
    t = np.arange(n) / SR
    shake = np.sin(2 * np.pi * 38 * t)
    freq = f * (1 + .022 * shake) * (1 - .06 * np.exp(-t / .02))
    y = sine(freq, n) + .45 * sine(freq * 1.132, n) + .18 * sine(freq * 2, n) + bp(noise(n, seed), 2000, 5000) * .22
    y *= 1 + .35 * shake
    return y * env(n, .012, 1, 1, .09)


def stud(seed=41):
    n = int(.12 * SR)
    t = np.arange(n) / SR
    y = bp(noise(n, seed), 1800, 6500) * np.exp(-t / .006) + sine(310, n) * np.exp(-t / .02) * .7
    for k, dt in enumerate((.007, .015)):
        m = int(dt * SR)
        y[m:] += bp(noise(n - m, seed + k + 1), 2500, 7000) * np.exp(-t[:n - m] / .004) * .6
    return y * env(n, .0005, 1, 1, .01)


def heartbeat():
    out = np.zeros(int(.5 * SR))
    for at, amp in ((0, 1.0), (.17, .7)):
        h = surdo(True, 46) * amp
        i = int(at * SR)
        out[i:i + len(h)] += h[:len(out) - i]
    return lp(out, 500)


def crowd(dur, seed=43, bright=1.0, excite=0.0):
    """A stadium: bands of noise that breathe plus many small shouts."""
    n = int(dur * SR)
    t = np.arange(n) / SR
    r = rng(seed)
    y = np.zeros(n)
    for lo, hi, amp, rate in ((180, 520, 1.0, .7), (450, 1100, .85, 1.1), (1000, 2400, .45 * bright, 1.6),
                              (2200, 4200, .14 * bright, 2.3)):
        band = bp(noise(n, int(r.integers(1e6))), lo, hi)
        wob = lp(noise(n, int(r.integers(1e6))), rate * 4, 2)
        wob /= np.abs(wob).max() + 1e-9
        y += band * amp * (1 + .55 * wob)
    voices = int(dur * (10 + 38 * excite))
    for _ in range(voices):
        ln = int(r.uniform(.18, .6) * SR)
        at = int(r.uniform(0, max(1, n - ln)))
        f0 = r.uniform(140, 520)
        m = min(ln, n - at)
        tt = np.arange(m) / SR
        v = pulse(f0 * (1 + .04 * np.sin(2 * np.pi * r.uniform(3, 7) * tt) + r.uniform(-.1, .22) * tt), m, .3)
        formant = r.uniform(500, 1100)
        v = bp(v, formant * .75, formant * 1.4)
        y[at:at + m] += v * np.sin(np.pi * np.arange(m) / m) * r.uniform(.05, .2) * (1 + excite)
    return y / 2.6


def choir_ooh(dur, f0=180, f1=300, seed=47, voices=36):
    """The 'oooo' of a crowd holding its breath: voices gliding up."""
    n = int(dur * SR)
    r = rng(seed)
    y = np.zeros(n)
    k = np.linspace(0, 1, n)
    for _ in range(voices):
        base = r.uniform(.8, 1.9)
        f = (f0 + (f1 - f0) * k ** 1.5) * base * (1 + .012 * np.sin(2 * np.pi * r.uniform(4, 7) * k * dur + r.uniform(0, 6)))
        y += pulse(f, n, .4) * r.uniform(.3, 1)
    y = bp(y, 250, 900) * .7 + bp(y, 800, 1300) * .25
    return y / voices * 5 * np.clip(k * 2.5, 0, 1) * (.4 + .6 * k)


def birds(dur, seed=53, n_chirps=9):
    n = int(dur * SR)
    y = np.zeros(n)
    r = rng(seed)
    for _ in range(n_chirps):
        at = r.uniform(0, dur - .4)
        f = r.uniform(2600, 4600)
        for j in range(int(r.integers(2, 5))):
            m = int(.06 * SR)
            tt = np.arange(m) / SR
            chirp = sine(f + r.uniform(-900, 1400) * tt / .06, m) * np.sin(np.pi * tt / .06) ** 2
            i = int((at + j * .085) * SR)
            if i + m < n:
                y[i:i + m] += chirp * r.uniform(.4, 1)
    return y


def rooster():
    """co-co-ri-cooo"""
    parts = ((0, .11, 520, 640), (.14, .1, 620, 700), (.27, .12, 700, 950), (.41, .42, 980, 640))
    out = np.zeros(int(.9 * SR))
    for at, dur, f0, f1 in parts:
        m = int(dur * SR)
        k = np.linspace(0, 1, m)
        f = f0 + (f1 - f0) * k
        v = pulse(f * (1 + .02 * np.sin(2 * np.pi * 28 * k * dur)), m, .2)
        v = bp(v, 900, 2600) + .3 * bp(v, 2600, 4000)
        i = int(at * SR)
        out[i:i + m] += v * np.sin(np.pi * k) ** .4
    return out


def static(dur, seed=59):
    """Radio hunting for the station."""
    n = int(dur * SR)
    t = np.arange(n) / SR
    y = bp(noise(n, seed), 700, 5000) * (.6 + .4 * np.sin(2 * np.pi * 9 * t))
    f = 900 + 700 * np.sin(2 * np.pi * 1.1 * t) + 900 * t / dur
    y += sine(f, n) * .35 * (.5 + .5 * np.sin(2 * np.pi * 3.3 * t))
    return y * env(n, .04, 5, 1, .12)


def scratch(dur, seed=61):
    n = int(dur * SR)
    t = np.arange(n) / SR
    wob = np.abs(np.sin(2 * np.pi * 13 * t))
    return bp(noise(n, seed), 2500, 7500) * wob * env(n, .01, 5, 1, .03)


def rain(dur, seed=67):
    n = int(dur * SR)
    y = bp(noise(n, seed), 900, 9000) * .5
    r = rng(seed)
    for _ in range(int(dur * 240)):
        i = int(r.uniform(0, n - 500))
        y[i:i + 300] += np.exp(-np.arange(300) / 40) * r.uniform(-1, 1) * .7
    return y
