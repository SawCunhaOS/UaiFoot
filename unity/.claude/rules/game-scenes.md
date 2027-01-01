---
paths:
  - "**/*.unity"
  - "**/*.prefab"
  - "**/*.asset"
---

# Scenes, prefabs and assets

- Change them through the editor: the connection with it (`game-tools`) or a C# editor script. In the text, one wrong `fileID` or `guid` leaves a reference empty, and nothing fails when compiling.
- Editing the text is the last way out, only with the editor closed and the user's yes. Then open the scene and check the Console and the references.
- Only one agent at a time touches the editor. Skill: `unity-editor-scene-prefabs`.
