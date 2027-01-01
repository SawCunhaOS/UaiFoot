# State of AR and mixed reality on 2026-12-28

- **AR Foundation 6.6** on Unity 6.7 and 7000.0. Providers: ARCore, ARKit, visionOS, OpenXR Meta (Quest) and OpenXR Android XR. Not every feature exists on all: see the table.
- **XR Simulation** tests session, movement, camera, planes, images, anchors and occlusion in the editor. Not face or body, in the version checked.
- **ARCore**: *Required* hides the game from unsupported devices; *Optional* installs on all and does not bring the service along. Both must check support at runtime.
- **Unreal**: the documentation keeps the phone AR template with ARKit and ARCore, separate from OpenXR. Its device table is old (it cites ARKit 4). Run a one-day test on your phone before choosing Unreal for AR.
- **Vision Pro**: immersive in Unity requires PolySpatial and a Pro, Enterprise or Industry plan.
- **Quest camera**: only Quest 3 and 3S, with permission, and it does not work in the simulator.
- **Android XR**: with passthrough above half, keep the center of view free of large opaque objects.

## Sources
- https://docs.unity.com/en-us/engine/6000.7/manual/xr/support/aroverview.md
- https://docs.unity3d.com/Packages/com.unity.xr.arfoundation@6.1/manual/xr-simulation/simulation-overview.html
- https://developers.google.com/ar/develop/unity-arf/enable-arcore
- https://developers.google.com/ar/develop/privacy-requirements
- https://dev.epicgames.com/documentation/en-us/unreal-engine/developing-for-handheld-augmented-reality-experiences-in-unreal-engine
- https://dev.epicgames.com/documentation/en-us/unreal-engine/supported-xr-devices-in-unreal-engine
- https://developer.android.com/docs/quality-guidelines/android-xr/immersive
- https://github.com/meta-quest/agentic-tools
- Session times, 30 seconds to the first object, 30 frames and the list of places are this set's guidance. Apple's camera rules come from general knowledge: check in the store.
