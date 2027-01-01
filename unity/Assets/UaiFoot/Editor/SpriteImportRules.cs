using UnityEditor;
using UnityEngine;

namespace UaiFoot.EditorTools
{
    /// <summary>Import settings by path, so no .meta has to be written by hand.</summary>
    public sealed class SpriteImportRules : AssetPostprocessor
    {
        private const string Folder = "Assets/UaiFoot/Resources/Sprites/";

        public override uint GetVersion() => 1;

        private void OnPreprocessTexture()
        {
            if (!assetPath.StartsWith(Folder))
                return;
            var importer = (TextureImporter)assetImporter;
            // plain textures: the game recolours and slices them at runtime
            importer.textureType = TextureImporterType.Default;
            importer.npotScale = TextureImporterNPOTScale.None;
            importer.filterMode = FilterMode.Point;
            importer.wrapMode = TextureWrapMode.Clamp;
            importer.textureCompression = TextureImporterCompression.Uncompressed;
            importer.isReadable = true;
            importer.mipmapEnabled = false;
            importer.alphaIsTransparency = true;
            importer.maxTextureSize = 2048;
            importer.spritePixelsPerUnit = 16f;
        }
    }
}
