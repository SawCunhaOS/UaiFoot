using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>Winners celebrate, losers sit on the grass and a star turns over the man of the match.</summary>
    public sealed class FullTimeView : ScreenView
    {
        private const int PerSide = 5;

        private readonly Button rematch;
        private readonly Shine shine;
        private readonly ActorStage stage = new ActorStage();
        private readonly Strip star;
        private readonly Label[] totals = new Label[2];
        private readonly int[] goals = new int[2];
        private readonly StatBlock statBlock;
        private readonly FriendlyMatch match;

        public override VisualElement FirstFocus => rematch;

        public FullTimeView(App app, FriendlyMatch match) : base(app, "FullTime")
        {
            this.match = match;
            MatchChoice choice = app.Choice;
            Club[] clubs = { app.Data.GetClub(choice.Home), app.Data.GetClub(choice.Away) };
            Get<VisualElement>("ground").Add(Ui.Stripes());

            rematch = Bind("rematch", () =>
            {
                choice.Seed = MatchChoice.NewSeed();
                app.Show(new PreMatchView(app));
            });
            Bind("new", () =>
            {
                choice.Seed = MatchChoice.NewSeed();
                choice.Home = choice.Away = -1;
                app.Show(new ClubSelectView(app));
            });
            shine = new Shine(rematch);

            for (int side = 0; side < 2; side++)
            {
                VisualElement head = Get<VisualElement>(side == 0 ? "head-home" : "head-away");
                Label name = Ui.NamePlate(clubs[side], "j t48");
                VisualElement crest = Ui.Crest(clubs[side], 3);
                head.Add(side == 0 ? name : crest);
                head.Add(side == 0 ? crest : name);
                totals[side] = Get<Label>(side == 0 ? "score-home" : "score-away");
                goals[side] = match.Score(side);
                totals[side].text = goals[side].ToString();
            }
            int[] kicks = match.ShootoutScore;
            Get<Label>("shootout").text = kicks == null ? "" : $"Nos pênaltis: {kicks[0]} x {kicks[1]}";

            IReadOnlyList<PlayerRating> ratings = match.Ratings();
            int winner = goals[0] != goals[1] ? (goals[0] > goals[1] ? 0 : 1)
                : kicks != null && kicks[0] != kicks[1] ? (kicks[0] > kicks[1] ? 0 : 1) : -1;

            PlayerRating best = null;
            foreach (PlayerRating rating in ratings)
            {
                if (rating.IsManOfTheMatch)
                    best = rating;
            }

            star = new Strip("star-spin");
            star.AddToClassList("scene-star");
            AddScene(clubs, winner, best);

            var summary = Get<ScrollView>("summary");
            if (best != null)
                AddManOfTheMatch(summary, best);
            AddScorers(summary, match.Events, clubs);
            summary.Add(Ui.Text("Números", "list-head j t36"));
            statBlock = new StatBlock(clubs[0], clubs[1]);
            summary.Add(statBlock);

            AddRatings(Get<ScrollView>("ratings-home"), ratings, clubs[0]);
            AddRatings(Get<ScrollView>("ratings-away"), ratings, clubs[1]);
        }

        private void AddScene(Club[] clubs, int winner, PlayerRating best)
        {
            VisualElement scene = Get<VisualElement>("scene");
            scene.Add(Ui.Element("scene-grass", Art.Tiled("grass-band")));
            KitChoice.Picked picked = KitChoice.Pick(clubs[0].Kits, clubs[1].Kits);
            Kit[] kits = { clubs[0].Kits[picked.Home], clubs[1].Kits[picked.Away] };
            string[] party = { "jump", "celebrate", "jump", "jump", "celebrate" };

            for (int side = 0; side < 2; side++)
            {
                var group = Ui.Element(side == 0 ? "scene-side" : "scene-side scene-side-away");
                var ids = new List<int>();
                // the star stands first, nearest the middle
                if (best != null && best.ClubId == clubs[side].Id)
                    ids.Add(best.PlayerId);
                IReadOnlyList<PitchPlayer> on = match.OnPitch(side);
                for (int i = on.Count - 1; i >= 0 && ids.Count < PerSide; i--)
                {
                    if (on[i].Row >= 0 && !ids.Contains(on[i].PlayerId))
                        ids.Add(on[i].PlayerId);
                }
                for (int i = 0; i < ids.Count; i++)
                {
                    var spot = Ui.Element("scene-spot");
                    SpriteActor actor = stage.Add(spot, ActorStage.Colors(kits[side], ids[i]));
                    actor.Play(winner < 0 ? (i % 2 == 0 ? "talk" : "breathe")
                            : winner == side ? party[i % party.Length] : "sit",
                        side == 1 && winner == side);
                    if (best != null && ids[i] == best.PlayerId)
                    {
                        spot.Add(star);
                        spot.Add(Ui.Text("Craque", "scene-tag bold"));
                    }
                    // home counts from the middle towards the left
                    group.Insert(side == 0 ? 0 : group.childCount, spot);
                }
                scene.Add(group);
            }
        }

        private void AddManOfTheMatch(VisualElement into, PlayerRating rating)
        {
            into.Add(Ui.Element("mom",
                Art.Icon("star", Ui.Ink),
                Ui.Element("mom-text",
                    Ui.Text("Craque do jogo", "bold"),
                    Ui.Text($"{app.Data.GetPlayer(rating.PlayerId).Name} ({Ui.Rating(rating.HalfStars)})", "bold t24"))));
        }

        private void AddScorers(VisualElement into, IReadOnlyList<MatchEvent> events, Club[] clubs)
        {
            into.Add(Ui.Text("Gols", "list-head j t36"));
            int count = 0, home = 0;
            foreach (MatchEvent e in events)
            {
                if (e.Kind != MatchEventKind.Goal && e.Kind != MatchEventKind.OwnGoal)
                    continue;
                count++;
                Club club = clubs[e.HomeScore > home ? 0 : 1];
                home = e.HomeScore;
                string own = e.Kind == MatchEventKind.OwnGoal ? ", contra" : "";
                string minute = e.Stoppage > 0 ? $"{e.Minute}+{e.Stoppage}'" : $"{e.Minute}'";
                into.Add(Ui.Element("feed-line",
                    Ui.Text(minute, "feed-min n t36"),
                    Ui.Text($"{app.Data.GetPlayer(e.PlayerId).Name} ({Ui.Initials(club.Name)}{own})", "feed-text")));
            }
            if (count == 0)
                into.Add(Ui.Text("Ninguém balançou a rede."));
        }

        private void AddRatings(VisualElement into, IReadOnlyList<PlayerRating> ratings, Club club)
        {
            into.Add(Ui.NamePlate(club, "j t28"));
            int row = 0;
            foreach (PlayerRating rating in ratings)
            {
                if (rating.ClubId != club.Id)
                    continue;
                string badges = (rating.Goals > 0 ? $"{rating.Goals} {(rating.Goals == 1 ? "gol" : "gols")} " : "")
                    + (rating.Assists > 0 ? $"{rating.Assists} assist." : "");
                var line = Ui.Element(rating.IsManOfTheMatch ? "rating-line rating-best" : row % 2 == 0 ? "rating-line" : "rating-line zebra",
                    Ui.Text(app.Data.GetPlayer(rating.PlayerId).Name, "squad-name one-line"),
                    Ui.Text(badges, "badges"),
                    Ui.Text(Ui.Rating(rating.HalfStars), "rating bold"));
                row++;
                into.Add(line);
            }
        }

        public override void Enter()
        {
            for (int side = 0; side < 2; side++)
                Fx.CountUp(Motion, totals[side], goals[side], "", 0.3f);
            Fx.Enter(Motion, Get<VisualElement>("result"), 0);
            Fx.Enter(Motion, Get<VisualElement>("scene"), 1);
            Fx.Enter(Motion, Get<VisualElement>("panel-home"), 2);
            Fx.Enter(Motion, Get<VisualElement>("panel-summary"), 3);
            Fx.Enter(Motion, Get<VisualElement>("panel-away"), 4);
            statBlock.Set(match.Stats(0), match.Stats(1), Motion);
        }

        public override void Update(float dt)
        {
            stage.Tick(Motion.Time, app.Still);
            star.Loop(app.Still ? 0f : Motion.Time);
            shine.Update(Motion.Time, app.Still);
        }

        public override void Dispose() => stage.Dispose();

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            app.Choice.Seed = MatchChoice.NewSeed();
            app.Show(new ClubSelectView(app));
            return true;
        }
    }
}
