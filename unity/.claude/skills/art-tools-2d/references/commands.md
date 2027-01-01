# Commands by program

## Contents
- AniCraft
- PhotoCraft
- Krita
- Pixelorama
- Sources

## AniCraft

Checked by running on Linux, compiled from source on 2026-12-28 (needs Rust; about 10 minutes on a modest machine).

```bash
git clone --depth 1 https://github.com/storytold/anicraft && cd anicraft
cargo build --release --locked -p anicraft-cli      # output in target/release/anicraft-cli

anicraft-cli commands > commands.json               # every command and parameter
anicraft-cli formats                                # export formats
```

A spinning coin, from nothing to a sheet:

```bash
anicraft-cli new --out coin.anicraft --width 64 --height 64 --fps 12
anicraft-cli run coin.anicraft <folder of art-tools-2d>/assets/coin-script.json --save coin.anicraft --in-place
anicraft-cli export coin.anicraft --format sprite-sheet --out coin.png --from 1 --to 8 --options '{"columns": 8, "padding": 2}'
```

The script file is a list of `{"cmd": "...", "params": {...}}`. Copy the example and change the shapes.

- `sprite-sheet` also writes `coin.json`, with each frame's position and time. If a file with that name exists it refuses: do not give the script file the sheet's name.
- The sheet has a **transparent** background. `render-seq` paints the stage background: it does not work for sprites.
- `--from` and `--to` count from 1. Inside the JSON, frames count from **0**.
- The sheet is limited to 16,777,216 pixels. Make the stage the size of the sprite, not the screen.
- The drawing is vector and antialiased: not suitable for pixel art.
- Create the piece, turn it into a symbol (`modify.convert_to_symbol`), and animate the symbol's position, scale and rotation.

Check exact syntax with `--help`: the program is in alpha and changes.

## PhotoCraft

```bash
photocraft-cli --help
photocraft-cli batch --actions actions.json --in ./raw --out ./done
photocraft-cli mcp --headless --automation-read-root ./art --automation-write-root ./art
```

In the AppImage: `./photocraft-VERSION-linux-x86_64.AppImage --cli --help`. It opens layered `.kra` read-only: save as `.ora`. Not tested by this set.

## Krita

```bash
krita peca.kra --export --export-filename peca.png
krita --export-sequence --export-filename quadro.png animacao.kra
```

The first line was tested with 5.2.2 on Linux. On a server without a screen it needs `xvfb-run -a` before it.

## Pixelorama

```bash
Pixelorama.x86_64 --headless --quit -- --help
Pixelorama.x86_64 --headless --quit -- arquivo.pxo --export --spritesheet
```

System options come before `--`, program options after. It opens `.aseprite`, `.kra`, `.psd` and `.ora`. Run `--help` to see your version's options. Not tested by this set.

## Sources
- https://getartcraft.com/apps and https://github.com/storytold
- https://github.com/storytold/anicraft/blob/main/docs/mcp.md
- https://docs.krita.org/en/reference_manual/linux_command_line.html
- https://pixelorama.org/user_manual/cli/ and https://pixelorama.org/user_manual/Import/
- Community MCP for Pixelorama: https://github.com/abidoo22/Pixelorama-MCP
- "Mature or alpha" follows what each page declares. What Claude does well or poorly is this set's own assessment.
