using System;
using System.Collections.Generic;
using System.Diagnostics;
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
        // the career's round: the other games are played while this screen is read, then the week goes on
        private readonly bool career;
        private readonly Button proceed;
        private bool simulating, left;
        private readonly bool perf = Application.absoluteURL.Contains("perf");
        private readonly Stopwatch total = new Stopwatch();
        private float worstFrame;

        private const long FrameBudgetMs = 8;

        public override int PhoneHeight => UiScale.PhoneMinHeight;
        public override VisualElement FirstFocus => career ? proceed : rematch;

        public FullTimeView(App app, FriendlyMatch match) : base(app, "FullTime")
        {
            this.match = match;
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/CupDayStyle"));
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
            career = choice.CareerMatch == match;
            proceed = Bind("career-continue", Proceed);
            proceed.EnableInClassList("hidden", !career);
            proceed.SetEnabled(false);
            rematch.EnableInClassList("hidden", career);
            Get<Button>("new").EnableInClassList("hidden", career);
            shine = new Shine(career ? proceed : rematch);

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
            if (career)
            {
                app.Career.FinishUserMatch(match);
                simulating = true;
                ShowPanel(Ui.Text("Os outros jogos estão terminando…", "bold t24"));
            }
        }

        private void ShowPanel(params VisualElement[] content)
        {
            // over the opponent's ratings: the player's own stay
            var into = Get<ScrollView>(app.Choice.UserSide == 0 ? "ratings-away" : "ratings-home");
            into.Clear();
            into.horizontalScrollerVisibility = ScrollerVisibility.Hidden;
            foreach (VisualElement element in content)
                into.Add(element);
        }

        private void Simulate()
        {
            // "?perf" in the address: the browser's console gets what the round cost
            if (perf)
            {
                worstFrame = Mathf.Max(worstFrame, Time.unscaledDeltaTime * 1000f);
                total.Start();
            }
            var clock = Stopwatch.StartNew();
            while (app.Career.SimulateNext())
            {
                if (clock.ElapsedMilliseconds >= FrameBudgetMs)
                    return;
            }
            simulating = false;
            RoundReport report = app.Career.CloseRound();
            if (perf)
                UnityEngine.Debug.Log($"perf: round simulated in {total.ElapsedMilliseconds} ms of wall time, longest frame {worstFrame:0} ms");
            app.Choice.CareerMatch = null;
            app.SaveCareer();
            ShowRound(report);
            if (report.DebutId >= 0)
                DebutBanner.Show(app, Root, report.DebutId);
            proceed.SetEnabled(true);
            proceed.Focus();
        }

        // results arrive one by one, then what they did to the place and to the two bars
        private void ShowRound(RoundReport report)
        {
            Fixture own = report.UserFixture;
            bool cup = own.Cup != Cup.None;
            var content = new List<VisualElement>
            {
                Ui.Text(cup ? CupUi.Title(app, own) : own.Round + "ª rodada", "list-head bold t36"),
            };
            int myClub = app.Choice.UserSide == 0 ? own.Home : own.Away;
            var day = new List<Fixture>(cup ? app.Career.Ties(own.Cup, own.Round) : app.Career.Round(own.Level, own.Round));
            // a cup day can be long: the player's own tie goes first
            int mine = day.FindIndex(f => f.Home == myClub || f.Away == myClub);
            if (cup && mine > 0)
            {
                Fixture first = day[mine];
                day.RemoveAt(mine);
                day.Insert(0, first);
            }
            if (cup)
            {
                ShowVerdict(report);
                if (report.Prize > 0)
                {
                    Label prize = Ui.Text("Prêmio: " + MarketUi.Money(report.Prize), "badge bold arrow-up");
                    content.Add(prize);
                    Motion.Tween(0.8f, t => prize.text = "Prêmio: " + MarketUi.Money((int)(report.Prize * t)), 0.3f);
                }
                Fixture next = NextAfter(report);
                if (next != null)
                    content.Add(Ui.Text($"Próximo jogo: {CareerUi.Weekday(next.Date)}, {CareerUi.ShortDate(next.Date)}", "bold t24"));
            }
            int head = content.Count;
            foreach (Fixture fixture in day)
                content.Add(CareerHomeView.ScoreLine(app, fixture, myClub));
            int results = content.Count;
            if (!cup)
                content.Add(Ui.Text(report.PositionAfter == report.PositionBefore || report.PositionBefore == 0
                    ? "Posição: " + report.PositionAfter + "º"
                    : "Posição: " + report.PositionBefore + "º → " + report.PositionAfter + "º", "bold t24"));
            var arrows = Ui.Element("arrows",
                Change("Diretoria", report.BoardBefore, report.BoardAfter),
                Change("Torcida", report.CrowdBefore, report.CrowdAfter));
            content.Add(arrows);
            // nothing to tell without the tactics data
            if (report.RehearsalAfter > 0)
                content.Add(Ui.Text(Narration.Duel(report), "bold"));
            foreach (int id in report.NewlyInjured)
                content.Add(Ui.Element("row", Art.Icon("injury", Ui.Ink), Ui.Text(app.Data.GetPlayer(id).Name + " se machucou")));
            foreach (int id in report.NewlySuspended)
                content.Add(Ui.Element("row", Art.Icon("cross", Ui.Ink), Ui.Text(app.Data.GetPlayer(id).Name + " suspenso")));
            ShowPanel(content.ToArray());
            // past the first screenful the lines are out of sight: they need no wait of their own
            for (int i = head; i < results; i++)
                Fx.Slide(Motion, content[i], 480f, 0f, 0.2f, Motion.Stagger(Mathf.Min(i, 12), 0.12f));
            for (int i = results; i < content.Count; i++)
                Fx.Pop(Motion, content[i], Mathf.Min(results, 12) * 0.12f + (i - results) * 0.15f);
        }

        // through or out, across the screen, between the score and the scene
        internal void ShowVerdict(RoundReport report)
        {
            // a group game settles nothing: where the club stands says it
            VisualElement verdict = report.InGroup
                ? Ui.Text(report.GroupPosition + "º no grupo", "cup-group j t72")
                : report.Champion
                ? Ui.Text("Campeão!", "cup-champion j t72")
                : (VisualElement)SeasonArt.Picture(report.Through ? "cup/banner-through" : "cup/banner-out", Art.Pixel)
                ?? Ui.Text(report.Through ? "Classificado!" : "Fim da linha", "j t72");
            verdict.name = report.InGroup ? "cup-group" : report.Through ? "cup-through" : "cup-out";
            var row = Ui.Element("cup-verdict", verdict);
            VisualElement scene = Get<VisualElement>("scene");
            scene.parent.Insert(scene.parent.IndexOf(scene), row);
            PixelType.ApplyAll(row);
            Fx.Pop(Motion, verdict);
        }

        // the next tie of this cup while in it, whatever comes next otherwise
        private Fixture NextAfter(RoundReport report)
        {
            if (report.Stop == AdvanceStop.SeasonOver || report.Stop == AdvanceStop.Sacked)
                return null;
            Fixture tie = report.Through && !report.Champion ? app.Career.UserTie(report.UserFixture.Cup) : null;
            return tie != null && !tie.Played ? tie : app.Career.NextFixture;
        }

        private static Label Change(string name, int before, int after)
        {
            int change = after - before;
            return Ui.Text(name + (change > 0 ? " subiu +" + change : change < 0 ? " caiu " + -change : " igual") + " · " + after,
                change > 0 ? "badge bold arrow-up" : change < 0 ? "badge bold arrow-down" : "badge bold");
        }

        private void Proceed()
        {
            if (left || simulating)
                return;
            left = true;
            app.ShowCareer();
        }

        public override void Update(float dt)
        {
            if (simulating)
                Simulate();
            stage.Tick(Motion.Time, app.Still);
            star.Loop(app.Still ? 0f : Motion.Time);
            shine.Update(Motion.Time, app.Still);
        }

        public override void Dispose() => stage.Dispose();

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            if (career)
            {
                if (proceed.enabledSelf)
                    Proceed();
                return true;
            }
            app.Choice.Seed = MatchChoice.NewSeed();
            app.Show(new ClubSelectView(app));
            return true;
        }
    }
}
