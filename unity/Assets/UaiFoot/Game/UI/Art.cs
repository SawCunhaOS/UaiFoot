using System.Collections.Generic;
using Newtonsoft.Json.Linq;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The pieces of Resources/UI16, drawn at 4 panel px per art pixel.</summary>
    public static class Art
    {
        public const int Pixel = 4;

        public struct StripInfo
        {
            public int Width, Height, Count;
            public float Fps;
        }

        private static readonly Dictionary<string, Texture2D> textures = new Dictionary<string, Texture2D>();
        private static Dictionary<string, StripInfo> strips;

        public static Texture2D Texture(string name)
        {
            if (!textures.TryGetValue(name, out Texture2D texture) || texture == null)
            {
                textures[name] = texture = Resources.Load<Texture2D>("UI16/" + name);
                if (texture == null)
                    Debug.LogError("UaiFoot: missing art Resources/UI16/" + name);
            }
            return texture;
        }

        /// <summary>Cell size and frame count of a strip, from ui16.json.</summary>
        public static StripInfo Info(string name)
        {
            if (strips == null)
            {
                strips = new Dictionary<string, StripInfo>();
                var json = Resources.Load<TextAsset>("UI16/ui16");
                if (json == null)
                    Debug.LogError("UaiFoot: missing Resources/UI16/ui16.json");
                else
                {
                    foreach (JToken item in (JArray)JObject.Parse(json.text)["strips"])
                    {
                        strips[(string)item["name"]] = new StripInfo
                        {
                            Width = (int)item["cell"][0],
                            Height = (int)item["cell"][1],
                            Count = (int)item["count"],
                            Fps = (float)item["fps"],
                        };
                    }
                }
            }
            return strips.TryGetValue(name, out StripInfo info) ? info : new StripInfo { Width = 16, Height = 16, Count = 1, Fps = 1f };
        }

        /// <summary>A whole piece as an element, at a whole number of panel px per art pixel.</summary>
        public static Image Picture(string name, int scale = Pixel)
        {
            Texture2D texture = Texture(name);
            var image = new Image { image = texture, scaleMode = ScaleMode.StretchToFill, pickingMode = PickingMode.Ignore };
            if (texture != null)
            {
                image.style.width = texture.width * scale;
                image.style.height = texture.height * scale;
            }
            image.style.flexShrink = 0f;
            return image;
        }

        /// <summary>
        /// Shows that part of the image (pixels, from the top left). In 6000.7 Image.sourceRect does not
        /// ask for a repaint by itself: without this the element keeps the mesh it first drew.
        /// </summary>
        public static void Crop(Image image, Rect pixels)
        {
            image.sourceRect = pixels;
            image.MarkDirtyRepaint();
        }

        /// <summary>A white 16x16 icon tinted to the text colour it sits with.</summary>
        public static Image Icon(string name, Color tint, int scale = 2)
        {
            Image icon = Picture("icons/" + name, scale);
            icon.tintColor = tint;
            return icon;
        }

        /// <summary>One frame of a strip as its own texture, for repeating it over an area.</summary>
        public static Texture2D Cell(string name, int index)
        {
            string key = name + "#" + index;
            if (textures.TryGetValue(key, out Texture2D cell) && cell != null)
                return cell;
            StripInfo info = Info(name);
            Texture2D strip = Texture(name);
            if (strip == null || !strip.isReadable)
                return null;
            cell = new Texture2D(info.Width, info.Height, TextureFormat.RGBA32, false)
            {
                filterMode = FilterMode.Point,
                wrapMode = TextureWrapMode.Repeat,
            };
            cell.SetPixels(strip.GetPixels(index * info.Width, 0, info.Width, info.Height));
            cell.Apply(false, true);
            return textures[key] = cell;
        }

        /// <summary>Repeats a piece sideways, as sky, grass and dithers do.</summary>
        public static VisualElement Tiled(string name, int scale = Pixel, bool vertical = false)
        {
            Texture2D texture = Texture(name);
            var element = new VisualElement { pickingMode = PickingMode.Ignore };
            if (texture == null)
                return element;
            element.style.backgroundImage = texture;
            element.style.backgroundSize = new BackgroundSize(texture.width * scale, texture.height * scale);
            element.style.backgroundRepeat = vertical
                ? new BackgroundRepeat(Repeat.NoRepeat, Repeat.Repeat)
                : new BackgroundRepeat(Repeat.Repeat, Repeat.NoRepeat);
            if (vertical)
                element.style.width = texture.width * scale;
            else
                element.style.height = texture.height * scale;
            return element;
        }
    }

    /// <summary>One frame at a time of a horizontal strip.</summary>
    public sealed class Strip : Image
    {
        private readonly Art.StripInfo info;
        private int frame = -1;

        public int Count => info.Count;
        public float Fps => info.Fps;

        public Strip(string name, int scale = Art.Pixel)
        {
            info = Art.Info(name);
            image = Art.Texture(name);
            scaleMode = ScaleMode.StretchToFill;
            pickingMode = PickingMode.Ignore;
            style.width = info.Width * scale;
            style.height = info.Height * scale;
            style.flexShrink = 0f;
            Frame(0);
        }

        public void Frame(int index)
        {
            int next = Mathf.Clamp(index, 0, Mathf.Max(0, info.Count - 1));
            if (next == frame)
                return;
            frame = next;
            Art.Crop(this, new Rect(next * info.Width, 0, info.Width, info.Height));
        }

        public void Loop(float time) => Frame((int)(time * info.Fps) % Mathf.Max(1, info.Count));

        /// <summary>Position 0..1 of a strip that plays once and stops on its last frame.</summary>
        public void Play(float t) => Frame((int)(t * info.Count));
    }
}
