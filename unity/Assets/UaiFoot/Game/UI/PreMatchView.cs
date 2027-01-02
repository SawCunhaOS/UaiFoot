using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The two elevens walk out of the tunnel and then run to their places on the board.</summary>
    public sealed class PreMatchView : ScreenView
    {
        private const float WalkTime = 1.3f, TunnelTime = 2.4f, RunTime = 1f;
        // the tunnel is a room: 1920x1080 art stage, players at 8 panel px per art pixel
        private const int RoomScale = 2 * Art.Pixel;
        private const float StageWidth = 1920f, Spacing = 130f, FrontFeet = 1040f, BackFeet = 930f;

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

        private MatchChoice Choice => app.Choice;

        public override VisualElement FirstFocus => start;
        public override bool Cutscene => tunnel.style.display != DisplayStyle.None;

        public PreMatchView(App app) : base(app, "PreMatch")
        {
            Get<VisualElement>("ground").Add(Ui.Stripes());
            Bind("back", () => app.Show(new ClubSelectView(app)));
            start = Bind("start", () => app.Show(new MatchScreen(app, match)));
            shine = new Shine(start);

            var knockout = Get<Toggle>("knockout");
            knockout.SetValueWithoutNotify(Choice.Knockout);
            knockout.RegisterValueChangedCallback(e =>
            {
                Choice.Knockout = e.newValue;
                Create();
            });
            Create();

            pitch = Get<VisualElement>("pitch");
            foreach (string part in new[] { "mini-line", "mini-box mini-box-left", "mini-box mini-box-right", "mini-spot" })
                pitch.Add(Ui.Element(part));
            tunnel = BuildTunnel();
            Draw();
            Root.Add(tunnel);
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
            scene.Add(Ui.Text($"{home.Name} × {away.Name}", "tunnel-sign bold one-line"));
            // the away file first, so the home one walks in front of it
            lines[1] = Ui.Element("fill");
            lines[0] = Ui.Element("fill");
            scene.Add(lines[1]);
            scene.Add(lines[0]);
            return room;
        }

        private void Create() =>
            match = new FriendlyMatch(app.Data, Choice.Home, Choice.Away, Choice.Seed, Choice.UserSide, Choice.Knockout);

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

        private void DrawHeader(VisualElement head, Club club, int side)
        {
            var info = Ui.Element(side == 0 ? "head-text" : "head-text head-text-away",
                Ui.NamePlate(club, "j t36"),
                Ui.Text($"Força {club.Strength} · Técnico: {club.CoachName}", "semi one-line"),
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
            float lane = keeper ? 50f : 12f + slot.Col * 19f;
            float x = side == 0 ? depth : 100f - depth;
            float y = side == 0 ? lane : 100f - lane;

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

        // home comes in from the left and away from the right, and they stop in two lines
        private void WalkOut()
        {
            foreach (var walker in walkers)
            {
                bool home = walker.Row == 0;
                SpriteActor actor = walker.Actor;
                float target = StageWidth / 2f + (walker.Order - 5) * Spacing + (home ? 0f : Spacing / 2f);
                float from = target + (home ? -StageWidth : StageWidth);
                float feet = home ? FrontFeet : BackFeet;
                actor.Play("walk", !home);
                actor.Place(from, feet);
                int wait = home ? 10 - walker.Order : walker.Order;
                Motion.Tween(WalkTime, t => actor.Place(Motion.Snap(Mathf.Lerp(from, target, t)), feet),
                    Motion.Stagger(wait, 0.05f), () => actor.Play("breathe"));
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
            app.Show(new ClubSelectView(app));
            return true;
        }
    }
}
