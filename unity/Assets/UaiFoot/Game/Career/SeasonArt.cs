using System;
using System.Collections.Generic;
using Newtonsoft.Json.Linq;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// The pieces of Resources/UI16/season and UI16/extra, by their names in season16.json, extra16.json and stage2.json. A piece
    /// that is missing comes back null and the screen draws without it.
    /// </summary>
    public static class SeasonArt
    {
        private static readonly (string Folder, string Manifest)[] Sets =
        {
            ("UI16/season/", "season16"), ("UI16/extra/", "extra16"), ("UI16/stage2/", "stage2"),
        };

        public sealed class Info
        {
            public int Width, Height, Count = 1;
            public float Fps = 1f;
            /// <summary>Art pixels a second of a layer that moves by itself.</summary>
            public float Scroll;
            /// <summary>Where a strip stands, in art pixels; null for the middle of its foot.</summary>
            public Vector2Int? Pivot;
            public string Folder;
            /// <summary>The face of a coach's portrait: indexes of people.json.</summary>
            public int Skin, Hair;
            /// <summary>Named places inside a piece, in art pixels; null when it has none.</summary>
            public JObject Layout;
            /// <summary>Animations drawn over a scene: which scene and where, in art pixels.</summary>
            public List<(string Scene, int X, int Y)> On;
        }

        private static Dictionary<string, Info> pieces;

        private static Dictionary<string, Info> Pieces
        {
            get
            {
                if (pieces != null)
                    return pieces;
                pieces = new Dictionary<string, Info>();
                foreach ((string folder, string manifest) in Sets)
                    Read(folder, manifest);
                return pieces;
            }
        }

        private static void Read(string folder, string manifest)
        {
            var json = Resources.Load<TextAsset>(folder + manifest);
            if (json == null)
                return;
            JObject root = JObject.Parse(json.text);
            foreach (JToken item in (JArray)root["pieces"])
            {
                pieces[(string)item["name"]] = new Info
                {
                    Width = (int)item["w"], Height = (int)item["h"], Folder = folder, Layout = item["layout"] as JObject,
                    Scroll = (float?)item["scroll"] ?? 0f,
                    On = Places(item["on"]),
                };
            }
            foreach (JToken item in (JArray)root["strips"])
            {
                var info = new Info
                {
                    Width = (int)item["cell"][0],
                    Height = (int)item["cell"][1],
                    Count = (int)item["count"],
                    Fps = (float)item["fps"],
                    Folder = folder,
                    Skin = (int?)item["skin"] ?? 0,
                    Hair = (int?)item["hair"] ?? 0,
                    Pivot = item["pivot"] is JArray pivot ? new Vector2Int((int)pivot[0], (int)pivot[1]) : (Vector2Int?)null,
                };
                info.On = Places(item["on"]);
                pieces[(string)item["name"]] = info;
            }
        }

        private static List<(string, int, int)> Places(JToken token)
        {
            if (!(token is JArray on))
                return null;
            var places = new List<(string, int, int)>();
            foreach (JToken at in on)
                places.Add(((string)at["scene"], (int)at["x"], (int)at["y"]));
            return places;
        }

        public static Info Find(string name) => Pieces.TryGetValue(name, out Info info) ? info : null;

        /// <summary>Whose colours the drawings wear: the career's club and coach. Null before there is one.</summary>
        public static Func<KitColors> Wear;

        private static readonly Dictionary<string, KitPainter> painters = new Dictionary<string, KitPainter>();

        /// <summary>A piece painted for the career's club and coach.</summary>
        public static Texture2D Texture(string name) =>
            Texture(name, Wear?.Invoke() ?? KitPainter.Team("#f28c28", "#f5f5f5", "#f28c28"));

        /// <summary>A piece in those colours; one without key colours is the file itself.</summary>
        public static Texture2D Texture(string name, KitColors colors)
        {
            if (!(Find(name) is Info info))
                return null;
            var sheet = Resources.Load<Texture2D>(info.Folder + name);
            if (sheet == null || !sheet.isReadable)
                return sheet;
            if (!painters.TryGetValue(name, out KitPainter painter))
                painters[name] = painter = new KitPainter(sheet);
            return painter.HasKeys ? painter.Paint(colors) : sheet;
        }

        /// <summary>A piece, or the first frame of a strip, at that many panel px per art pixel.</summary>
        public static SeasonStrip Picture(string name, int scale = Art.Pixel)
        {
            Texture2D texture = Texture(name);
            return texture == null ? null : new SeasonStrip(texture, Find(name), scale);
        }

        /// <summary>The face of the board or the crowd, furious (1) to delighted (5), for a bar of 0 to 100.</summary>
        public static SeasonStrip Face(string who, int value, int scale = 2) =>
            Picture("face/" + who + "-" + Mathf.Clamp(1 + value / 20, 1, 5), scale);

        /// <summary>A scene that marks the club with its colours, with the animations that belong on it.</summary>
        public static SceneView Scene(string name, Kit kit, int scale = 2) =>
            Texture("scene/" + name) == null ? null : new SceneView(name, kit, scale, Pieces);

        /// <param name="code">The sender's code of events.json, in any case.</param>
        public static PortraitView Portrait(string code, string name, string mood, int scale = Art.Pixel) =>
            new PortraitView((code ?? "").ToLowerInvariant(), name, mood, scale);
    }

    /// <summary>One frame at a time of a piece of the season.</summary>
    public sealed class SeasonStrip : Image
    {
        private readonly SeasonArt.Info info;
        private int frame = -1;

        public int Count => info.Count;
        public float Fps => info.Fps;
        public float Duration => info.Count / info.Fps;

        public SeasonStrip(Texture texture, SeasonArt.Info info, int scale)
        {
            this.info = info;
            image = texture;
            scaleMode = ScaleMode.StretchToFill;
            pickingMode = PickingMode.Ignore;
            style.width = info.Width * scale;
            style.height = info.Height * scale;
            style.flexShrink = 0f;
            Frame(0);
        }

        public void Frame(int index)
        {
            int next = Mathf.Clamp(index, 0, info.Count - 1);
            if (next == frame)
                return;
            frame = next;
            Art.Crop(this, new Rect(next * info.Width, 0, info.Width, info.Height));
        }

        public void Loop(float time) => Frame((int)(time * info.Fps) % info.Count);

        /// <summary>0..1 of a strip played once.</summary>
        public void Play(float t) => Frame((int)(t * info.Count));
    }

    /// <summary>A scene of 480x120 with its moving parts, in the colours of one club.</summary>
    public sealed class SceneView : VisualElement
    {
        private readonly List<SeasonStrip> moving = new List<SeasonStrip>();

        public SceneView(string name, Kit kit, int scale, IReadOnlyDictionary<string, SeasonArt.Info> pieces)
        {
            AddToClassList("season-scene");
            pickingMode = PickingMode.Ignore;
            SeasonArt.Info scene = pieces["scene/" + name];
            style.width = scene.Width * scale;
            style.height = scene.Height * scale;
            style.flexShrink = 0f;
            Texture Dressed(string piece) =>
                kit == null ? SeasonArt.Texture(piece) : SeasonArt.Texture(piece, ActorStage.Colors(kit, 0));
            Add(new SeasonStrip(Dressed("scene/" + name), scene, scale));
            foreach (KeyValuePair<string, SeasonArt.Info> piece in pieces)
            {
                if (piece.Value.On == null)
                    continue;
                foreach ((string where, int x, int y) in piece.Value.On)
                {
                    Texture texture = where == name ? Dressed(piece.Key) : null;
                    if (texture == null)
                        continue;
                    var strip = new SeasonStrip(texture, piece.Value, scale);
                    strip.style.position = UnityEngine.UIElements.Position.Absolute;
                    strip.style.left = x * scale;
                    strip.style.top = y * scale;
                    moving.Add(strip);
                    Add(strip);
                }
            }
        }

        public void Tick(float time, bool still)
        {
            for (int i = 0; i < moving.Count; i++)
                moving[i].Loop(still ? 0f : time);
        }
    }

    /// <summary>Who is talking, by portrait/{code}-{mood}; their initials while there is none.</summary>
    public sealed class PortraitView : VisualElement
    {
        private readonly SeasonStrip face, talk;

        public PortraitView(string code, string name, string mood, int scale)
        {
            AddToClassList("portrait");
            face = SeasonArt.Picture("portrait/" + code + "-" + mood, scale) ?? SeasonArt.Picture("portrait/" + code + "-neutral", scale);
            talk = SeasonArt.Picture("portrait/" + code + "-talk", scale);
            if (face == null)
            {
                Add(Ui.Text(Ui.Initials(string.IsNullOrEmpty(name) ? "?" : name), "n t72"));
                return;
            }
            style.width = face.style.width;
            style.height = face.style.height;
            Add(face);
            if (talk != null)
            {
                talk.style.position = UnityEngine.UIElements.Position.Absolute;
                talk.style.left = 0;
                talk.style.top = 0;
                talk.style.visibility = Visibility.Hidden;
                Add(talk);
            }
        }

        /// <summary>The mouth moves while the words come out.</summary>
        public void Talk(bool talking, float time)
        {
            if (talk == null)
                return;
            talk.style.visibility = talking ? Visibility.Visible : Visibility.Hidden;
            if (talking)
                talk.Loop(time);
        }
    }

    /// <summary>
    /// A drawing over the whole screen at the smallest whole scale that covers it, cropped. What is laid on it is
    /// placed in its own art pixels; the alignment says which edge is kept (0 the left or top, 1 the right or bottom).
    /// </summary>
    public sealed class CoverStage : VisualElement
    {
        private const int Base = Art.Pixel;

        public ArtStage Stage { get; }

        public CoverStage(string name, float alignX = 0.5f, float alignY = 0.5f)
            : this(new ArtStage(name, Base), alignX, alignY) { }

        private CoverStage(ArtStage stage, float alignX, float alignY)
        {
            Stage = stage;
            AddToClassList("cover");
            pickingMode = PickingMode.Ignore;
            stage.style.position = UnityEngine.UIElements.Position.Absolute;
            stage.style.transformOrigin = new TransformOrigin(0f, 0f, 0f);
            Add(stage);
            RegisterCallback<GeometryChangedEvent>(_ =>
            {
                float width = contentRect.width, height = contentRect.height;
                if (!(width > 0f && height > 0f))
                    return;
                float artWidth = stage.style.width.value.value / Base, artHeight = stage.style.height.value.value / Base;
                int scale = Mathf.CeilToInt(Mathf.Max(width / artWidth, height / artHeight) - 0.001f);
                float factor = scale / (float)Base;
                stage.style.scale = new Scale(new Vector3(factor, factor, 1f));
                stage.style.left = Mathf.Round((width - artWidth * scale) * alignX);
                stage.style.top = Mathf.Round((height - artHeight * scale) * alignY);
            });
        }
    }

    /// <summary>A drawn background that other drawings and words are laid on, in its own art pixels.</summary>
    public sealed class ArtStage : VisualElement
    {
        private readonly SeasonArt.Info info;

        public int Scale { get; }

        public ArtStage(string name, int scale)
        {
            Scale = scale;
            info = SeasonArt.Find(name);
            pickingMode = PickingMode.Ignore;
            style.width = (info?.Width ?? 480) * scale;
            style.height = (info?.Height ?? 270) * scale;
            style.flexShrink = 0f;
            SeasonStrip back = SeasonArt.Picture(name, scale);
            if (back != null)
                Put(back, 0, 0);
        }

        /// <summary>A place of the piece's layout, or the fallback while the art has none.</summary>
        public Vector2Int Point(string key, int x, int y) =>
            info?.Layout?[key] is JArray at ? new Vector2Int((int)at[0], (int)at[1]) : new Vector2Int(x, y);

        public RectInt Box(string key, int x, int y, int width, int height) =>
            info?.Layout?[key] is JArray at && at.Count > 3
                ? new RectInt((int)at[0], (int)at[1], (int)at[2], (int)at[3])
                : new RectInt(x, y, width, height);

        public T Put<T>(T child, int x, int y) where T : VisualElement
        {
            child.style.position = UnityEngine.UIElements.Position.Absolute;
            child.style.left = x * Scale;
            child.style.top = y * Scale;
            Add(child);
            return child;
        }

        public T Fit<T>(T child, RectInt box) where T : VisualElement
        {
            child.style.width = box.width * Scale;
            child.style.height = box.height * Scale;
            return Put(child, box.x, box.y);
        }

        /// <summary>A drawing standing with its pivot (or the middle of its foot) on the point; null while it is not drawn.</summary>
        /// <param name="size">How many times bigger than the background's own pixels.</param>
        public SeasonStrip Stand(string name, Vector2Int feet, int size = 1)
        {
            SeasonStrip strip = SeasonArt.Picture(name, Scale * size);
            if (strip == null)
                return null;
            SeasonArt.Info piece = SeasonArt.Find(name);
            Vector2Int pivot = piece.Pivot ?? new Vector2Int(piece.Width / 2, piece.Height);
            return Put(strip, feet.x - pivot.x * size, feet.y - pivot.y * size);
        }
    }
}
