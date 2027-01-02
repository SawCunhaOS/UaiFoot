---
paths:
  - "docs/design/audio/**"
  - "audio/**"
  - "Assets/**/*.wav"
  - "Assets/**/*.ogg"
  - "Assets/**/*.mp3"
  - "Content/**/*.wav"
---

# Sound

- Skills: `audio-direction` for which sound, the list and the license; `audio-ambience` for the background of a place; `audio-tools` to make and edit; `audio-generation` only if `audio.generative` allows it.
- Every sound has a line in `docs/design/audio/sounds.csv`, with origin, author and license. `audio.py check` before calling it ready.
- Measure with `audio.py measure`. No agent hears: `approved` only after a person listens.
- Loops in WAV or OGG, never MP3. Keep the originals outside the game's folder, in Git LFS.
- Never write over an original file.
