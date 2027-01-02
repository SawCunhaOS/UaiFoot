# Sources, checked on 2026-12-28

- Unity Performance Testing: https://docs.unity3d.com/Packages/com.unity.test-framework.performance@3.1/manual/index.html
  - Reference `Unity.PerformanceTesting` in the test asmdef, keep a single quality level and turn VSync off.
- Entities 1.4: https://docs.unity3d.com/Packages/com.unity.entities@1.4/changelog/CHANGELOG.html
  - `Entities.ForEach` and Aspects are obsolete. Use `IJobEntity` and `SystemAPI.Query`.
- Garbage collector in Unity 7000.0: IL2CPP uses Boehm, incremental by default. With CoreCLR the collector is different, and old advice about incremental mode does not apply.
  https://docs.unity.com/en-us/engine/7000.0/manual/programming-environment/overview-of-dot-net-in-unity/csharp-compiler

"Where it usually is" and the `stat` commands come from general engine knowledge. Use them as a list of suspects, never in place of measuring.
