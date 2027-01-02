using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;

namespace UaiFoot.Game
{
    /// <summary>Draws what the director stages. Built and destroyed with the match screen.</summary>
    public sealed class MatchView : MonoBehaviour
    {
        private const float PixelsPerUnit = 16f;
        private const float ArtTop = 0f;

        private FriendlyData data;
        private MatchDirector director;
        private Camera pitchCamera;
        private SpriteSheet sheet;
        private KitPainter painter;
        private KitPainter standsPainter;

        private readonly KitColors[] teamKit = new KitColors[2];
        private readonly KitColors[] keeperKit = new KitColors[2];
        private KitColors refereeKit;

        private SpriteRenderer[] bodies;
        private SpriteRenderer[] shadows;
        private SpriteRenderer[] rings;
        // side drawn with a light ring underneath, when its kit melts into the grass; -1 none
        private int ringSide = -1;
        private Texture2D ringTexture;
        private Sprite[][] bodySprites;
        private int[] bodyPlayer;
        private bool[] bodyKeeper;
        private readonly Dictionary<Texture2D, Sprite[]> sprites = new Dictionary<Texture2D, Sprite[]>();
        private readonly List<Sprite> owned = new List<Sprite>();

        private SpriteRenderer ball, ballShadow, card;
        // the stands along the top and the ground around the pitch, all on the same two frames
        private readonly List<SpriteRenderer> stands = new List<SpriteRenderer>();
        private SpriteRenderer[] flags;
        private Sprite[] ballFrames, cardFrames, flagFrames, standFrames;
        private Vector2 focus = new Vector2(PitchSpec.MidX, PitchSpec.MidY);
        private float time;
        private readonly List<string> missing = new List<string>();

        public bool WholePitch;
        /// <summary>Reduced motion: the crowd and the flags stand still.</summary>
        public bool Still;
        /// <summary>Screen area left free by the HUD, as a camera viewport rect.</summary>
        public Rect Viewport = new Rect(0f, 0f, 1f, 1f);

        public static MatchView Create(FriendlyData data, MatchSession session, int homeClubId, int awayClubId)
        {
            var view = new GameObject("MatchView").AddComponent<MatchView>();
            view.Build(data, session, homeClubId, awayClubId);
            return view;
        }

        private static Vector3 World(Vector2 p, float lift = 0f) =>
            new Vector3((p.x - PitchSpec.Width / 2f) / PixelsPerUnit, (PitchSpec.Height / 2f - p.y + lift) / PixelsPerUnit, 0f);

        private void Build(FriendlyData source, MatchSession session, int homeClubId, int awayClubId)
        {
            data = source;
            director = session.Director;

            Club home = data.GetClub(homeClubId), away = data.GetClub(awayClubId);
            // the interface picks the kits that read best; the same pair everywhere on screen
            KitChoice.Picked picked = KitChoice.Pick(home.Kits, away.Kits);
            ringSide = picked.Ring;
            Kit homeKit = home.Kits[picked.Home], awayKit = away.Kits[picked.Away];
            teamKit[0] = KitPainter.Team(homeKit.Shirt, homeKit.Shorts, homeKit.Socks);
            teamKit[1] = KitPainter.Team(awayKit.Shirt, awayKit.Shorts, awayKit.Socks);
            for (int side = 0; side < 2; side++)
                keeperKit[side] = KitPainter.Keeper(side, teamKit[0].Shirt, teamKit[1].Shirt);
            refereeKit = KitPainter.Referee(teamKit[0].Shirt, teamKit[1].Shirt);

            var json = Resources.Load<TextAsset>("Sprites/player");
            if (json == null)
                missing.Add("player.json");
            sheet = json != null ? SpriteSheet.Parse(json.text) : new SpriteSheet();
            painter = new KitPainter(Load("player"));

            var cameraObject = new GameObject("PitchCamera");
            cameraObject.transform.SetParent(transform, false);
            pitchCamera = cameraObject.AddComponent<Camera>();
            pitchCamera.orthographic = true;
            pitchCamera.depth = 1f;
            pitchCamera.clearFlags = CameraClearFlags.SolidColor;
            pitchCamera.backgroundColor = new Color32(22, 44, 32, 255);
            pitchCamera.transform.position = new Vector3(0f, 0f, -10f);

            Place(Renderer("pitch", Own(Whole(Load("pitch"), new Vector2(0f, 1f))), -200), 0f, 0f);

            BuildStands(Load("stands"), teamKit[0]);

            // positions from the sprite contract, in pitch pixels from the top left
            Place(Renderer("goal left", Own(Whole(Load("goal_left"), new Vector2(0f, 1f))), -100), 18f, 254f);
            Place(Renderer("goal right", Own(Whole(Load("goal_right"), new Vector2(0f, 1f))), -100), 910f, 254f);

            flagFrames = Strip(Load("flag"), 2, new Vector2(0f, 1f));
            flags = new SpriteRenderer[4];
            for (int i = 0; i < 4; i++)
            {
                var corner = new Vector2(i % 2 == 0 ? 49f : 911f, i < 2 ? 61f : 551f);
                flags[i] = Renderer("flag", flagFrames[0], Order(corner.y));
                Place(flags[i], corner.x - 1f, corner.y - 15f);
            }

            ballFrames = Strip(Load("ball"), 4, new Vector2(0.5f, 0.25f));
            ball = Renderer("ball", ballFrames[0], 0);
            ballShadow = Renderer("ball shadow", Own(Whole(Load("ball_shadow"), new Vector2(0.5f, 0.5f))), -50);
            cardFrames = Strip(Load("cards"), 2, new Vector2(0.5f, 0f));
            card = Renderer("card", cardFrames[0], 5000);
            card.enabled = false;

            Sprite shadow = Own(Whole(Load("shadow"), new Vector2(0.5f, 0.5f)));
            int count = director.Actors.Count;
            bodies = new SpriteRenderer[count];
            shadows = new SpriteRenderer[count];
            rings = new SpriteRenderer[count];
            Sprite ring = Own(Whole(Ring(), new Vector2(0.5f, 0.5f)));
            bodySprites = new Sprite[count][];
            bodyPlayer = new int[count];
            bodyKeeper = new bool[count];
            for (int i = 0; i < count; i++)
            {
                shadows[i] = Renderer("shadow", shadow, -60);
                rings[i] = Renderer("ring", ring, -55);
                bodies[i] = Renderer("actor", null, 0);
                bodyPlayer[i] = int.MinValue;
            }

            if (missing.Count > 0)
                Debug.LogError("UaiFoot: missing sprite files in Resources/Sprites: " + string.Join(", ", missing));
        }

