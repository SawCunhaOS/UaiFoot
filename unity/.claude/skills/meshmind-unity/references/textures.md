# Textures by render pipeline

**From glTF ORM to Unity**

| Channel | glTF ORM | Unity Mask Map |
| :-- | :-- | :-- |
| R | Occlusion | Metallic |
| G | Roughness | Occlusion |
| B | Metallic | Detail mask in HDRP, unused in URP |
| A | none | Smoothness = 1 - roughness |

| Pipeline | Where it goes |
| :-- | :-- |
| URP Lit | The **same** texture in **Metallic Map** and in **Occlusion Map**; Source: Metallic Alpha. [Manual](https://docs.unity3d.com/Manual/urp/shaders-in-universalrp-channel-packed-texture.html) |
| HDRP Lit | **Mask Map**. Without a detail map the blue channel has no effect |
| Built-in Standard | **Metallic** (R and A) and **Occlusion** (G) |

**Import settings**

| Texture | sRGB | Type |
| :-- | :-- | :-- |
| Base color, emission | On | Default |
| Mask Map, height | **Off** | Default |
| Normal | does not apply | Normal map |

The URP smoothness slider multiplies the map: leave it at 1.
