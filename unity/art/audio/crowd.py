"""Builds Resources/UI/Sfx/torcida.ogg: a seamless loop of a stadium, all synthesized.

Run from anywhere: python3 art/audio/crowd.py (needs numpy, scipy and ffmpeg).
"""
import pathlib
import re
import subprocess
import sys
import tempfile
import wave

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "art" / "film"))
from synth import SR, bp, crowd, noise  # noqa: E402

OUT = ROOT / "Assets" / "UaiFoot" / "Resources" / "UI" / "Sfx" / "torcida.ogg"
LOOP, FADE, LEAD, TARGET = 16.0, 2.0, 1.0, -24.0


def build():
    # longer than the loop: the filters settle in the lead, and the tail folds onto the head
    y = crowd(LEAD + LOOP + FADE, seed=43, excite=.25)
    t = np.arange(len(y)) / SR
    # two slow swells that fit the loop a whole number of times, and a low rumble of the stands
    y *= 1 + .12 * np.sin(2 * np.pi * 2 * (t - LEAD) / LOOP) + .07 * np.sin(2 * np.pi * 5 * (t - LEAD) / LOOP + 1.7)
    y += bp(noise(len(y), 91), 70, 190) * .25
    y = y[int(LEAD * SR):]
    n, f = int(LOOP * SR), int(FADE * SR)
    loop = y[:n].copy()
    k = np.linspace(0, 1, f)
    # equal power: the two halves are unrelated noise
    loop[:f] = loop[:f] * np.sin(k * np.pi / 2) + y[n:n + f] * np.cos(k * np.pi / 2)
    return loop / (np.abs(loop).max() + 1e-9) * .5


def write(path, samples):
    with wave.open(str(path), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes((np.clip(samples, -1, 1) * 32767).astype("<i2").tobytes())


def loudness(path):
    log = subprocess.run(["ffmpeg", "-hide_banner", "-nostats", "-i", str(path), "-af", "ebur128", "-f", "null", "-"],
                         capture_output=True, text=True, check=True).stderr
    return float(re.findall(r"I:\s+(-?[\d.]+) LUFS", log)[-1])


def main():
    loop = build()
    with tempfile.TemporaryDirectory() as folder:
        wav = pathlib.Path(folder) / "crowd.wav"
        write(wav, loop)
        loop *= 10 ** ((TARGET - loudness(wav)) / 20)
        write(wav, loop)
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", str(wav), "-c:a", "libvorbis", "-q:a", "4", str(OUT)],
                       check=True)
    print(f"{OUT.name}: {len(loop) / SR:.1f} s, {loudness(OUT):.1f} LUFS, peak {np.abs(loop).max():.2f}, "
          f"seam step {abs(loop[0] - loop[-1]):.4f} (typical {np.mean(np.abs(np.diff(loop))):.4f})")


if __name__ == "__main__":
    main()
