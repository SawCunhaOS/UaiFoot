---
paths:
  - "docs/design/story/**"
---

# Story

- Skills: `gd-story` for structure, `gd-story-bible`, `gd-scene-script`, `gd-dialogue`, `gd-storyboard`, one for each file.
- Divided by episode (`episodes/ID/`)? Read `story.md` and that folder only. Scene ids are `ID-S1`.
- What the user approved does not change without asking. What you invented is marked as such, for them to approve.
- Changed a fact? Look for it in the other files with `docs.py find`, and update its row in `facts.csv`, if there is one (`gd-plot-holes`).
- At the end, `book.py check`, and `lines.py check` if there are lines.
