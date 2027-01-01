---
paths:
  - "**/Tests/**/*.cs"
---

# Tests

- Load `code-tests-unity`. EditMode when the rule does not need the running game.
- Watch a new test fail before the fix. Do not loosen a test to make it pass.
- Slow tests, the ones that open the game or a screen, do not run at every change: `testruns.py due` says what is worth running now.