        // a thin light ellipse, drawn here rather than kept as a file
        private Texture2D Ring()
        {
            const int width = 18, height = 9;
            ringTexture = new Texture2D(width, height, TextureFormat.RGBA32, false) { filterMode = FilterMode.Point };
            var pixels = new Color32[width * height];
            for (int y = 0; y < height; y++)
            {
                for (int x = 0; x < width; x++)
                {
                    float dx = (x + 0.5f) / width * 2f - 1f, dy = (y + 0.5f) / height * 2f - 1f;
                    float d = dx * dx + dy * dy;
                    if (d <= 1f && d > 0.5f)
                        pixels[y * width + x] = new Color32(247, 238, 200, 230);
                }
            }
            ringTexture.SetPixels32(pixels);
            ringTexture.Apply(false, true);
            return ringTexture;
        }

        private Texture2D Load(string name)
        {
            var texture = Resources.Load<Texture2D>("Sprites/" + name);
            if (texture != null && texture.isReadable)
                return texture;
            missing.Add(texture == null ? name + ".png" : name + ".png (not readable: run UaiFoot/Setup Project)");
            return Texture2D.whiteTexture;
        }

        // top left corner of the sprite at that pitch pixel
        private static void Place(SpriteRenderer renderer, float x, float y) =>
            renderer.transform.position = World(new Vector2(x, y));

        private Sprite Own(Sprite sprite)
        {
            owned.Add(sprite);
            return sprite;
        }

        private static Sprite Whole(Texture2D texture, Vector2 pivot) =>
            Sprite.Create(texture, new Rect(0, 0, texture.width, texture.height), pivot, PixelsPerUnit, 0, SpriteMeshType.FullRect);

        private Sprite[] Strip(Texture2D texture, int frames, Vector2 pivot)
        {
            var result = new Sprite[frames];
            int width = Mathf.Max(1, texture.width / frames);
            for (int i = 0; i < frames; i++)
                result[i] = Own(Sprite.Create(texture, new Rect(Mathf.Min(i * width, texture.width - width), 0, width, texture.height), pivot, PixelsPerUnit, 0, SpriteMeshType.FullRect));
            return result;
        }

        private SpriteRenderer Renderer(string label, Sprite sprite, int order)
        {
            var item = new GameObject(label);
            item.transform.SetParent(transform, false);
            var renderer = item.AddComponent<SpriteRenderer>();
            renderer.sprite = sprite;
            renderer.sortingOrder = order;
            return renderer;
        }

