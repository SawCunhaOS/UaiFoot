using System;
using System.Collections.Generic;
using UnityEngine;

namespace UaiFoot.Game
{
    public struct KitColors : IEquatable<KitColors>
    {
        public Color32 Shirt, Trim, Shorts, Socks;
        /// <summary>Indexes into the skin and hair presets.</summary>
        public int Skin, Hair;

        public bool Equals(KitColors o) =>
            Same(Shirt, o.Shirt) && Same(Trim, o.Trim) && Same(Shorts, o.Shorts)
            && Same(Socks, o.Socks) && Skin == o.Skin && Hair == o.Hair;

        public override bool Equals(object obj) => obj is KitColors o && Equals(o);

        public override int GetHashCode() =>
            (Pack(Shirt), Pack(Trim), Pack(Shorts), Pack(Socks), Skin, Hair).GetHashCode();

        private static int Pack(Color32 c) => (c.r << 16) | (c.g << 8) | c.b;
        private static bool Same(Color32 a, Color32 b) => Pack(a) == Pack(b);
    }

    /// <summary>
    /// Recolours the key colours of a sheet, one texture per distinct combination. The colour rule
    /// is the one of art/preview.py (tones and recolor).
    /// </summary>
    public sealed class KitPainter : IDisposable
    {
        // Key colours per part (shirt, trim, shorts, socks, skin, hair): light, medium, dark.
        private static readonly int[] Keys =
        {
            0xff0000, 0xc00000, 0x800000,
            0xffff00, 0xc0c000, 0x808000,
            0x00ff00, 0x00c000, 0x008000,
            0x0000ff, 0x0000c0, 0x000080,
            0xff00ff, 0xc000c0, 0x800080,
            0x00ffff, 0x00c0c0, 0x008080,
        };

        // replaced by people.json (UsePeople); these first four are the fallback and match it
        private static string[][] Skins =
        {
            new[] { "#f6c9a0", "#e0a57d", "#ad705a" }, new[] { "#dfa272", "#bd7f55", "#8a5540" },
            new[] { "#b0754c", "#8c5938", "#633b2c" }, new[] { "#85543a", "#684029", "#472a22" },
        };

        private static string[][] Hairs =
        {
            new[] { "#4d4658", "#2c2635", "#17131f" }, new[] { "#8a5632", "#653b22", "#3f2218" },
            new[] { "#4d4658", "#2c2635", "#17131f" }, new[] { "#f6d878", "#d3a844", "#99702c" },
        };

        // no yellow: the referee wears it
        private static readonly string[] KeeperShirts =
        {
            "#e8702a", "#36c08a", "#2f6fd0", "#7b3fa0", "#d9452b", "#e86aa6",
        };

        /// <summary>Reads the skin and hair ramps of Resources/Sprites/people.json.</summary>
        public static void UsePeople(string json)
        {
            var people = Newtonsoft.Json.JsonConvert.DeserializeObject<People>(json);
            if (people?.skins != null && people.skins.Length > 0)
                Skins = people.skins;
            if (people?.hairs != null && people.hairs.Length > 0)
                Hairs = people.hairs;
        }

        // lower case: the names of the file
        [UnityEngine.Scripting.Preserve]
        private sealed class People
        {
#pragma warning disable 0649
            [UnityEngine.Scripting.Preserve] public string[][] skins;
            [UnityEngine.Scripting.Preserve] public string[][] hairs;
#pragma warning restore 0649
        }

        private readonly Color32[] source;
        private readonly int width, height;
        // index of the pixels to repaint and which key each one is
        private readonly List<int> pixels = new List<int>();
        private readonly List<byte> pixelKeys = new List<byte>();
        private readonly Dictionary<KitColors, Texture2D> cache = new Dictionary<KitColors, Texture2D>();

        /// <summary>False when the sheet has nothing to repaint.</summary>
        public bool HasKeys => pixels.Count > 0;

        public static bool IsKey(Color32 c) => c.a == 255 && Array.IndexOf(Keys, (c.r << 16) | (c.g << 8) | c.b) >= 0;

        public int Width => width;
        public int Height => height;

        public KitPainter(Texture2D sheet)
        {
            source = sheet.GetPixels32();
            width = sheet.width;
            height = sheet.height;
            for (int i = 0; i < source.Length; i++)
            {
                Color32 c = source[i];
                if (c.a != 255)
                    continue;
                int key = Array.IndexOf(Keys, (c.r << 16) | (c.g << 8) | c.b);
                if (key < 0)
                    continue;
                pixels.Add(i);
                pixelKeys.Add((byte)key);
            }
        }

        public Texture2D Paint(KitColors colors)
        {
            if (cache.TryGetValue(colors, out Texture2D texture))
                return texture;

            texture = Make(Pixels(colors), width, height);
            cache[colors] = texture;
            return texture;
        }

        /// <summary>A copy of a sheet with only the shirt keys replaced, by exactly these colours.</summary>
        public static Texture2D Ramp(Texture2D sheet, Color32 light, Color32 medium, Color32 dark)
        {
            Color32[] output = sheet.GetPixels32();
            for (int i = 0; i < output.Length; i++)
            {
                if (output[i].a != 255)
                    continue;
                int key = Array.IndexOf(Keys, (output[i].r << 16) | (output[i].g << 8) | output[i].b);
                if (key >= 0 && key < 3)
                    output[i] = key == 0 ? light : key == 1 ? medium : dark;
            }
            return Make(output, sheet.width, sheet.height);
        }

