using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;
using Position = UaiFoot.Core.Position;

namespace UaiFoot.Game
{
    /// <summary>
    /// The penalty seen from behind the kicker, over the whole screen. It only shows what the engine
    /// decided; every picture is a function of the time, so a key can jump to any moment.
    /// </summary>
    public sealed class PenaltyScene : IDisposable
    {
        private const float Bar = 24f, Hush = 0.35f, RunTime = 2f;
        private const int MarkScale = 3, StageHeight = 270 * Art.Pixel;
        // the frame of the dives where the gloves are furthest out: it meets the ball
        private const int Reach = 3;
        private const float FlashTime = 0.08f, FillStep = 0.08f;

        // shared by every scene on screen, one after the other
        private static readonly FlashLimit Flashes = new FlashLimit();

        private readonly App app;
        private readonly Club[] clubs;
        private readonly Kit[] kits;
        private readonly Func<int, string> playerName;
        private readonly int userSide;

        private readonly VisualElement stageBox, runners, barTop, barBottom, flash, board, caption;
        private readonly Label word, who, note;
        private readonly Button skipButton;
        private readonly Image[][] marks = new Image[2][];
        private readonly Label[] totals = new Label[2];
        private readonly PenaltySprite goal, net, referee, keeper, shadow, ball, kicker, dust;

        private readonly Dictionary<string, Texture2D> textures = new Dictionary<string, Texture2D>();
        private readonly Dictionary<string, KitPainter> painters = new Dictionary<string, KitPainter>();
        private ActorStage actors;
        private readonly List<(SpriteActor Actor, Vector2 From, Vector2 To, bool Runs)> party =
            new List<(SpriteActor, Vector2, Vector2, bool)>();

        private PenaltyChoreography plan;
        private PenaltyLayout layout;
        private PenaltyTimeline times;
        private IReadOnlyList<MatchEvent> events;
        private IReadOnlyList<int> keeperIds;
        private int winner = -1;
        // marks already on the board when the rest was skipped; -1 when every kick was watched
        private int filled = -1;
        private float time, clock;
        private bool frozen, whistled, struck, flashAsked, flashing, night;

        /// <summary>Set by a screen that can take the rest of the shootout at once: it shows the button.</summary>
        public Action SkipAll;

        public VisualElement Root { get; }
        /// <summary>The kick on screen; null while the winners celebrate.</summary>
        public PenaltyCall Call { get; private set; }
        public bool Done => times != null && time >= times.End;
        public bool WinnerShowing => winner >= 0;
        /// <summary>A kick of the series is on screen.</summary>
        public bool InShootout => Call != null && Call.Shootout;
        /// <summary>Shootout kicks whose mark the board shows by now.</summary>
        public int KicksShown => Call == null ? int.MaxValue : time >= times.Word ? Call.Kick : Call.Kick - 1;

        /// <summary>The same for every kick of a match: it picks the corners, the dives and the time of day.</summary>
        public static ulong MatchSeed(App app, Club[] clubs) => app.Choice.CareerMatch == null
            ? app.Choice.Seed
            : ((ulong)app.Career.State.Date << 32) | (uint)(clubs[0].Id * 1000 + clubs[1].Id);