        // Two animation frames stacked in the file, first one on top; the crowd wears the home colours.
        private void BuildStands(Texture2D texture, KitColors home)
        {
            var crowd = home;
            KitPainter.Looks(3, ref crowd);
            if (texture != Texture2D.whiteTexture)
            {
                standsPainter = new KitPainter(texture);
                texture = standsPainter.Paint(crowd);
            }
            int half = Mathf.Max(1, texture.height / 2);
            standFrames = new Sprite[2];
            for (int i = 0; i < 2; i++)
                standFrames[i] = Own(Sprite.Create(texture, new Rect(0, texture.height - (i + 1) * half, texture.width, half), new Vector2(0f, 1f), PixelsPerUnit, 0, SpriteMeshType.FullRect));
            AddStand(0f, 0f, -150);
            BuildSurroundings();
        }

        private void AddStand(float x, float y, int order)
        {
            SpriteRenderer stand = Renderer("stands", standFrames[0], order);
            Place(stand, x, y);
            stands.Add(stand);
        }

        // What the whole-pitch view shows around the field: a grass apron, the running track and
        // tiers of the crowd on every side. The follow camera never leaves the pitch art.
        private void BuildSurroundings()
        {
            const float Row = 56f, Tile = PitchSpec.Width;
            const float Apron = 40f, Track = 32f;
            for (int row = -4; row <= 16; row++)
            {
                for (int column = -1; column <= 1; column++)
                    AddStand(column * Tile, row * Row, -320);
            }
            // rectangles in pitch px; each one sits on the one before it
            var white = Own(Sprite.Create(Texture2D.whiteTexture, new Rect(0, 0, 1, 1), new Vector2(0f, 1f), 1f));
            void Fill(float x, float y, float width, float height, Color32 color, int order)
            {
                SpriteRenderer area = Renderer("surround", white, order);
                area.color = color;
                Place(area, x, y);
                area.transform.localScale = new Vector3(width / PixelsPerUnit, height / PixelsPerUnit, 1f);
            }
            float edge = Apron + Track;
            Fill(-edge, Row, PitchSpec.Width + 2f * edge, PitchSpec.Height - Row + edge, new Color32(156, 88, 62, 255), -300);
            // the lane line of the track
            Fill(-Apron - 18f, Row, PitchSpec.Width + 2f * (Apron + 18f), PitchSpec.Height - Row + Apron + 18f, new Color32(235, 217, 153, 255), -290);
            Fill(-Apron - 16f, Row, PitchSpec.Width + 2f * (Apron + 16f), PitchSpec.Height - Row + Apron + 16f, new Color32(156, 88, 62, 255), -280);
            // the green of the pitch art's own margin
            Fill(-Apron, Row, PitchSpec.Width + 2f * Apron, PitchSpec.Height - Row + Apron, new Color32(45, 106, 56, 255), -270);
        }

        private static int Order(float y) => (int)(y * 2f);

        private Texture2D TextureOf(Actor actor)
        {
            KitColors colors = refereeKit;
            if (actor.Side != Actor.Referee)
            {
                colors = actor.Keeper ? keeperKit[actor.Side] : teamKit[actor.Side];
                KitPainter.Looks(actor.PlayerId, ref colors);
            }
            return painter.Paint(colors);
        }

        // The cells of a painted sheet are sliced as they are first shown.
        private Sprite[] SpritesFor(Actor actor)
        {
            Texture2D texture = TextureOf(actor);
            if (!sprites.TryGetValue(texture, out Sprite[] cells))
                sprites[texture] = cells = new Sprite[sheet.Rows * sheet.Columns];
            return cells;
        }

        private Sprite Cell(int index, Actor actor, SpriteSheet.Clip clip)
        {
            Sprite[] cells = bodySprites[index];
            int column = clip.Frame(actor.ClipTime);
            int slot = clip.Row * sheet.Columns + column;
            if (cells[slot] == null)
            {
                Texture2D texture = TextureOf(actor);
                var rect = new Rect(column * sheet.Cell, texture.height - (clip.Row + 1) * sheet.Cell, sheet.Cell, sheet.Cell);
                bool inside = rect.xMax <= texture.width && rect.yMin >= 0f;
                if (!inside)
                    rect = new Rect(0, 0, Mathf.Min(sheet.Cell, texture.width), Mathf.Min(sheet.Cell, texture.height));
                cells[slot] = Own(Sprite.Create(texture, rect, sheet.Pivot, PixelsPerUnit, 0, SpriteMeshType.FullRect));
            }
            return cells[slot];
        }

