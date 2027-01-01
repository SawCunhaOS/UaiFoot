# Research: scenes and prefabs

## How it works
A Prefab is a GameObject saved as an asset. The instance stores only differences (overrides). A variant is a prefab whose base is another prefab. A nested prefab keeps the link with its own original.

Order in which a value is decided: instance, then variant, then base. The one closest to the scene wins, which is why a forgotten override makes a change in the base "not work".

## How it is applied
- Unity's e-book recommends descriptive names with measures, such as `P_GenericWall_200x300cm`, and floating texts in the scene to explain the intention.
- Modular kits use a common unit (for example 2 m) and corner, straight, end and transition pieces.

| Situation | Use |
|---|---|
| Same piece, another color or health | Prefab Variant |
| Piece inside a piece | Nested prefab |
| Same numbers on many objects | ScriptableObject |
| A set to drag together | Prefab with an empty root |
| Part of the map edited by someone else | Additive scene |

## What to expect
- Swapping a wall's art means editing one prefab, not 200 objects.
- A newcomer finds any piece in under a minute.

## Sources
- https://unity.com/pt/blog/games/e-book-for-level-designers
- Best practice guides: https://docs.unity3d.com/6000.0/Documentation/Manual/best-practice-guides.html
- Researched on 2026-12-28. The e-book was read through its blog page. How Prefabs and Variants work comes from general Unity 6 knowledge: confirm in the manual of the project's version.
