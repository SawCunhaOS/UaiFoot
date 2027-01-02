# Characters

Check the exported GLB first, with `meshmind:rig_inspect` and `humanoid: true`. If something bends badly, `meshmind-rig-check`.

- **Humanoid**, for sharing animations between characters: at least 15 mapped bones. Open Configure and confirm the T-pose and every required bone in green.
- **Generic**, for creatures and machines: set the Root Node by hand.
- Keep a clean root bone at the origin if the game uses Root Motion.
- **Skin Weights:** 4 bones per vertex by default. More influences in the file are dropped on import.
- **Blend shapes:** kept in FBX and in GLB. Test the extreme value of each one.
