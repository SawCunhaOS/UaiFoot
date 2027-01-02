using System;
using System.Collections.Generic;
using Newtonsoft.Json.Linq;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// The pieces of Resources/UI16/season, by their names in season16.json. A piece that is missing
    /// comes back null and the screen draws without it.
    /// </summary>
    public static class SeasonArt
    {
        private const string Folder = "UI16/season/";

        public sealed class Info
        {
            public int Width, Height, Count = 1;
            public float Fps = 1f;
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
                var json = Resources.Load<TextAsset>(Folder + "season16");
                if (json == null)
                    return pieces;
                JObject root = JObject.Parse(json.text);
                foreach (JToken item in (JArray)root["pieces"])
                    pieces[(string)item["name"]] = new Info { Width = (int)item["w"], Height = (int)item["h"] };
                foreach (JToken item in (JArray)root["strips"])
                {
                    var info = new Info
                    {
                        Width = (int)item["cell"][0],
                        Height = (int)item["cell"][1],
                        Count = (int)item["count"],
                        Fps = (float)item["fps"],
                    };
                    if (item["on"] is JArray on)
                    {
                        info.On = new List<(string, int, int)>();
                        foreach (JToken at in on)
                            info.On.Add(((string)at["scene"], (int)at["x"], (int)at["y"]));
                    }
                    pieces[(string)item["name"]] = info;
                }
                return pieces;
            }
        }

        public static Info Find(string name) => Pieces.TryGetValue(name, out Info info) ? info : null;

        public static Texture2D Texture(string name) => Find(name) == null ? null : Resources.Load<Texture2D>(Folder + name);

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

    /// <summary>A scene of 480x120 with its moving parts. Dispose frees the recoloured textures.</summary>
    public sealed class SceneView : VisualElement, IDisposable
    {
        private readonly List<KitPainter> painters = new List<KitPainter>();
        private readonly List<SeasonStrip> moving = new List<SeasonStrip>();

        public SceneView(string name, Kit kit, int scale, IReadOnlyDictionary<string, SeasonArt.Info> pieces)
        {
            AddToClassList("season-scene");
            pickingMode = PickingMode.Ignore;
            SeasonArt.Info scene = pieces["scene/" + name];
            style.width = scene.Width * scale;
            style.height = scene.Height * scale;
            style.flexShrink = 0f;
            Add(new SeasonStrip(Dress(SeasonArt.Texture("scene/" + name), kit), scene, scale));
            foreach (KeyValuePair<string, SeasonArt.Info> piece in pieces)
            {
                if (piece.Value.On == null)
                    continue;
                foreach ((string where, int x, int y) in piece.Value.On)
                {
                    Texture2D texture = where == name ? SeasonArt.Texture(piece.Key) : null;
                    if (texture == null)
                        continue;
                    var strip = new SeasonStrip(Dress(texture, kit), piece.Value, scale);
                    strip.style.position = UnityEngine.UIElements.Position.Absolute;
                    strip.style.left = x * scale;
                    strip.style.top = y * scale;
                    moving.Add(strip);
                    Add(strip);
                }
            }
        }

        // the shirt and trim keys of the art become the club's, as in the tunnel
        private Texture Dress(Texture2D texture, Kit kit)
        {
            if (kit == null || !texture.isReadable)
                return texture;
            var painter = new KitPainter(texture);
            painters.Add(painter);
            return painter.Paint(ActorStage.Colors(kit, 0));
        }

        public void Tick(float time, bool still)
        {
            for (int i = 0; i < moving.Count; i++)
                moving[i].Loop(still ? 0f : time);
        }

        public void Dispose()
        {
            foreach (KitPainter painter in painters)
                painter.Dispose();
            painters.Clear();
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
}
