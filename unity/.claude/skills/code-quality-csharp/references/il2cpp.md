# IL2CPP: works in the editor, breaks in the build

Checked on 2026-12-29 in the documentation of Unity 6000.3, 6000.5 and 6000.7. Items marked (general) come from general Unity knowledge: confirm in the project's version.

## Contents
- Recognize it
- Code that was stripped
- What IL2CPP does not run
- Native plugins
- Read a crash from a build
- Check

## Recognize it

| Sign, only in the build | Likely cause |
|---|---|
| `MissingMethodException`, `TypeLoadException`, a type found by name comes back null | Stripped code |
| JSON or a save loads with empty fields | Constructor or members stripped, used only through reflection |
| `ExecutionEngineException` with a generic type | A generic combination that was never compiled (general) |
| `NotSupportedException` when a native library calls back | Missing `MonoPInvokeCallback` (general) |
| `DllNotFoundException`, `EntryPointNotFoundException` | Plugin platform settings, or wrong library name |

Quick test: build with *Managed Stripping Level* at **Minimal**. If the defect vanishes, it was stripping. Then find the exact code to keep, instead of leaving the level low forever.

## Code that was stripped

The linker removes what it does not see being used. It cannot always see reflection, nor code that does not exist yet when the build is analyzed.

| Level | Does |
|---|---|
| Disabled | Removes nothing. Mono only, and its default |
| Minimal | Looks only at UnityEngine and the .NET libraries. Default for IL2CPP |
| Low | Marked for deprecation. Use Minimal or Medium |
| Medium | Looks at every assembly, partially |
| High | Removes as much as possible. Needs full testing |

It is under *Project Settings > Player > Other Settings > Optimization*.

**Keep code with `[Preserve]`** (`UnityEngine.Scripting`), when the code is yours:

- On a type: keeps the type and its default constructor, **not** the other members.
- On a method, property or field: keeps the member, its declaring type and the types in its signature.
- On the assembly: keeps everything in it. A last resort.

**Keep code with `link.xml`**, when the code belongs to a library:

```xml
<linker>
  <assembly fullname="Game.Save">
    <type fullname="Game.Save.SaveData" preserve="all"/>
  </assembly>
  <assembly fullname="Some.Library" preserve="all"/>
</linker>
```

- It goes in `Assets` or a subfolder. There can be several, one per library.
- It does not work inside a package, but one in `Assets` can point to a package's assembly.
- Name the types you need. `preserve="all"` on everything cancels the gain.

**Better than preserving:** use the type directly somewhere the linker sees, or replace reflection with a source generator.

## What IL2CPP does not run

Everything is compiled ahead of time, so nothing can be generated while playing: no `System.Reflection.Emit`, no `dynamic`, no compiled expression trees. Choose libraries that say they support AOT. (general)

## Native plugins

(general)

- On iOS and other platforms that link statically: `[DllImport("__Internal")]`. Elsewhere, the library name without extension.
- A callback from native to C#: a **static** method with `[AOT.MonoPInvokeCallback(typeof(TheDelegate))]`. Keep the delegate in a static field, otherwise the collector takes it while native code still points to it.
- Native code calls from its own thread: do not touch the Unity API there. Queue it for the main thread.
- Structures: `[StructLayout(LayoutKind.Sequential)]`, and `bool` with an explicit `MarshalAs`, because sizes differ.
- Whoever allocates, frees. Do not free in C# what native code allocated.

## Read a crash from a build

A stack of addresses is useless without the **symbols of that very build**. Keep them with each published version, because they cannot be generated again.

- **Android:** choose the symbols output in the build settings, as a zip or inside the `.aab`. With IL2CPP, the zip also brings `libil2cpp`. Upload it to Google Play to see readable stacks in Android Vitals. Unity does not embed symbols in an `.apk`.
- **iOS:** keep the `.dSYM` files of the Xcode archive. (general)
- **Windows:** keep the build's `.pdb` files and the `*_BackUpThisFolder_ButDontShipItWithYourGame` folder. (general) For a `.dmp`, use `windbg-user-exception-triage`, if installed.

`Player.log`, on the player's machine, usually has the first exception, which matters more than the last. (general)

A dump may hold personal data from memory: ask before sending it to anyone.

## Check

- The fix was seen in an **IL2CPP build at the release stripping level**, not in the editor.
- Saving, loading and every screen that uses reflection were opened in that build.
- The symbols of the published version are stored, and someone knows where.

## Sources
- https://docs.unity.com/en-us/engine/6000.7/manual/programming-environment/script-compilation/managed-code-stripping/configure
- https://docs.unity.com/en-us/engine/6000.3/manual/programming-environment/script-compilation/managed-code-stripping/preserving
- https://docs.unity.com/en-us/engine/6000.5/manual/platform-specific/android/developing/testing-and-debugging/symbols
