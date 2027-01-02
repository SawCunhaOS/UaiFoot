# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project state

UaiFoot is a Cargo workspace (Rust `1.100.1`, edition 2024, pinned in `rust-toolchain.toml`) whose crates are still empty skeletons.

## Commands

Run the gates locally with `./scripts/gates.sh` (summary per gate; errors only on failure). It runs fmt, clippy and tests for the workspace and `game/`; the browser determinism test (`game/tests/determinismo_wasm.rs`) is left to the CI `wasm` job. It runs with `CARGO_INCREMENTAL=0`, and wipes `target/` and `game/target/` first when together they exceed `UAIFOOT_TARGET_MAX_GB` (default 25). `--clean` cleans before running, `--clean-only` only cleans. Prefer it over calling cargo by hand: Cargo never deletes stale artifacts, and the build folders reached 60+ GB.

CI no longer runs the Rust gates (the game moved to Unity, `unity/`): run these four locally when touching the Rust reference:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check        # install: cargo install cargo-deny --version 0.22.2 --locked
```

- UI host (Bevy, own workspace in `game/`, AD-29): `cargo fmt --manifest-path game/Cargo.toml --check`, `cargo clippy --manifest-path game/Cargo.toml --all-targets -- -D warnings`, `cargo test --manifest-path game/Cargo.toml`; run with `cargo run --manifest-path game/Cargo.toml`.
- Build: `cargo build --workspace`; run the CLI: `cargo run -p uaifoot-cli` (binary `uaifoot`).
- Architecture gates only: `cargo test -p uaifoot-cli --test architecture_lints`.

## Branches and releases

- Trunk: `main` is protected (ruleset from `scripts/github-protect.sh`); work on `feat|fix|chore|docs|refactor|test|perf|ci/<lowercase-name>` (checked by `branch-name.yml`) and merge by PR with CI green and @SawCunha's approval. No direct push to `main`.
- Commit messages follow Conventional Commits: release-please (`.github/workflows/release.yml`) reads them to bump the version and write `CHANGELOG.md`. Never edit the `# x-release-please-version` lines by hand.
- Merging the release PR tags `vX.Y.Z`, attaches the Windows installer, the `.deb` and the Linux/Windows builds to the GitHub Release and deploys the web game to Pages (both gated by the `release`/`github-pages` environments).

## Worktrees and build folders

- Subagents run in git worktrees under `.claude/worktrees/agent-<id>` (branch `worktree-agent-<id>`). Each has its own `target/` and `game/target/` (10-15 GB each), so they are never left behind.
- A worktree may be created from a stale `main`: check its base first and rebase onto the working branch before coding.
- Every subagent loads the skills for its area (Skill tool) before coding: `rust-best-practices` and `rust-testing` for Rust in `crates/`; `bevy-ecs` for anything in `game/`; `game-ui-ux` for screens, HUD, menus and focus navigation. This file and `Docs/prototipo-telas/` win over a skill when they disagree. A prompt that dispatches a subagent names these skills.
- Merge a finished worktree with `git merge --no-ff`. The save format is frozen at `1.0.0` (`FORMAT_1_0_0`, golden `tests/golden/save-1.0.0.*`). A merge that changes the save format bumps `FORMAT_VERSION` once (not once per story), adds the new semantic version to `FORMATOS`, a migration step in `PASSOS` (`crates/save/src/migration.rs`) and the new format's golden (`UAIFOOT_GERAR_DOURADO=1`, which only writes missing files); released goldens such as `save-1.0.0` are never regenerated or removed.
- After the merge passes `./scripts/gates.sh` and is committed, remove the worktree (`git worktree remove`) and its branch (`git branch -d`). Remove only branches already merged and worktrees with no pending changes.
- Packs derived from Brasfoot data stay outside the repository (e.g. `~/Downloads/Brasfoot/uaipacks/`); `target/` holds only throwaway builds.

## Architecture

- Closed dependency graph (AD-1), under `crates/`: `core -> rules`; `pack -> core, rules`; `save -> core`; `engine -> core, pack, save`; `cli -> engine`; `data-builder -> pack`. A new internal edge requires changing the architecture decision first.
- Determinism: no floats, `std::{fs,net,time,thread}`, `Rc`/`RefCell`/`Mutex`/`RwLock` or clocks in `uaifoot-core`; no `HashMap`/`HashSet`/`hashbrown`/`ahash` in `core`, `pack`, `save`, `engine`. Enforced by `clippy.toml`, `[workspace.lints]` and `tests/architecture_lints.rs`.
- Hosts (`cli`, `data-builder`) that need an API banned by `clippy.toml` or terminal output opt out with a narrow `#[expect(..)]` at the imperative edge (`#[allow]` is denied by `allow_attributes`).
- Full design: `_bmad-output/planning-artifacts/architecture/`.

## Code comments

All code is documented with direct, useful comments, written in Portuguese like the rest of the code:

- Every public item (`pub` fn, struct, enum, trait, module) has a `///` or `//!` doc comment saying what it is for and any rule it follows (invariants, units, the AD or FR it implements).
- Inside functions, comment the *why*: a non-obvious rule, a calibration value and where it came from, a workaround and its limit. Do not restate what the code already says.
- Keep comments true: when the code changes, update or delete the comment in the same change.

## BMAD layout

- `_bmad/` — installer-managed BMAD install. `_bmad/config.toml` and `_bmad/config.user.toml` are **regenerated on every install; do not edit them**. Put durable overrides in `_bmad/custom/config.toml` (team, committed) or `_bmad/custom/config.user.toml` (personal, gitignored).
- `.claude/skills/bmad-*` and `.agents/skills/bmad-*` — BMAD skills installed for Claude Code and Antigravity CLI. Generated by the installer; don't hand-edit.
- Output locations (from config):
  - Planning artifacts (brief, PRD, architecture, epics): `_bmad-output/planning-artifacts/`
  - Implementation artifacts (stories, sprint status): `_bmad-output/implementation-artifacts/`
  - Project knowledge: `docs/`
- Configured output language is English (`communication_language` / `document_output_language`).

## Workflow

Planning flows through BMAD skills: `bmad-product-brief` → `bmad-prd` → `bmad-ux` / `bmad-architecture` → `bmad-create-epics-and-stories` → `bmad-sprint-planning` → `bmad-build`. Use `bmad-help` to find the next step based on what already exists in `_bmad-output/`. Several older skill names (e.g. `bmad-create-prd`, `bmad-dev-story`, `bmad-quick-dev`) are deprecated forwarders — prefer the names above.