        public PenaltyScene(App app, Club[] clubs, Kit[] kits, Func<int, string> playerName, int userSide)
        {
            this.app = app;
            this.clubs = clubs;
            this.kits = kits;
            this.playerName = playerName;
            this.userSide = userSide;

            var asset = Resources.Load<VisualTreeAsset>("UI/Penalty");
            Root = asset != null ? asset.Instantiate() : new VisualElement();
            if (asset == null)
                Debug.LogError("UaiFoot: missing layout Resources/UI/Penalty");
            Root.style.position = UnityEngine.UIElements.Position.Absolute;
            Root.style.left = Root.style.top = Root.style.right = Root.style.bottom = 0f;
            var sheet = Resources.Load<StyleSheet>("UI/Penalty");
            if (sheet != null)
                Root.styleSheets.Add(sheet);
            PixelType.WatchAll(Root);

            stageBox = Root.Q<VisualElement>("stage") ?? Root;
            goal = new PenaltySprite(stageBox);
            net = new PenaltySprite(stageBox);
            referee = new PenaltySprite(stageBox);
            keeper = new PenaltySprite(stageBox);
            runners = new VisualElement { pickingMode = PickingMode.Ignore };
            stageBox.Add(runners);
            shadow = new PenaltySprite(stageBox);
            ball = new PenaltySprite(stageBox);
            kicker = new PenaltySprite(stageBox);
            dust = new PenaltySprite(stageBox);

            barTop = Root.Q<VisualElement>("bar-top");
            barBottom = Root.Q<VisualElement>("bar-bottom");
            flash = Root.Q<VisualElement>("flash");
            board = Root.Q<VisualElement>("board");
            caption = Root.Q<VisualElement>("caption");
            word = Root.Q<Label>("word");
            who = Root.Q<Label>("who");
            note = Root.Q<Label>("board-note");
            skipButton = Root.Q<Button>("pk-skip");
            skipButton.clicked += () =>
            {
                app.Play("clique");
                SkipAll?.Invoke();
            };
            for (int side = 0; side < 2; side++)
            {
                Label name = Root.Q<Label>("board-name-" + side);
                name.text = clubs[side].Name;
                Ui.Plate(name, clubs[side]);
                totals[side] = Root.Q<Label>("board-score-" + side);
                VisualElement row = Root.Q<VisualElement>("board-marks-" + side);
                marks[side] = new Image[ShootoutBoard.Slots];
                for (int i = 0; i < ShootoutBoard.Slots; i++)
                {
                    var mark = new Image { scaleMode = ScaleMode.StretchToFill };
                    mark.AddToClassList("pk-mark");
                    mark.style.width = mark.style.height = 16 * MarkScale;
                    marks[side][i] = mark;
                    row.Add(mark);
                }
            }
        }

        /// <summary>Starts the staging of one kick.</summary>
        public void Play(PenaltyCall call, uint seed, IReadOnlyList<MatchEvent> matchEvents, bool full, bool still,
            bool underLamps)
        {
            Call = call;
            events = matchEvents;
            winner = -1;
            filled = -1;
            ClearParty();
            plan = PenaltyChoreography.For(call.Outcome, seed);
            night = underLamps;
            layout = PenaltyLayout.Parse(PenaltyArt.Find(Scenery)?.Layout);
            times = PenaltyTimeline.For(full, still);
            Start();
            word.text = plan.Word;
            who.text = app.Data.GetPlayer(call.TakerId).ShirtNumber + " " + playerName(call.TakerId)
                + " · " + clubs[call.Side].Name;
            board.EnableInClassList("hidden", !call.Shootout);
            Render();
        }

        /// <summary>The winners run to their goalkeeper and the others sit down.</summary>
        /// <param name="marksShown">After a skip, the board fills quickly from here.</param>
        public void PlayWinner(int side, IReadOnlyList<MatchEvent> matchEvents, IReadOnlyList<PitchPlayer> winners,
            IReadOnlyList<PitchPlayer> losers, int[] score, bool full, bool still, int marksShown = -1)
        {
            Call = null;
            events = matchEvents;
            filled = marksShown;
            night = true;
            layout = layout ?? PenaltyLayout.Parse(PenaltyArt.Find(Scenery)?.Layout);
            winner = side;
            ClearParty();
            times = new PenaltyTimeline { Word = still ? 0f : 0.8f, End = full ? 5f : 3f, Full = full, Still = still };
            Start();

            actors = actors ?? new ActorStage();
            var keepers = new List<int>();
            int n = 0;
            foreach (PitchPlayer player in winners)
            {
                if (player.Position == Position.Gol)
                {
                    keepers.Add(player.PlayerId);
                    continue;
                }
                // from the halfway line to a huddle around the keeper
                var from = new Vector2(96f + n * 32f, 292f + n % 2 * 8f);
                var to = new Vector2(186f + n * 12f, 172f + n % 3 * 7f);
                party.Add((actors.Add(runners, ActorStage.Colors(kits[side], player.PlayerId)), from, to, true));
                n++;
            }
            keeperIds = keepers;
            n = 0;
            foreach (PitchPlayer player in losers)
            {
                var seat = new Vector2(n < 5 ? 54f + n * 26f : 322f + (n - 5) * 26f, 238f + n % 2 * 10f);
                party.Add((actors.Add(runners, ActorStage.Colors(kits[1 - side], player.PlayerId)), seat, seat, false));
                n++;
            }

            word.text = userSide >= 0 && side != userSide ? "NÃO DEU" : "VITÓRIA!";
            who.text = $"{clubs[side].Name} vence nos pênaltis: {score[side]} x {score[1 - side]}";
            board.RemoveFromClassList("hidden");
            Render();
        }

        private void Start()
        {
            time = 0f;
            frozen = whistled = struck = flashAsked = flashing = false;
            AudioListener.volume = 1f;
        }

