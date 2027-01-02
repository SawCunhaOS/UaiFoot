using System.Collections.Generic;
using Newtonsoft.Json.Linq;
using UnityEngine;

namespace UaiFoot.Game
{
    /// <summary>Layout of player.png as described by player.json.</summary>
    public sealed class SpriteSheet
    {
        public struct Clip
        {
            public int Row, Count;
            public float Fps;
            public bool Loop;

            public int Frame(float time)
            {
                int frame = (int)(time * Fps);
                return Loop ? frame % Count : Mathf.Min(frame, Count - 1);
            }
        }

        public int Cell { get; private set; } = 32;
        public Vector2 Pivot { get; private set; } = new Vector2(0.5f, 0.125f);
        public int Rows { get; private set; } = 1;
        public int Columns { get; private set; } = 1;

        private readonly Dictionary<string, Clip[]> clips = new Dictionary<string, Clip[]>();

        public static SpriteSheet Parse(string json)
        {
            var sheet = new SpriteSheet();
            JObject root = JObject.Parse(json);
            sheet.Cell = (int)root["cell"];
            sheet.Pivot = new Vector2((float)root["pivotX"] / sheet.Cell, 1f - (float)root["pivotY"] / sheet.Cell);
            foreach (JToken item in (JArray)root["clips"])
            {
                var clip = new Clip
                {
                    Row = (int)item["row"],
                    Count = (int)item["count"],
                    Fps = (float)item["fps"],
                    Loop = (bool)item["loop"],
                };
                string name = (string)item["name"];
                string dir = (string)item["dir"];
                var facing = dir == "down" ? Facing.Down : dir == "up" ? Facing.Up : Facing.Side;
                if (!sheet.clips.TryGetValue(name, out Clip[] byFacing))
                    sheet.clips[name] = byFacing = new Clip[3];
                byFacing[(int)facing] = clip;
                sheet.Rows = Mathf.Max(sheet.Rows, clip.Row + 1);
                sheet.Columns = Mathf.Max(sheet.Columns, clip.Count);
            }
            return sheet;
        }

        /// <summary>Where a frame sits on the sheet, in pixels from its top left corner.</summary>
        public Rect Area(Clip clip, int frame) => new Rect(frame * Cell, clip.Row * Cell, Cell, Cell);

        /// <summary>Every clip the sheet has, by name and facing.</summary>
        public IEnumerable<(string Name, Facing Facing, Clip Clip)> All()
        {
            foreach (KeyValuePair<string, Clip[]> entry in clips)
            {
                for (int i = 0; i < entry.Value.Length; i++)
                {
                    if (entry.Value[i].Count > 0)
                        yield return (entry.Key, (Facing)i, entry.Value[i]);
                }
            }
        }

        public bool Has(string name, Facing facing) =>
            clips.TryGetValue(name, out Clip[] byFacing) && byFacing[(int)facing].Count > 0;

        /// <summary>Falls back to the side view, then to standing still.</summary>
        public Clip Find(string name, Facing facing)
        {
            if (!clips.TryGetValue(name, out Clip[] byFacing) && !clips.TryGetValue("idle", out byFacing))
                return new Clip { Count = 1, Fps = 1f };
            Clip clip = byFacing[(int)facing];
            return clip.Count > 0 ? clip : byFacing[(int)Facing.Side];
        }
    }
}
