# Rules

The pixel-art craft this skill pack encodes. These 62 rule files are vendored
from [`with-pebbly/aseprite-ai-artist`](https://github.com/with-pebbly/aseprite-ai-artist)
(MIT — see `../README.md#attribution`). The craft advice is editor-agnostic; tool names and
examples have been adapted to the Pixelorama MCP toolset.

Read `00-core-principles.md` first, then the file for the subject you are
drawing. Skills link to these files directly; the old `rules://` resource
scheme is not served by Pixelorama-MCP.

Files are numbered in bands:

- `0x` core discipline
- `1x` technique
- `2x` colour and materials
- `3x` characters
- `4x` animation
- `5x` creatures
- `6x` environments
- `7x` objects and 3D
- `8x` effects and UI
- `9x` style

Some legacy Aseprite operations have no exact Pixelorama equivalent. When a
rule names a tool that does not exist in the Pixelorama MCP, use the closest
mapping in `../README.md#pixelorama-mcp-compatibility-guide`; that file is the authoritative list of tools
and recipes.

Changing a rule here changes behaviour everywhere. Skills reference rules by
name rather than restating them, so a rule has exactly one place to be wrong.