        private static Texture2D Make(Color32[] pixels, int width, int height)
        {
            var texture = new Texture2D(width, height, TextureFormat.RGBA32, false)
            {
                filterMode = FilterMode.Point,
                wrapMode = TextureWrapMode.Clamp,
            };
            texture.SetPixels32(pixels);
            texture.Apply(false, true);
            return texture;
        }

        /// <summary>The sheet in those colours, as the pixels of its texture (bottom row first).</summary>
        public Color32[] Pixels(KitColors colors)
        {
            Color32[] shades = Shades(colors);
            var output = (Color32[])source.Clone();
            for (int i = 0; i < pixels.Count; i++)
                output[pixels[i]] = shades[pixelKeys[i]];
            return output;
        }

        /// <summary>The 18 colours that replace the keys, in key order.</summary>
        public static Color32[] Shades(KitColors colors)
        {
            var shades = new Color32[Keys.Length];
            Tones(shades, 0, colors.Shirt);
            Tones(shades, 1, colors.Trim);
            Tones(shades, 2, colors.Shorts);
            Tones(shades, 3, colors.Socks);
            for (int i = 0; i < 3; i++)
            {
                shades[12 + i] = Hex(Skins[colors.Skin % Skins.Length][i]);
                shades[15 + i] = Hex(Hairs[colors.Hair % Hairs.Length][i]);
            }
            return shades;
        }

        public void Dispose()
        {
            foreach (Texture2D texture in cache.Values)
                UnityEngine.Object.Destroy(texture);
            cache.Clear();
        }

        // Dark colours are lifted so they do not melt into the outline; light goes towards white
        // and dark towards a violet black.
        private static void Tones(Color32[] shades, int part, Color32 c)
        {
            double brightness = Luminance(c);
            if (brightness < 64)
                c = Mix(c, 138, 132, 168, 0.5 * (64 - brightness) / 64);
            shades[part * 3] = Mix(c, 255, 255, 255, 0.22);
            shades[part * 3 + 1] = c;
            shades[part * 3 + 2] = Mix(c, 24, 10, 48, 0.34);
        }

        // Math.Round is half-to-even, like Python's round().
        private static Color32 Mix(Color32 c, int r, int g, int b, double t) => new Color32(
            (byte)Math.Round(c.r * (1 - t) + r * t),
            (byte)Math.Round(c.g * (1 - t) + g * t),
            (byte)Math.Round(c.b * (1 - t) + b * t),
            255);

        private static double Luminance(Color32 c) => 0.299 * c.r + 0.587 * c.g + 0.114 * c.b;

        // ---- colour choices ----

        /// <summary>"#rrggbb"; grey when it is not.</summary>
        public static Color32 Hex(string hex)
        {
            if (hex != null && hex.Length == 7 && hex[0] == '#'
                && int.TryParse(hex.Substring(1), System.Globalization.NumberStyles.HexNumber, null, out int v))
                return new Color32((byte)(v >> 16), (byte)(v >> 8), (byte)v, 255);
            return new Color32(128, 128, 128, 255);
        }

        public static int Distance(Color32 a, Color32 b) =>
            Math.Abs(a.r - b.r) + Math.Abs(a.g - b.g) + Math.Abs(a.b - b.b);

        /// <summary>Skin and hair, always the same for the same player.</summary>
        public static void Looks(int playerId, ref KitColors colors)
        {
            uint h = unchecked((uint)playerId * 2654435761u);
            colors.Skin = (int)((h >> 8) % (uint)Skins.Length);
            colors.Hair = (int)((h >> 17) % (uint)Hairs.Length);
        }

        /// <summary>The trim takes the shorts colour, or white/black when that would not show on the shirt.</summary>
        public static KitColors Team(string shirt, string shorts, string socks)
        {
            var colors = new KitColors { Shirt = Hex(shirt), Shorts = Hex(shorts), Socks = Hex(socks) };
            colors.Trim = colors.Shorts;
            if (Math.Abs(Luminance(colors.Trim) - Luminance(colors.Shirt)) < 40)
                colors.Trim = Hex(Luminance(colors.Shirt) < 128 ? "#f5f5f5" : "#202030");
            return colors;
        }

        public static KitColors Keeper(int side, Color32 homeShirt, Color32 awayShirt)
        {
            // Each side searches its own half of the list, so the two keepers never match.
            int pick = side;
            for (int i = side; i < KeeperShirts.Length; i += 2)
            {
                Color32 c = Hex(KeeperShirts[i]);
                if (Distance(c, homeShirt) > 160 && Distance(c, awayShirt) > 160)
                {
                    pick = i;
                    break;
                }
            }
            string shirt = KeeperShirts[pick];
            return Team(shirt, "#2a2438", shirt);
        }

        public static KitColors Referee(Color32 homeShirt, Color32 awayShirt)
        {
            Color32 black = Hex("#1c1a24"), yellow = Hex("#e8e337");
            bool clash = Distance(homeShirt, black) < 120 || Distance(awayShirt, black) < 120;
            KitColors colors = clash ? Team("#e8e337", "#1c1a24", "#1c1a24") : Team("#1c1a24", "#1c1a24", "#1c1a24");
            if (!clash)
                colors.Trim = yellow;
            Looks(7, ref colors);
            return colors;
        }
    }
}
