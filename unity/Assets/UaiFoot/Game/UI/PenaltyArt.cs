using System.Collections.Generic;
using Newtonsoft.Json.Linq;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The penalty pieces of Resources/UI16/extra, by their names in extra16.json.</summary>
    public static class PenaltyArt
    {
        private const string Folder = "UI16/extra/";

        public sealed class Piece
        {
            public int Width, Height, Count = 1;
            public float Fps = 1f;
            /// <summary>The point of a cell that is placed, in art pixels.</summary>
            public Vector2 Pivot;
            /// <summary>Where an animation goes on its scene, in art pixels.</summary>
            public Vector2 On;
            /// <summary>Drawn in the key colours of the kit.</summary>
            public bool Keyed;
            public JObject Layout;
        }

        private static Dictionary<string, Piece> pieces;

        // Play without a domain reload keeps statics: new art must be read again
        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.SubsystemRegistration)]
        private static void Forget() => pieces = null;

        public static Piece Find(string name)
        {
            if (pieces == null)
                Load();
            return pieces.TryGetValue(name, out Piece piece) ? piece : null;
        }

        public static Texture2D Texture(string name) => Resources.Load<Texture2D>(Folder + name);

        private static void Load()
        {
            pieces = new Dictionary<string, Piece>();
            var json = Resources.Load<TextAsset>(Folder + "extra16");
            if (json == null)
            {
                Debug.LogError("UaiFoot: missing Resources/UI16/extra/extra16.json");
                return;
            }
            JObject root = JObject.Parse(json.text);
            foreach (string list in new[] { "pieces", "strips" })
            {
                foreach (JToken item in (JArray)root[list])
                {
                    var size = item["cell"] as JArray;
                    pieces[(string)item["name"]] = new Piece
                    {
                        Width = size != null ? (int)size[0] : (int)item["w"],
                        Height = size != null ? (int)size[1] : (int)item["h"],
                        Count = (int?)item["count"] ?? 1,
                        Fps = (float?)item["fps"] ?? 1f,
                        Pivot = item["pivot"] is JArray p ? new Vector2((float)p[0], (float)p[1]) : Vector2.zero,
                        Keyed = (bool?)item["keyed"] ?? false,
                        Layout = item["layout"] as JObject,
                        On = item["on"] is JArray on && on.Count > 0
                            ? new Vector2((float)on[0]["x"], (float)on[0]["y"]) : Vector2.zero,
                    };
                }
            }
        }
    }

    /// <summary>One piece on the penalty stage, placed by its pivot in art pixels. Missing art draws nothing.</summary>
    public sealed class PenaltySprite : Image
    {
        private PenaltyArt.Piece piece;
        private int frame = -1;

        public PenaltySprite(VisualElement parent)
        {
            AddToClassList("pk-sprite");
            scaleMode = ScaleMode.StretchToFill;
            pickingMode = PickingMode.Ignore;
            style.display = DisplayStyle.None;
            parent.Add(this);
        }

        public void Show(PenaltyArt.Piece what, Texture texture, int index, Vector2 at)
        {
            if (what == null || texture == null)
            {
                Hide();
                return;
            }
            style.display = DisplayStyle.Flex;
            int next = Mathf.Clamp(index, 0, what.Count - 1);
            style.left = Motion.Snap((at.x - what.Pivot.x) * Art.Pixel);
            style.top = Motion.Snap((at.y - what.Pivot.y) * Art.Pixel);
            if (what == piece && image == texture && next == frame)
                return;
            piece = what;
            frame = next;
            image = texture;
            style.width = what.Width * Art.Pixel;
            style.height = what.Height * Art.Pixel;
            Art.Crop(this, new Rect(next * what.Width, 0, what.Width, what.Height));
        }

        public void Hide() => style.display = DisplayStyle.None;
    }
}