        private void LateUpdate()
        {
            if (director == null)
                return;
            float dt = Time.unscaledDeltaTime;
            time += dt;

            IReadOnlyList<Actor> actors = director.Actors;
            for (int i = 0; i < actors.Count; i++)
            {
                Actor actor = actors[i];
                bool visible = actor.Visible;
                bodies[i].enabled = visible;
                shadows[i].enabled = visible;
                // the referee's side is -1, which is also "no ring"
                rings[i].enabled = visible && ringSide >= 0 && actor.Side == ringSide && !actor.Keeper;
                if (!visible)
                    continue;
                // The painted sheet only changes when someone else takes the slot.
                if (bodyPlayer[i] != actor.PlayerId || bodyKeeper[i] != actor.Keeper)
                {
                    bodyPlayer[i] = actor.PlayerId;
                    bodyKeeper[i] = actor.Keeper;
                    bodySprites[i] = SpritesFor(actor);
                }
                Facing facing = sheet.Has(actor.Clip, actor.Facing) ? actor.Facing : Facing.Side;
                bodies[i].sprite = Cell(i, actor, sheet.Find(actor.Clip, facing));
                bodies[i].flipX = facing == Facing.Side && actor.FlipX;
                bodies[i].sortingOrder = Order(actor.Pos.y);
                Vector3 position = World(actor.Pos);
                bodies[i].transform.position = position;
                shadows[i].transform.position = position;
                rings[i].transform.position = position;
            }

            Ball state = director.Ball;
            ball.sprite = ballFrames[(int)state.Spin % ballFrames.Length];
            ball.transform.position = World(state.Pos, state.Height);
            ball.sortingOrder = Order(state.Pos.y) + 1;
            ballShadow.transform.position = World(state.Pos);
            ball.enabled = ballShadow.enabled = !state.Hidden;

            card.enabled = director.Card > 0;
            if (card.enabled)
            {
                card.sprite = cardFrames[director.Card - 1];
                card.transform.position = World(actors[MatchDirector.RefereeIndex].Pos, 30f);
            }

            int frame = Still ? 0 : (int)(time * 2.2f) % 2;
            for (int i = 0; i < stands.Count; i++)
                stands[i].sprite = standFrames[frame];
            for (int i = 0; i < flags.Length; i++)
                flags[i].sprite = flagFrames[frame];

            MoveCamera(state.Pos, dt);
        }

        private void MoveCamera(Vector2 ballPosition, float dt)
        {
            pitchCamera.rect = Viewport;
            float width = Mathf.Max(1f, Screen.width * Viewport.width);
            float height = Mathf.Max(1f, Screen.height * Viewport.height);
            float artHeight = PitchSpec.Height - ArtTop;

            // Screen pixels per art pixel: a whole number keeps the pixel art crisp.
            float scale = WholePitch
                ? WholeScale(width, height, artHeight)
                : Mathf.Max(Mathf.Max(2f, Mathf.Round(height / 320f)), Mathf.Ceil(Mathf.Max(width / PitchSpec.Width, height / artHeight)));
            float halfWidth = width / scale / 2f, halfHeight = height / scale / 2f;

            focus = Vector2.Lerp(focus, ballPosition, 1f - Mathf.Exp(-3f * dt));
            Vector2 center = WholePitch ? new Vector2(PitchSpec.MidX, PitchSpec.MidY) : focus;
            center.x = Inside(center.x, halfWidth, 0f, PitchSpec.Width);
            center.y = Inside(center.y, halfHeight, ArtTop, PitchSpec.Height);

            pitchCamera.orthographicSize = halfHeight / PixelsPerUnit;
            // snapped to screen pixels, so the art does not shimmer while the camera glides
            center.x = Mathf.Round(center.x * scale) / scale;
            center.y = Mathf.Round(center.y * scale) / scale;
            pitchCamera.transform.position = World(center) + new Vector3(0f, 0f, -10f);
        }

        // The largest whole scale that fits. The pitch lines fit in 864x504, so the margin around
        // them can be cut to keep 1x; only a smaller area than that shrinks the art.
        private static float WholeScale(float width, float height, float artHeight)
        {
            float fit = Mathf.Min(width / PitchSpec.Width, height / artHeight);
            if (fit >= 1f)
                return Mathf.Floor(fit);
            return width >= PitchSpec.Right - PitchSpec.Left && height >= PitchSpec.Bottom - PitchSpec.Top ? 1f : fit;
        }

        private static float Inside(float value, float half, float min, float max) =>
            max - min <= half * 2f ? (min + max) / 2f : Mathf.Clamp(value, min + half, max - half);

        private void OnDestroy()
        {
            foreach (Sprite sprite in owned)
                Destroy(sprite);
            owned.Clear();
            if (ringTexture != null)
                Destroy(ringTexture);
            painter?.Dispose();
            standsPainter?.Dispose();
        }
    }
}
