using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The two elevens walk out of the tunnel and then run to their places on the board.</summary>
    public sealed class PreMatchView : ScreenView
    {
        private const float TunnelTime = 2.4f, RunTime = 1f;
        // the tunnel is a room: 1920x1080 art stage, players at 8 panel px per art pixel
        private const int RoomScale = 2 * Art.Pixel;
        // the mat, from the camera (near) to the door (far), in stage px; the home file on the left
        private const float NearFeet = 1240f, DoorFeet = 760f, NearHalf = 170f, DoorHalf = 70f, MatCentre = 960f;
        // how far along the mat the leaders start, how fast they walk and the space between two players
        private const float Lead = 0.85f, Pace = 0.5f, Gap = 0.17f;

        private readonly Button start;
        private readonly Shine shine;
        private readonly ActorStage stage = new ActorStage();
        private readonly VisualElement pitch, tunnel;
        private readonly VisualElement[] lines = new VisualElement[2];
        private KitPainter tunnelPainter;
        private readonly List<(SpriteActor Actor, VisualElement Spot, float X, float Y)> markers =
            new List<(SpriteActor, VisualElement, float, float)>();
        private readonly List<(SpriteActor Actor, int Order, int Row)> walkers = new List<(SpriteActor, int, int)>();
        private FriendlyMatch match;
        private VisualElement strip;
        // who is met again, waiting for the board; then how long it has been up
        private VisualElement meeting;
        private float met;
        private const float MeetingTime = 5f;
        // the cup night's floodlights and paper, looping
        private readonly List<SeasonStrip> night = new List<SeasonStrip>();

        private MatchChoice Choice => app.Choice;

        public override VisualElement FirstFocus => start;
        public override bool Cutscene => tunnel.style.display != DisplayStyle.None;

        public PreMatchView(App app) : base(app, "PreMatch")
        {
            Get<VisualElement>("ground").Add(Ui.Stripes());
            Bind("back", () =>
            {
                if (Choice.CareerMatch != null)
                    CareerMatchFlow.Leave(app);
                else
                    app.Show(new ClubSelectView(app));
            });
            start = Bind("start", () => app.Show(new MatchScreen(app, match)));
            shine = new Shine(start);

            // a league match of the career has no knockout to choose
            if (Choice.CareerMatch == null)
                Get<VisualElement>("rules").Add(Ui.Checkbox("Mata-mata (empate vai à prorrogação e aos pênaltis)",
                Choice.Knockout, value =>
                {
                    app.Play("clique");
                    Choice.Knockout = value;
                    Create();
                }));
            Create();

            pitch = Get<VisualElement>("pitch");
            foreach (string part in new[] { "mini-line", "mini-box mini-box-left", "mini-box mini-box-right", "mini-spot" })
                pitch.Add(Ui.Element(part));
            tunnel = BuildTunnel();
            Draw();
            BuildStrip();
            Root.Add(tunnel);
            BuildCupNight();
            Fixture next = Choice.CareerMatch == null ? null : app.Career.NextFixture;
            if (next != null)
            {
                int opponent = Choice.UserSide == 0 ? next.Away : next.Home;
                Meet(app.Career.MeetingFor(next), app.Career.CoachOf(opponent));
            }
        }

        /// <summary>
        /// The balloon of E07-05: one true thing about the other side, or their coach who played for the user. It takes
        /// no focus and no click.
        /// </summary>
        public void Meet(Meeting fact, ExCoach coach)
        {
            meeting?.RemoveFromHierarchy();
            meeting = null;
            if (fact == null && coach == null)
                return;
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/HallStyle"));
            VisualElement face = coach == null ? SeasonArt.Portrait("tiao", "Tião", "neutral", 3) : CoachFigure(coach);
            var words = Ui.Element("meeting-words");
            if (coach != null)
            {
                words.Add(Ui.Text(coach.Name, "bold t24 one-line"));
                words.Add(Ui.Text("Ele conhece o seu último jeito", "bold"));
            }
            // his own greeting, when the meeting is with him
            if (fact != null && (coach == null || fact.Kind == MeetingKind.Coach))
                words.Add(Ui.Text(Tales.Of(app.Content, fact), "t24 meeting-fact"));
            var balloon = Ui.Element("panel meeting", face, words);
            balloon.name = "meeting";
            meeting = Ui.Element("meeting-place", balloon);
            meeting.pickingMode = balloon.pickingMode = words.pickingMode = PickingMode.Ignore;
            met = 0f;
            Root.Add(meeting);
            // under the tunnel until the board shows
            tunnel.BringToFront();
            PixelType.ApplyAll(meeting);
        }

        private VisualElement CoachFigure(ExCoach coach)
        {
            var frame = Ui.Element("meeting-coach");
            string name = "career/ex-coach-" + (coach.PlayerId % 4 + 1);
            Club club = app.Data.GetClub(coach.ClubId);
            Texture2D texture = SeasonArt.Texture(name, ActorStage.Colors(club.Kits[0], coach.Look));
            if (texture == null)
                return frame;
            var figure = new SeasonStrip(texture, SeasonArt.Find(name), 2);
            // the drawing starts 52 art px down its 112x144 canvas; the frame shows head and shoulders
            figure.style.marginTop = -100;
            frame.Add(figure);
            return frame;
        }

        // a cup tie of the career is played at night, and the smaller side's crowd brings the paper
        private void BuildCupNight()
        {
            Fixture fixture = Choice.CareerMatch == null ? null : app.Career.NextFixture;
            if (fixture == null || fixture.Cup == Cup.None)
                return;
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/CupDayStyle"));
            var sky = Ui.Element("cup-sky");
            sky.pickingMode = PickingMode.Ignore;
            sky.style.backgroundImage = new StyleBackground(SeasonArt.Texture("cup/night-sky"));
            Get<VisualElement>("ground").Add(sky);

            int opponent = Choice.UserSide == 0 ? fixture.Away : fixture.Home;
            int steps = app.Career.StepsAbove(opponent);
            string words = CupUi.Title(app, fixture)
                + (steps > 0 ? " · Eles jogam " + CupUi.Steps(app.Career, opponent).ToLowerInvariant() : "");
            VisualElement banner = Get<VisualElement>("rules");
            banner.Add(Night("cup/floodlight", 2));
            banner.Add(Ui.Text(words, "cup-phase bold t24"));
            banner.Add(Night("cup/floodlight", 2));

            // steps > 0: they are above, so the paper is the user's; equal sides both have it
            for (int side = 0; side < 2; side++)
            {
                bool user = side == Choice.UserSide;
                if (steps != 0 && user != steps > 0)
                    continue;
                var paper = Ui.Element(side == 0 ? "cup-paper cup-paper-home" : "cup-paper cup-paper-away");
                paper.pickingMode = PickingMode.Ignore;
                for (int i = 0; i < 2; i++)
                    paper.Add(Night("cup/confetti", Art.Pixel));
                Root.Q(className: "versus").Insert(0, paper);
            }
        }

        private VisualElement Night(string name, int scale)
        {
            SeasonStrip piece = SeasonArt.Picture(name, scale);
            if (piece == null)
                return new VisualElement();
            piece.pickingMode = PickingMode.Ignore;
            night.Add(piece);
            return piece;
        }

        private VisualElement BuildTunnel()
        {
            var room = Ui.Element("tunnel");
            var scene = Ui.Element("tunnel-stage");
            room.Add(scene);
            Club home = app.Data.GetClub(Choice.Home), away = app.Data.GetClub(Choice.Away);
            Texture2D art = Art.Texture("tunnel");
            if (art != null && art.isReadable)
            {
                tunnelPainter = new KitPainter(art);
                var picture = new Image
                {
                    image = tunnelPainter.Paint(ActorStage.Colors(home.Kits[KitChoice.Pick(home.Kits, away.Kits).Home], 0)),
                    scaleMode = ScaleMode.StretchToFill,
                };
                picture.AddToClassList("fill");
                scene.Add(picture);
            }
            // one club to a line: the longest pair does not fit on one
            scene.Add(Ui.Text($"{home.Name}\n× {away.Name}", "tunnel-sign bold"));
            // leader first in each file, so whoever is nearer is drawn over whoever walks ahead
            lines[0] = Ui.Element("fill");
            lines[1] = Ui.Element("fill");
            scene.Add(lines[0]);
            scene.Add(lines[1]);
            return room;
        }

        private void Create() =>
            match = Choice.CareerMatch ?? new FriendlyMatch(app.Data, Choice.Home, Choice.Away, Choice.Seed, Choice.UserSide, Choice.Knockout);

        // mine against theirs; in the career it can be changed without leaving the page
        private void BuildStrip()
        {
            int side = Mathf.Max(0, Choice.UserSide);
            if (match.KnownApproach(side) == null)
                return;
            VisualElement bar = start.parent;
            strip = Ui.Element("panel approach-strip");
            bar.parent.Insert(bar.parent.IndexOf(bar), strip);
            DrawStrip(side);
        }

        private void DrawStrip(int side)
        {
            strip.Clear();
            Approach mine = match.KnownApproach(side).Value, theirs = match.KnownApproach(1 - side).Value;
            bool career = Choice.CareerMatch != null;
            VisualElement icon = ApproachUi.Picture(mine, 4, Ui.Ink), other = ApproachUi.Picture(theirs, 4, Ui.Ink);
            VisualElement arrow = ApproachUi.Arrow(Approaches.Duel(mine, theirs), app.Still);
            if (!career)
            {
                strip.Add(icon);
                strip.Add(arrow);
                strip.Add(other);
                return;
            }
            strip.Add(icon);
            strip.Add(Ui.Element("approach-side", Ui.Text("Seu jeito", "bold"), Ui.Text(ApproachUi.Name(mine), "j t36")));
            strip.Add(arrow);
            strip.Add(Ui.Element("approach-side", Ui.Text("O deles", "bold"), Ui.Text(ApproachUi.Name(theirs), "j t36")));
            strip.Add(other);
            Button change = Ui.Button("Mudar o jeito", () => PickApproach(side));
            change.name = "change-approach";
            strip.Add(change);
        }

        private void PickApproach(int side)
        {
            app.Play("clique");
            strip.Clear();
            var picker = new ApproachPicker(app.Career.Rehearsal, approach =>
            {
                app.Play("clique");
                ChangeCareerApproach(approach);
                DrawStrip(side);
                strip.Q<Button>("change-approach").Focus();
            });
            picker.AddToClassList("approach-line-up");
            picker.Mark(match.KnownApproach(side).Value);
            strip.Add(picker);
            picker.schedule.Execute(() => picker.Current.Focus());
        }

        // the match has not begun: it is made again with the saved choice, at no cost of the half's change
        private void ChangeCareerApproach(Approach approach)
        {
            LineupChoice now = app.Career.State.Lineup;
            if (now.Approach == approach)
                return;
            LineupCheck check = app.Career.SetLineup(new LineupChoice
            {
                Formation = now.Formation,
                Posture = now.Posture,
                Starters = now.Starters,
                Bench = now.Bench,
                Approach = approach,
            });
            if (!check.Ok)
                return;
            app.SaveCareer();
            match = app.Career.CreateUserMatch();
            Choice.CareerMatch = match;
        }

        private void Draw()
        {
            Club[] clubs = { app.Data.GetClub(Choice.Home), app.Data.GetClub(Choice.Away) };
            KitChoice.Picked picked = KitChoice.Pick(clubs[0].Kits, clubs[1].Kits);
            Kit[] kits = { clubs[0].Kits[picked.Home], clubs[1].Kits[picked.Away] };

            for (int side = 0; side < 2; side++)
            {
                Club club = clubs[side];
                DrawHeader(Get<VisualElement>(side == 0 ? "head-home" : "head-away"), club, side);
                var squad = Get<ScrollView>(side == 0 ? "squad-home" : "squad-away");
                IReadOnlyList<PitchPlayer> eleven = match.OnPitch(side);
                for (int i = 0; i < eleven.Count; i++)
                {
                    Player player = app.Data.GetPlayer(eleven[i].PlayerId);
                    squad.Add(Ui.Element(i % 2 == 0 ? "squad-line" : "squad-line zebra",
                        Ui.Text(player.ShirtNumber.ToString(), "num bold"),
                        Ui.Text(Ui.PositionName(eleven[i].Position), "pos bold"),
                        Ui.Text(player.Name, "squad-name one-line"),
                        Ui.Text(player.Strength.ToString(), "squad-value bold")));

                    bool keeper = eleven[i].Row < 0;
                    KitColors colors = keeper
                        ? ActorStage.KeeperColors(side, kits[0], kits[1], player.Id)
                        : ActorStage.Colors(kits[side], player.Id);
                    Mark(player, eleven[i], side, colors, picked.Ring == side && !keeper);

                    walkers.Add((stage.Add(lines[side], colors, RoomScale), i, side));
                }
            }
        }

        // in the career the player is the coach of their own side
        private string Coach(Club club, int side) =>
            Choice.CareerMatch != null && Choice.UserSide == side ? app.Career.State.CoachName : club.CoachName;

        private void DrawHeader(VisualElement head, Club club, int side)
        {
            var info = Ui.Element(side == 0 ? "head-text" : "head-text head-text-away",
                Ui.NamePlate(club, "j t36"),
                Ui.Text($"Força {club.Strength} · Técnico: {Coach(club, side)}", "semi one-line"),
                Ui.Text(side == 0 ? "Em casa: " + club.StadiumName : "Visitante", "one-line"));
            if (Choice.UserSide == side)
                info.Add(Ui.Text("Você comanda", "badge bold"));
            VisualElement crest = Ui.Crest(club, 4);
            if (side == 0)
            {
                head.Add(crest);
                head.Add(info);
            }
            else
            {
                head.Add(info);
                head.Add(crest);
            }
        }

        // Home defends the left half and away the right one.
        private void Mark(Player player, PitchPlayer slot, int side, KitColors colors, bool ringed)
        {
            bool keeper = slot.Row < 0;
            float depth = keeper ? 5f : Mathf.Min(45f, 13f + slot.Row * 6.5f);
            float x = side == 0 ? depth : 100f - depth;
            // a whole player fits above the top file and the shirt number under the bottom one
            float y = keeper ? 55f : 21f + 17f * (side == 0 ? slot.Col : 4 - slot.Col);

            var spot = Ui.Element("mini-player");
            spot.pickingMode = PickingMode.Ignore;
            if (ringed)
                spot.Add(Ui.Element("mini-ring"));
            SpriteActor actor = stage.Add(spot, colors);
            actor.Place(0f, 0f);
            spot.Add(Ui.Text(player.ShirtNumber.ToString(), "mini-number bold"));
            spot.style.left = Length.Percent(x);
            spot.style.top = Length.Percent(y);
            pitch.Add(spot);
            markers.Add((actor, spot, x, y));
        }

        public override void Enter()
        {
            Fx.Enter(Motion, Get<VisualElement>("squad-home-panel"), 0);
            Fx.Enter(Motion, Get<VisualElement>("squad-away-panel"), 1);
            foreach (var marker in markers)
                marker.Spot.style.visibility = Visibility.Hidden;
            WalkOut();
            // with reduced motion it is a cut straight to the board
            if (Motion.Reduced)
                RunToPlaces();
            else
                Motion.After(TunnelTime, RunToPlaces);
        }

        // both teams walk from the camera out to the pitch in two files, smaller as they go
        private void WalkOut()
        {
            float panel = UiScale.For(Screen.width, Screen.height);
            foreach (var walker in walkers)
                walker.Actor.Play("run", false, Facing.Up);
            March(0f, panel);
            Motion.Tween(TunnelTime, t => March(t * TunnelTime, panel));
        }

        private void March(float seconds, float panel)
        {
            foreach (var walker in walkers)
            {
                float d = Lead + seconds * Pace - walker.Order * Gap;
                SpriteActor actor = walker.Actor;
                // through the door, or not in the picture yet
                actor.style.visibility = d >= 0f && d <= 1f ? Visibility.Visible : Visibility.Hidden;
                float side = walker.Row == 0 ? -1f : 1f;
                float x = MatCentre + side * Mathf.Lerp(NearHalf, DoorHalf, d);
                // whole screen px per art px at every step, so the pixels stay square
                float art = Mathf.Max(1f, Mathf.Round(Mathf.Lerp(RoomScale, RoomScale * 0.6f, d) * panel)) / panel;
                actor.Stand(Motion.Snap(x), Motion.Snap(Mathf.Lerp(NearFeet, DoorFeet, d)), art);
            }
        }

        private void RunToPlaces()
        {
            tunnel.style.display = DisplayStyle.None;
            for (int i = 0; i < markers.Count; i++)
            {
                var marker = markers[i];
                marker.Spot.style.visibility = Visibility.Visible;
                marker.Actor.Play("run", marker.X < 50f);
                Motion.Tween(RunTime, t =>
                {
                    float eased = Motion.EaseOut(t);
                    marker.Spot.style.left = Length.Percent(Mathf.Lerp(50f, marker.X, eased));
                    marker.Spot.style.top = Length.Percent(Mathf.Lerp(104f, marker.Y, eased));
                }, Motion.Stagger(i % 11, 0.03f), () => marker.Actor.Play("breathe"));
            }
        }

        public override void Update(float dt)
        {
            stage.Tick(Motion.Time, app.Still);
            shine.Update(Motion.Time, app.Still);
            foreach (SeasonStrip piece in night)
                piece.Loop(app.Still ? 0f : Motion.Time);
            if (meeting != null && tunnel.style.display == DisplayStyle.None && (met += dt) >= MeetingTime)
            {
                meeting.RemoveFromHierarchy();
                meeting = null;
            }
        }

        public override void Dispose()
        {
            stage.Dispose();
            tunnelPainter?.Dispose();
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            if (Choice.CareerMatch != null)
                CareerMatchFlow.Leave(app);
            else
                app.Show(new ClubSelectView(app));
            return true;
        }
    }
}
