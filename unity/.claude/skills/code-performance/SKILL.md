---
name: code-performance
description: "Measures, finds the bottleneck and optimizes the performance of a Unity"
# full-description: Measures, finds the bottleneck and optimizes the performance of a Unity or Unreal game, with targets in milliseconds, scripted before-and-after comparison and a guard against regressions. Use when the user mentions a slow game, FPS, stutter, hitches, optimizing, Profiler, Insights, allocation, garbage collector, Burst, Jobs, Tick, memory or benchmarks. Not for DLSS and FSR (graphics-upscaling), shader stutter (graphics-directx12, graphics-vulkan) or general code review (code-quality-csharp, code-quality-cpp).
---

# Performance

**Single goal:** meet the frame time target, with numbers before and after.

**Team:** `game-programmer` (Sonnet) writes, following a plan from `game-planner` (Opus). Work that splits goes to several at the same time. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## Research before optimizing

1. **How it works:** what the tool measures in this version.
2. **How it is applied:** is the target in `docs/technical/architecture.md`? Without a target there is nothing to meet.
3. **What is expected:** which is the **weakest** machine promised? That is where to measure.

| Frames | Budget |
|---|---|
| 30 | 33.3 ms |
| 60 | 16.7 ms |
| 90 | 11.1 ms |
| 120 | 8.3 ms |

Think in milliseconds. "Gained 10 FPS" says nothing without the starting point.

## Steps

1. **Repeat the problem** in a fixed stretch: same scene, same path, same seed.
2. **Measure in the build**, not in the editor. Development to find the cause, final to confirm.
3. **CPU or GPU?** Halve the resolution. Much better means GPU. No change means CPU.
4. **Find the largest item** and ignore the rest:

   | | Unity | Unreal |
   |---|---|---|
   | Overview | Profiler, Timeline | `stat unit`, Unreal Insights |
   | CPU cause | Hierarchy, *GC Alloc* column | Insights, `stat game` |
   | GPU cause | Frame Debugger, RenderDoc | `stat gpu`, `ProfileGPU` |
   | Memory | Memory Profiler | `memreport -full`, memory track in Insights |

5. **One change**, measured again in the same stretch.
6. **Compare** with the script below. A gain within normal variation is zero: undo it.
7. **Record** in the task file: before, after, machine, version.

## Compare with numbers

Export the time of each frame to CSV, one file before and one after:

```bash
uv run scripts/compare_frames.py before.csv after.csv --column ms --target 16.7
```

It shows median, p95, p99 and how many frames missed the target. **Players feel the p99, not the average.** It exits with an error if things got worse by more than `--tolerancia` (5%), so it works as a CI guard.

Run each side three times. If the three runs of one side vary more than the gain, the stretch is not suitable for measuring.

## Where it usually is

**CPU, both engines**
- Per-frame work that could be event-driven or run every 0.2 s.
- A thousand objects with their own logic: one manager walking a list.
- Constant creation and destruction: reuse with a pool.

**Unity**
- Per-frame allocation: LINQ, built strings, `foreach` over an interface, capturing lambdas. The in-game target is zero.
- Heavy math over many items: Jobs with Burst. ECS only with thousands of units, because it changes the architecture.
- Draw calls: SRP Batcher and shared materials.

**Unreal**
- `Tick` enabled for nothing: disable by default, use a timer.
- Heavy Blueprint loops: move **that** function to C++.
- Crowds: Mass, for the same reason and cost as ECS.
- Garbage collector: many small `UObject`s. Use a `struct`.

**GPU**
- Layered transparency, shadows from many lights, resolution. Then `graphics-upscaling`.

**Memory**
- Textures are almost always the largest part. Then uncompressed sound and direct references that load the whole game.

## Check

- Target met in the **worst** stretch, on the weakest machine, after 15 minutes.
- The game still behaves the same: run the tests and play the stretch.
- The improvement did not trade CPU for memory unnoticed.

## Pitfalls

- **Optimizing by reading.** Guesses about where the cost is are often wrong. Measure.
- **Adding complexity for 0.1 ms** that is not on the way to the target.
- **Measuring with Deep Profile on.** It changes the result: use it to find, not to measure.

## Skills to combine

`performance-optimization`, `game-perf-profiling`, `unity-performance`, `unity-ecs-dots`, `analyze-profiler-captures`, `ue-testing-debugging`, `ue-mass-entity`.

Sources in `references/research.md`.