        public void Tick(float dt)
        {
            if (times == null)
                return;
            clock += dt;
            if (!frozen)
                time += dt;
            Render();
        }

        /// <summary>A key or a click: first the result, then out.</summary>
        public void Complete()
        {
            if (times == null)
                return;
            // a whistle after the jump would sound over the result
            whistled = true;
            time = times.Skip(time);
            Render();
        }

        /// <summary>Holds the scene at a moment, for the screen tour.</summary>
        public void Freeze(float at)
        {
            frozen = true;
            whistled = struck = true;
            time = at;
            Render();
        }

        public PenaltyTimeline Times => times;

        private void Render()
        {
            if (winner >= 0)
                RenderWinner();
            else
                RenderKick();
            RenderBoard();
            skipButton.EnableInClassList("hidden", SkipAll == null || !InShootout);
            caption.EnableInClassList("hidden", time < times.Word);
        }

        private void RenderKick()
        {
            bool still = times.Still;
            float t = time;
            int defending = 1 - Call.Side;

            Shake(t, still);
            Letterbox(t);
            Background();

            bool scored = plan.Result == PenaltyResult.Goal;
            if (scored && !still && t >= times.Impact && t < times.Impact + 0.5f)
            {
                string side = plan.Side < 0 ? "left" : plan.Side > 0 ? "right" : "centre";
                string name = "penalty/net-shake-" + side + (night ? "" : "-day");
                PenaltyArt.Piece strip = PenaltyArt.Find(name);
                Show(net, name, (int)((t - times.Impact) * 12f), strip?.On ?? Vector2.zero, HomeColors());
            }
            else
            {
                net.Hide();
            }

            // on a narrow panel the referee steps in from the cut edge
            float width = Root.resolvedStyle.width;
            Vector2 official = layout.Referee;
            PenaltyArt.Piece whistle = PenaltyArt.Find("penalty/referee-whistle");
            if (width > 0f && whistle != null)
                official.x = Mathf.Min(official.x, 240f + width / (2f * Art.Pixel) - (whistle.Width - whistle.Pivot.x));
            float blow = t - times.Whistle;
            Show(referee, "penalty/referee-whistle", !still && blow >= 0f && blow < 0.6f ? (int)(blow * 10f) : 0,
                official, HomeColors());

            DrawKeeper(t, KeeperColors(defending, Call.KeeperId));
            DrawBall(t);
            DrawKicker(t, ActorStage.Colors(kits[Call.Side], Call.TakerId));

            float landed = times.Placed - 0.25f;
            float puff = t >= times.Launch ? t - times.Launch : t - landed;
            if (!still && puff >= 0f && puff < 0.42f)
                Show(dust, "penalty/dust", (int)(puff * 14f), layout.Spot + new Vector2(0f, 10f), HomeColors());
            else
                dust.Hide();

            Sounds(t, scored);
        }

        private void DrawKeeper(float t, KitColors colors)
        {
            bool still = times.Still;
            string leap = "penalty/" + plan.KeeperClip;
            float from = times.Impact - Reach / (PenaltyArt.Find(leap)?.Fps ?? 12f) + (plan.Late ? 0.2f : 0f);
            float reaction = times.Word + (times.Full ? 0.6f : 0.4f);
            string name;
            int frame;
            if (plan.Result == PenaltyResult.Saved && plan.Side == 0 && t >= times.Impact)
            {
                name = "penalty/keeper-save-hold";
                frame = Loop(name, still ? 0f : t);
            }
            else if (!still && t >= reaction)
            {
                bool beaten = plan.Result == PenaltyResult.Goal;
                name = beaten ? "penalty/keeper-beaten" : "penalty/keeper-celebrate";
                frame = beaten ? Once(name, t - reaction) : Loop(name, t);
            }
            else if (t >= (still ? times.Impact : from))
            {
                name = leap;
                frame = still ? Reach : Once(name, t - from);
            }
            else
            {
                name = "penalty/keeper-idle";
                frame = Loop(name, still ? 0f : t);
            }
            Show(keeper, name, frame, layout.Keeper, colors);
        }

        private void DrawBall(float t)
        {
            PenaltyBall at = PenaltyBall.At(plan, layout, times, t);
            if (!at.Visible)
            {
                ball.Hide();
                shadow.Hide();
                return;
            }
            Show(shadow, "penalty/ball-shadow", 0, new Vector2(at.Position.x, at.Ground), HomeColors());
            Show(ball, "penalty/ball-" + at.Size, at.InFlight ? (int)(t * 16f) % 8 : 0, at.Position, HomeColors());
        }

