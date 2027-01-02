using System;
using System.IO;
using UnityEditor;
using UnityEngine;

namespace UaiFoot.EditorTools
{
    /// <summary>Import settings by path, so no .meta has to be written by hand.</summary>
    public sealed class SpriteImportRules : AssetPostprocessor
    {
        private const string Sprites = "Assets/UaiFoot/Resources/Sprites/";
        private const string Interface = "Assets/UaiFoot/Resources/UI16/";

        // these repeat side by side
        private static readonly string[] Tiling = { "sky", "grass-band", "lockers", "dither-h", "dither-v" };

        public override uint GetVersion() => 2;

        private void OnPreprocessTexture()
        {
            if (!assetPath.StartsWith(Sprites) && !assetPath.StartsWith(Interface))
                return;
            var importer = (TextureImporter)assetImporter;
            // plain textures: the game recolours and slices them at runtime
            importer.textureType = TextureImporterType.Default;
            importer.npotScale = TextureImporterNPOTScale.None;
            importer.filterMode = FilterMode.Point;
            importer.wrapMode = Array.IndexOf(Tiling, Path.GetFileNameWithoutExtension(assetPath)) >= 0
                ? TextureWrapMode.Repeat
                : TextureWrapMode.Clamp;
            importer.textureCompression = TextureImporterCompression.Uncompressed;
            importer.isReadable = true;
            importer.mipmapEnabled = false;
            importer.alphaIsTransparency = true;
            importer.maxTextureSize = 2048;
            importer.spritePixelsPerUnit = 16f;
        }
    }
}
