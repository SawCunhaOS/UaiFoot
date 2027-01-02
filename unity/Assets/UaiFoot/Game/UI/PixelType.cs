using System.Collections.Generic;
using UnityEngine;
using UnityEngine.TextCore.LowLevel;
using UnityEngine.TextCore.Text;
using UnityEngine.UIElements;
using TextElement = UnityEngine.UIElements.TextElement;

namespace UaiFoot.Game
{
    /// <summary>
    /// Keeps the Jersey pixel fonts sharp: one raster font asset per size on screen, drawn one to one.
    /// The USS classes still name the TTF, which is what shows if the asset cannot be made.
    /// Raster fonts need the standard text generator, not the advanced one.
    /// </summary>
    public static class PixelType
    {
        private static readonly Dictionary<(Font, int), FontAsset> assets = new Dictionary<(Font, int), FontAsset>();
        private static Font jersey10, jersey15;

        /// <summary>Screen px per panel px.</summary>
        public static float Scale = 1f;

        /// <summary>Elements of the classes "n" (Jersey 10), "j" (Jersey 15) and buttons.</summary>
        public static void Watch(TextElement text)
        {
            text.RegisterCallback<GeometryChangedEvent>(OnGeometry);
        }

        public static void WatchAll(VisualElement root) => root.Query<TextElement>().ForEach(text =>
        {
            if (FontOf(text) != null)
                Watch(text);
        });

        /// <summary>After the panel scale changed.</summary>
        public static void ApplyAll(VisualElement root) => root.Query<TextElement>().ForEach(Apply);

        private static void OnGeometry(GeometryChangedEvent e)
        {
            if (e.target is TextElement text)
                Apply(text);
        }

        private static Font FontOf(TextElement text)
        {
            if (jersey10 == null)
            {
                jersey10 = Resources.Load<Font>("UI/Fonts/Jersey10-Regular");
                jersey15 = Resources.Load<Font>("UI/Fonts/Jersey15-Regular");
            }
            if (text.ClassListContains("n"))
                return jersey10;
            return text.ClassListContains("j") || text.ClassListContains("btn") && !text.ClassListContains("plain")
                    && !text.ClassListContains("ordinal")
                ? jersey15
                : null;
        }

        private static void Apply(TextElement text)
        {
            Font font = FontOf(text);
            if (font == null)
                return;
            int size = Mathf.RoundToInt(text.resolvedStyle.fontSize * Scale);
            if (size < 6)
                return;
            // a destroyed asset counts as missing: the cache can outlive a play session
            if (!assets.TryGetValue((font, size), out FontAsset asset) || asset == null)
            {
                asset = FontAsset.CreateFontAsset(font, size, 2, GlyphRenderMode.RASTER_HINTED, 512, 512,
                    AtlasPopulationMode.Dynamic, true);
                assets[(font, size)] = asset;
            }
            if (asset == null || text.style.unityFontDefinition.value.fontAsset == asset)
                return;
            text.style.unityTextGenerator = TextGeneratorType.Standard;
            text.style.unityFontDefinition = new StyleFontDefinition(FontDefinition.FromSDFFont(asset));
        }
    }
}