        private void DrawKicker(float t, KitColors colors)
        {
            bool still = times.Still;
            Vector2 at = layout.KickerStrike;
            string name;
            int frame;
            // the foot meets the ball half way through the strike
            float strike = (times.Launch - times.Strike) * 2f;
            if (t < (still ? times.Impact : times.RunUp))
            {
                at = layout.KickerWait;
                name = "penalty/kicker-wait";
                frame = Loop(name, still ? 0f : t);
            }
            else if (!still && t < times.Strike)
            {
                float k = (t - times.RunUp) / (times.Strike - times.RunUp);
                at = Vector2.Lerp(layout.KickerWait, layout.KickerStrike, k);
                name = "penalty/kicker-run-up";
                frame = (int)(k * (PenaltyArt.Find(name)?.Count ?? 1));
            }
            else if (!still && t < times.Strike + strike)
            {
                name = "penalty/kicker-strike";
                frame = (int)((t - times.Strike) / strike * (PenaltyArt.Find(name)?.Count ?? 1));
            }
            else if (t < times.Word)
            {
                // steps aside with the follow through, out of the keeper's way before the ball arrives
                float after = times.Strike + strike;
                at = Vector2.Lerp(layout.KickerStrike, layout.KickerReact,
                    still ? 1f : Mathf.Clamp01((t - after) / (times.Impact - after)));
                name = "penalty/kicker-follow";
                frame = Once(name, t - times.Strike - strike);
            }
            else
            {
                bool scored = plan.Result == PenaltyResult.Goal;
                at = layout.KickerReact;
                name = scored ? "penalty/kicker-celebrate-back" : "penalty/kicker-hands-on-head";
                frame = still ? (PenaltyArt.Find(name)?.Count ?? 1) - 1
                    : scored ? Loop(name, t) : Once(name, t - times.Word);
            }
            Show(kicker, name, frame, at, colors);
        }

        private void RenderWinner()
        {
            bool still = times.Still;
            Shake(time, true);
            Letterbox(time);
            Background();
            net.Hide();
            referee.Hide();
            ball.Hide();
            shadow.Hide();
            kicker.Hide();
            dust.Hide();
            int keeperId = keeperIds.Count > 0 ? keeperIds[0] : -1;
            Show(keeper, "penalty/keeper-celebrate", Loop("penalty/keeper-celebrate", still ? 0f : time), layout.Keeper,
                KeeperColors(winner, keeperId));

            float k = still ? 1f : Mathf.Clamp01(time / RunTime);
            foreach ((SpriteActor actor, Vector2 from, Vector2 to, bool runs) in party)
            {
                Vector2 at = Vector2.Lerp(from, to, k);
                // smaller once they are up by the goal; both sizes stay on the art grid
                float scale = !runs || k < 0.5f ? 2 * Art.Pixel : Art.Pixel;
                actor.Play(!runs ? "sit" : k < 1f ? "run" : "jump", false,
                    runs && k < 1f ? Facing.Up : (Facing?)null);
                actor.Stand(Motion.Snap(at.x * Art.Pixel), Motion.Snap(at.y * Art.Pixel), scale);
            }
            actors?.Tick(clock, still);
            if (!struck)
            {
                struck = true;
                app.CrowdSwell(1f);
            }
        }

        private void Shake(float t, bool still)
        {
            Vector2 offset = Vector2.zero;
            bool hit = !still && t >= times.Impact;
            if (hit && plan != null && t < times.Impact + 0.3f && plan.Result != PenaltyResult.Wide
                && plan.Result != PenaltyResult.Over)
            {
                // dies away over the 0.3 s
                float strength = (plan.Result == PenaltyResult.Saved ? 8f : 12f) * (1f - (t - times.Impact) / 0.3f);
                int step = (int)((t - times.Impact) * 30f);
                offset = new Vector2(step % 2 == 0 ? strength : -strength, (step % 3 - 1) * 4f);
            }
            // a panel shorter than the picture cuts more of the sky than of the kicker's boots
            float height = Root.resolvedStyle.height;
            float lift = height > 0f && height < StageHeight ? (StageHeight - height) / 6f : 0f;
            Fx.Move(stageBox, offset.x, offset.y - lift);
            // the impact frame
            bool instant = hit && plan != null && t < times.Impact + FlashTime;
            if (instant && !flashAsked)
            {
                flashAsked = true;
                flashing = Flashes.Allow(Time.unscaledTime);
            }
            flash.style.opacity = instant && flashing ? 0.5f : 0f;
        }

