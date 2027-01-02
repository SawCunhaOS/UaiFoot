using System;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>One player of the match sheet inside the interface.</summary>
    public sealed class SpriteActor : Image
    {
        public const int Cell = 32, PivotX = 16, PivotY = 28;

        private readonly SpriteSheet sheet;
        private SpriteSheet.Clip clip;
        private float start;
        private int shown = -1;
        private bool restart;
        private Facing? asked;

        public string Clip { get; private set; }
        public int Scale { get; }
        /// <summary>Seconds ahead in its loop, so that neighbours do not move as one.</summary>
        public float Offset { get; set; }

        public SpriteActor(SpriteSheet sheet, int scale)
        {
            this.sheet = sheet;
            Scale = scale;
            scaleMode = ScaleMode.StretchToFill;
            pickingMode = PickingMode.Ignore;
            style.width = sheet.Cell * scale;
            style.height = sheet.Cell * scale;
            style.flexShrink = 0f;
            Play("breathe");
        }

        /// <summary>Puts the feet at that point of the parent.</summary>
        public void Place(float x, float y)
        {
            style.position = Position.Absolute;
            style.left = x - PivotX * Scale;
            style.top = y - PivotY * Scale;
        }

        /// <summary>Feet at that point, drawn at that many panel px per art pixel.</summary>
        public void Stand(float x, float y, float art)
        {
            style.position = Position.Absolute;
            style.width = sheet.Cell * art;
            style.height = sheet.Cell * art;
            style.left = x - PivotX * art;
            style.top = y - PivotY * art;
        }

        /// <summary>
        /// Names of art.md; a clip the sheet does not have yet falls back to one it has. Without a
        /// facing, walking and running are side views and the rest faces down.
        /// </summary>
        public void Play(string name, bool flip = false, Facing? facing = null)
        {
            style.scale = new Scale(new Vector3(flip ? -1f : 1f, 1f, 1f));
            if (name == Clip && facing == asked)
                return;
            Clip = name;
            asked = facing;
            if (!Resolve(name, facing ?? (name == "walk" || name == "run" ? Facing.Side : Facing.Down), out clip))
                clip = sheet.Find("idle", Facing.Down);
            restart = true;
        }

        private bool Resolve(string name, Facing first, out SpriteSheet.Clip found)
        {
            for (string next = name; next != null; next = Fallback(next))
            {
                if (sheet.Has(next, first))
                {
                    found = sheet.Find(next, first);
                    return true;
                }
                if (sheet.Has(next, Facing.Side))
                {
                    found = sheet.Find(next, Facing.Side);
                    return true;
                }
            }
            found = default;
            return false;
        }

        private static string Fallback(string name)
        {
            switch (name)
            {
                case "walk": return "run";
                case "jump":
                case "clap": return "celebrate";
                case "breathe":
                case "talk":
                case "juggle":
                case "sit": return "idle";
                default: return null;
            }
        }

        public void Show(float time, bool still)
        {
            if (restart)
            {
                restart = false;
                start = time;
                shown = -1;
            }
            // reduced motion: only the slow breathing stays
            bool breathing = Clip == "breathe";
            int frame = still && !breathing ? 0 : clip.Frame(time - start + Offset);
            int key = clip.Row * sheet.Columns + frame;
            if (key == shown || image == null)
                return;
            shown = key;
            Art.Crop(this, sheet.Area(clip, frame));
        }

        public void Dress(Texture2D texture)
        {
            image = texture;
            shown = -1;
            // cropped from the first paint on, even before the screen's first Update
            Art.Crop(this, sheet.Area(clip, 0));
        }
    }

    /// <summary>The players a screen shows: one recoloured sheet per kit and look, freed with the screen.</summary>
    public sealed class ActorStage : IDisposable
    {
        private readonly List<SpriteActor> actors = new List<SpriteActor>();
        private readonly SpriteSheet sheet;
        private readonly KitPainter painter;

        public ActorStage()
        {
            var json = Resources.Load<TextAsset>("Sprites/player");
            var texture = Resources.Load<Texture2D>("Sprites/player");
            if (json == null || texture == null || !texture.isReadable)
            {
                Debug.LogError("UaiFoot: Resources/Sprites/player.png and .json must exist and be readable.");
                sheet = new SpriteSheet();
                return;
            }
            sheet = SpriteSheet.Parse(json.text);
            painter = new KitPainter(texture);
        }

        public SpriteSheet Sheet => sheet;
        public KitPainter Painter => painter;

        public SpriteActor Add(VisualElement parent, KitColors colors, int scale = Art.Pixel)
        {
            var actor = new SpriteActor(sheet, scale);
            Dress(actor, colors);
            actors.Add(actor);
            parent.Add(actor);
            return actor;
        }

        public void Dress(SpriteActor actor, KitColors colors)
        {
            if (painter != null)
                actor.Dress(painter.Paint(colors));
        }

        public void Tick(float time, bool still)
        {
            for (int i = 0; i < actors.Count; i++)
                actors[i].Show(time, still);
        }

        public void Dispose()
        {
            actors.Clear();
            painter?.Dispose();
        }

        /// <summary>A player's colours in a kit, with their own skin and hair.</summary>
        public static KitColors Colors(Core.Kit kit, int playerId)
        {
            KitColors colors = KitPainter.Team(kit.Shirt, kit.Shorts, kit.Socks);
            KitPainter.Looks(playerId, ref colors);
            return colors;
        }

        public static KitColors KeeperColors(int side, Core.Kit home, Core.Kit away, int playerId)
        {
            KitColors colors = KitPainter.Keeper(side, KitPainter.Hex(home.Shirt), KitPainter.Hex(away.Shirt));
            KitPainter.Looks(playerId, ref colors);
            return colors;
        }
    }
}
