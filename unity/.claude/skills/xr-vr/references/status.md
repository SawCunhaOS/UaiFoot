# State of VR on 2026-12-28

## Unity 6.7 packages
OpenXR 1.18, XR Interaction Toolkit 3.7, XR Hands 1.10, Android XR 1.4. The Oculus package is obsolete since 6.5. Meta recommends the OpenXR path for new projects on Unity 6. The Unity manual inside Meta's skills still cites the old loader: follow the documentation.

## Unreal
- The VR Template uses OpenXR and lists Quest, Rift S, Index, Vive and Samsung Galaxy XR. OpenXR in Unreal serves only headsets.
- Android XR support was announced by Google as a preview targeting 5.6.1. Check on 5.8 and 5.9.
- The Quest guide in Meta's skills mentions "UE 5.3+" and Marketplace: it is dated. Use the settings, confirm the names.

## Stores

| Store | What weighs |
|---|---|
| **Meta Horizon Store** | Minimum of 60 rendered frames, with a display at 72 Hz or more. ARM64, privacy policy, 5 real screenshots. Review of 1 to 2 weeks. Keeps 30%, unless agreed otherwise |
| **Steam Frame Verified** | 72 frames at 1728×1728, Frame buttons on screen, everything accessible in the default configuration, running on the device itself |
| **Android XR** | Under 11.1 ms at 90 Hz or 13.8 ms at 72 Hz. Playable with hands only. Targets of 48dp or more |

Steam registration and deadlines: `store-steam`.

## Devices
Quest 2, 3, 3S and Pro; Meta VR Glasses, without controllers and with a smaller field of view; Steam Frame; Samsung Galaxy XR; Vision Pro; PC headsets. Local sales availability was not checked.

## Sources
- Packages: https://docs.unity.com/en-us/engine/6000.7/manual/xr/support/support-packages.md
- Meta and OpenXR: https://developers.meta.com/horizon/documentation/unity/unity-xr-plugin/
- Performance requirement: https://developers.meta.com/vr/resources/vrc-quest-performance-1/
- Steam Frame: https://partner.steamgames.com/doc/steamhardware/steamframe/compat
- Android XR: https://developer.android.com/docs/quality-guidelines/android-xr/immersive
- VR Template: https://dev.epicgames.com/documentation/en-us/unreal-engine/vr-template-in-unreal-engine
- Comfort, review and Quest settings: https://github.com/meta-quest/agentic-tools
- The 10 to 15 minute session, the playtest advice and the "one device first" target are this set's guidance.