        private void Letterbox(float t)
        {
            float height = Root.resolvedStyle.height;
            float half = height > 0f ? height / 2f : 450f;
            // only the first kick of a series opens from a closed curtain
            bool curtain = !times.Still && t < times.Cut && (Call == null || !Call.Shootout || Call.Kick <= 1);
            float size = curtain ? Motion.Snap(Mathf.Lerp(half, Bar, t / times.Cut)) : Bar;
            barTop.style.height = barBottom.style.height = size;
        }

        private string Scenery => night ? "penalty/goal" : "penalty/goal-day";

        private void Background() => Show(goal, Scenery, 0, Vector2.zero, HomeColors());

        private KitColors KeeperColors(int side, int playerId) => PenaltyKeeper.Dress(
            ActorStage.KeeperColors(side, kits[0], kits[1], playerId), KitPainter.Hex(kits[0].Shirt),
            KitPainter.Hex(kits[1].Shirt));

        private KitColors HomeColors() => ActorStage.Colors(kits[0], 0);

        private void Sounds(float t, bool scored)
        {
            bool hush = !times.Still && t >= times.Placed && t < times.Whistle;
            AudioListener.volume = hush ? Hush : 1f;
            if (!whistled && t >= times.Whistle)
            {
                whistled = true;
                app.Play("apito");
            }
            if (!struck && t >= times.Impact)
            {
                struck = true;
                app.CrowdSwell(1f);
                if (scored)
                    app.Play(userSide >= 0 && Call.Side != userSide ? "gol-adversario" : "gol");
            }
        }

        private void RenderBoard()
        {
            if (board.ClassListContains("hidden"))
                return;
            int kicks = Call != null || filled < 0 || times.Still ? KicksShown : filled + (int)(time / FillStep);
            ShootoutBoard shown = ShootoutBoard.After(events, clubs[0].Id, kicks);
            for (int side = 0; side < 2; side++)
            {
                totals[side].text = shown.Score[side].ToString();
                for (int i = 0; i < ShootoutBoard.Slots; i++)
                {
                    int mark = shown.Marks[side][i];
                    marks[side][i].image = Texture(mark == ShootoutBoard.Scored ? "penalty/mark-scored"
                        : mark == ShootoutBoard.Missed ? "penalty/mark-missed" : "penalty/mark-pending", HomeColors());
                }
            }
            note.EnableInClassList("hidden", !shown.SuddenDeath);
        }

        private int Loop(string name, float t)
        {
            PenaltyArt.Piece piece = PenaltyArt.Find(name);
            return piece == null ? 0 : (int)(t * piece.Fps) % piece.Count;
        }

        private int Once(string name, float t)
        {
            PenaltyArt.Piece piece = PenaltyArt.Find(name);
            return piece == null ? 0 : Mathf.Clamp((int)(t * piece.Fps), 0, piece.Count - 1);
        }

        private void Show(PenaltySprite sprite, string name, int frame, Vector2 at, KitColors colors) =>
            sprite.Show(PenaltyArt.Find(name), Texture(name, colors), frame, at);

        // the pieces drawn in key colours are painted with the kit of whoever they show
        private Texture2D Texture(string name, KitColors colors)
        {
            if (!textures.TryGetValue(name, out Texture2D texture))
                textures[name] = texture = PenaltyArt.Texture(name);
            if (texture == null || !(PenaltyArt.Find(name)?.Keyed ?? false) || !texture.isReadable)
                return texture;
            if (!painters.TryGetValue(name, out KitPainter painter))
                painters[name] = painter = new KitPainter(texture);
            return painter.Paint(colors);
        }

        private void ClearParty()
        {
            party.Clear();
            runners.Clear();
        }

        /// <summary>Half size, 2 panel px to the art pixel, for a window; whose kick it is goes in its title.</summary>
        public void ShowSmall()
        {
            Root.style.right = Root.style.bottom = StyleKeyword.Auto;
            Root.style.width = 480 * Art.Pixel;
            Root.style.height = StageHeight;
            Root.style.transformOrigin = new TransformOrigin(0f, 0f);
            Root.style.scale = new Scale(new Vector2(0.5f, 0.5f));
            Root.AddToClassList("pk-small");
        }

        public void Dispose()
        {
            Release();
            Root.RemoveFromHierarchy();
        }

        /// <summary>Dispose without touching the tree, for when the tree itself is going away.</summary>
        public void Release()
        {
            AudioListener.volume = 1f;
            times = null;
            ClearParty();
            actors?.Dispose();
            actors = null;
            foreach (KitPainter painter in painters.Values)
                painter.Dispose();
            painters.Clear();
        }
    }
}
