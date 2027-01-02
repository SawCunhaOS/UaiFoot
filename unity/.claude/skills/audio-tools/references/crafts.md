# SoundCraft and LoopCraft, from ArtCraft

Tested on Linux on 2026-12-30, built from the source: LoopCraft 0.1.1 and SoundCraft 0.21.0, without a window, by command line. By MCP, LoopCraft opened a project, exported it and refused a path outside its folders. Of SoundCraft's MCP, only the connection was tested. The windows, Windows and macOS were not tested. They change every week: `commands` and `describe` are the truth.

## Contents
- Install
- Connect by MCP
- LoopCraft
- SoundCraft
- ffmpeg

## Install

**Ask before any of this:** downloading, cloning and building, installing Rust or ffmpeg, and `claude mcp add`. Say what, from where, and what it can read and write.

Downloads: https://getartcraft.com/apps, or the releases page of `github.com/storytold/soundcraft` and `github.com/storytold/loopcraft`. The command-line tool has a download of its own (`loopcraft-cli`, `soundcraft-cli`).

From the source, with Rust. It took about 5 to 10 minutes each:

```bash
git clone --depth 1 https://github.com/storytold/loopcraft && cd loopcraft
cargo build --release --locked -p loopcraft-cli      # target/release/loopcraft-cli
```

## Connect by MCP

The installer of this set connects them if they are in `mcp.artcraft`, in the configuration, and installed. By hand:

Always with folders, so that the agent only reads and writes there. Use the full path of the program:

```bash
claude mcp add loopcraft -- /path/loopcraft-cli mcp --automation-read-root /game/audio --automation-write-root /game/audio
claude mcp add soundcraft -- /path/soundcraft-cli mcp --automation-read-root /game/audio --automation-write-root /game/audio
```

- **LoopCraft requires both folders.** SoundCraft without them has **no limit** on files: do not use it like that.
- To work in the window that the person has open: in SoundCraft, *Settings, AI Agents*, turn on *Let AI agents use this window*, and register only `soundcraft-cli mcp`. In LoopCraft, open with `--control 9878 --control-token-file token.txt` and register with `--bridge 9878 --control-token-file token.txt`.
- OpenCode and Antigravity: the same command and arguments in their own MCP file. Antigravity also needs `cwd` with the project's full path.
- For something that repeats, a script on the command line is cheaper than MCP: it does not put the tools in the conversation, and stays in git.

## LoopCraft

```bash
loopcraft-cli commands note                         # commands that have "note"
loopcraft-cli describe channel.param                # one command, with an example line
loopcraft-cli script metal_hit.jsonl --pattern --bounce hit_01.wav --tail 1 --normalize -3 --save hit.loopproj
loopcraft-cli script layers.jsonl --save layers.loopproj --quiet
loopcraft-cli render layers.loopproj --pattern --tail wrap --rate 48000 --stems stems/     # one WAV per mixer track
```

- A script is one JSON per line: `{"id":"note.add","params":{"channel":0,"pattern":0,"start":0,"key":43,"len":24,"vel":0.9}}`.
- **96 ticks are one beat.** Channels, patterns and notes start at 0; in the mixer, 0 is the master.
- Start with `file.newFromTemplate {"template":"empty"}`. Without it, the project already has channels.
- Instruments useful for effects: `drum-synth`, `fm` (metal, bell), `tone-gen` (noise), `pluck`, `granular`, `sampler` (your recording). For music, also `strings`, `piano`, `additive`, `bass-line`, `drum-machine`.
- A wrong parameter name answers with the list of the right ones.
- `--stems` also writes `00 Master.wav`: it is the whole mix, and not a layer.
- **The first attempt clipped** (2 dB above the limit) with three layers at the default volume. with `mixer.set` at `volume` 0.36, as in `layers.jsonl`, everything on peaks at -6 dB. Measure.
- Without `--tail`, up to 4 seconds are added at the end, while something still sounds.
- The pattern has a whole bar, and the export is stereo: a short effect comes out with silence at the end. Cut it and make it mono with the second line of "ffmpeg".

**Learned by building the starters:**

- **`--tail wrap` does not close continuous noise** (wind, rain): the level jumps by 8 to 10 dB at the join, without a click. Export 2 s before and 1 s after with `--tail cut`, and use `starters.py loop`. For short notes, `wrap` is right.
- The noise of `triple-osc` is **the same** in every note and channel: two layers in "stereo" become mono. In `tone-gen`, start each layer on another tick.
- Hundreds of random notes at 120 bpm are heard as a pitch, because of the grid. Use 480 bpm.
- Automation: the target is the channel's **id** (index + 1), with `place: true` and a clip in the playlist, and it only sounds when rendering the song, and not `--pattern`. Filter from Hz: `ln(hz/20)/ln(1000)`.
- In ffmpeg, `alimiter` at the end of a loop makes the join click.

Variations: change the `key` of the character layer and one parameter in a copy of the script, and export with another number.

## SoundCraft

`treat.txt`, one command per line, `id JSON`:

```
session.new {"name":"treat","sample_rate":48000,"replace":true}
file.import_audio {"path":"hit_01.wav"}
mix.insert {"tracks":"all","plugin":"eq_7band"}
mix.insert {"tracks":"all","plugin":"compressor"}
edit.select_all {}
audiosuite.process {"process":"pitch_shift","params":{"semitones":-3}}
file.bounce_mix {"path":"treated.wav","start":0,"end":52800,"target_lufs":-20,"true_peak_ceiling_db":-3,"replace":true}
```

```bash
soundcraft-cli script treat.txt
soundcraft-cli plugins                 # equalizer, compressor, reverbs, saturator, pitch...
```

- **In commands, `start` and `end` are samples** (48000 are one second), and not seconds: `1.1` exported an empty file. In `run --start --end`, they are seconds.
- `mix.insert` puts the plugin in with neutral values. Set `params` by the names from `mix.plugin_params`.
- `bounce_mix` answers with loudness and peak, and warns if the ceiling kept it from the target.
- Folders of recordings: `edit.strip_silence` cuts the takes, `file.export_clips` writes one file for each.

## ffmpeg

Take away the low rumble, cut the silence of both ends, soften the end, mono, 48 kHz:

```bash
ffmpeg -i raw.wav -af "highpass=f=80,silenceremove=start_periods=1:start_threshold=-35dB,areverse,silenceremove=start_periods=1:start_threshold=-35dB,afade=d=0.01,areverse" -ac 1 -ar 48000 clean.wav
```

What came out of LoopCraft: cut only the end, mono, 24 bits:

```bash
ffmpeg -i hit_01.wav -af "areverse,silenceremove=start_periods=1:start_threshold=-60dB,afade=d=0.01,areverse" -ac 1 -ar 48000 -c:a pcm_s24le tow_cable_01.wav
```

In the first line, the threshold depends on the noise of the place: a quiet recording asks for a lower one. If the start of the sound was eaten, lower it.
