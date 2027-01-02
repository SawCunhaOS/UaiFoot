using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    public enum GalleryTab { Coach, Club, Cuttings }

    /// <summary>The room with three corners: the coach, the club of the current spell and the cuttings of the paper.</summary>
    public sealed class GalleryView : ScreenView
    {
        // medals drawn under the names of an earlier list
        private static readonly Dictionary<Medal, string> OtherArt = new Dictionary<Medal, string>
        {
            { Medal.Derby, "derby-win" }, { Medal.BigWin, "thrashing" }, { Medal.LateWinner, "shootout-win" },
            { Medal.Survivor, "survived-ultimatum" }, { Medal.Crowd, "full-house" }, { Medal.Settled, "hundred-matches" },
            { Medal.Parking, "fed-ventania" }, { Medal.GoalMet, "unbeaten-run" }, { Medal.FairPlay, "own-half-goal" },
            { Medal.CoachOfYear, "giant-killer" }, { Medal.Promoted, "promotion" }, { Medal.ComebackCoach, "youth-debut" },
            { Medal.TopChampion, "great-escape" },
        };

        private readonly Career career;
        private readonly Action back;
        private readonly VisualElement body;
        private readonly List<Button> tabs = new List<Button>();
        private readonly List<SeasonStrip> shining = new List<SeasonStrip>();
        private GalleryTab tab;

        public override VisualElement FirstFocus => tabs[(int)tab];

        public GalleryView(App app, Career career, Action back, GalleryTab open = GalleryTab.Coach) : base(app, "Stage")
        {
            this.career = career;
            this.back = back;
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Career"));
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Story"));
            Get<VisualElement>("ground").Add(Ui.Stripes());
            VisualElement stage = Get<VisualElement>("body");
            var top = Ui.Element("gallery-top", Ui.Text("Galeria", "screen-title j t72"));
            string[] names = { "Técnico", "Clube", "Recortes" };
            for (int i = 0; i < names.Length; i++)
            {
                var pick = (GalleryTab)i;
                Button button = CareerUi.Button(app, names[i], () => Show(pick), null, "gallery-" + pick.ToString().ToLowerInvariant());
                Ui.Markable(button);
                tabs.Add(button);
                top.Add(button);
            }
            top.Add(CareerUi.Button(app, "Voltar", back, null, "gallery-back"));
            body = Ui.Element("gallery-body");
            stage.Add(top);
            stage.Add(body);
            Show(open);
        }

        public override void Enter() => Arrive();

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            back();
            return true;
        }

        public override void Update(float dt)
        {
            float time = app.Still ? 0f : Motion.Time;
            foreach (SeasonStrip strip in shining)
                strip.Loop(time);
        }

        private void Show(GalleryTab next)
        {
            tab = next;
            for (int i = 0; i < tabs.Count; i++)
            {
                tabs[i].EnableInClassList("btn-on", i == (int)tab);
                tabs[i].MarkDirtyRepaint();
            }
            body.Clear();
            shining.Clear();
            if (tab == GalleryTab.Coach)
                Coach();
            else if (tab == GalleryTab.Club)
                ClubCorner();
            else
                Cuttings();
            if (body.panel != null)
                Arrive();
        }

        private void Arrive()
        {
            int index = 0;
            foreach (VisualElement panel in body.Query(className: "arrive").ToList())
                Fx.Enter(Motion, panel, index++);
        }

        private Club Team(int id) => career.Content.Base.GetClub(id);

        private static string SeriesArt(int level) => "gallery/trophy-serie-" + (level == 1 ? "a" : level == 2 ? "b" : "c");

        private void Coach()
        {
            List<SeasonRecord> history = career.State.History;
            var left = Ui.Element("gallery-left arrive");
            var room = new ArtStage("gallery/room", 2);
            left.Add(room);
            Shelves(room, history);
            var coach = SeasonArt.Picture("coach/coach-" + CoachFace.Of(career.State) + "-arms-up", 4);
            if (coach != null)
            {
                Vector2Int light = room.Point("spotlight", 394, 196);
                room.Put(coach, light.x - 32, light.y - 64);
                shining.Add(coach);
            }
            Medals(left);
            body.Add(left);

            var side = new ScrollView { horizontalScrollerVisibility = ScrollerVisibility.Hidden };
            side.AddToClassList("gallery-side");
            side.AddToClassList("arrive");
            VisualElement cups = CareerUi.Card(side, "Taças e acessos", null);
            foreach (SeasonRecord r in history)
            {
                if (r.Champion || r.Promoted)
                    cups.Add(Ui.Text(r.Year + " · " + (r.Champion ? "Campeão da " : "Acesso na ")
                        + CareerUi.DivisionName(career.Content, r.Level) + " · " + Team(r.ClubId).Name, "t24 gallery-note"));
            }
            if (cups.childCount == 0)
                Note(cups, Paper.EmptyShelf("coach-cups", history.Count));

            VisualElement numbers = CareerUi.Card(side, "Números", null);
            var years = new HashSet<int>();
            var clubs = new HashSet<int>();
            foreach (SeasonRecord r in history)
            {
                years.Add(r.Year);
                clubs.Add(r.ClubId);
            }
            if (career.State.ClubId >= 0)
                clubs.Add(career.State.ClubId);
            Line(numbers, "seasons", years.Count.ToString());
            Line(numbers, "clubs", clubs.Count.ToString());
            Line(numbers, "titles", history.FindAll(r => r.Champion).Count.ToString());
            Line(numbers, "promotions", history.FindAll(r => r.Promoted).Count.ToString());
            Line(numbers, "goals-met", history.FindAll(r => !r.Sacked && r.Position <= r.Goal).Count.ToString());
            Line(numbers, "sackings", history.FindAll(r => r.Sacked).Count.ToString());
            Line(numbers, "reputation", career.State.Reputation.ToString());
            body.Add(side);
        }

        // one cup per title on the shelves; a series never won shows its silhouette
        private void Shelves(ArtStage room, List<SeasonRecord> history)
        {
            var cups = new List<(string Art, bool Won)>();
            foreach (SeasonRecord r in history)
            {
                if (r.Champion)
                    cups.Add((SeriesArt(r.Level), true));
                if (r.CoachOfYear && !r.Sacked)
                    cups.Add(("gallery/trophy-coach-year", true));
            }
            for (int level = 3; level >= 1; level--)
            {
                if (!history.Exists(r => r.Champion && r.Level == level))
                    cups.Add((SeriesArt(level) + "-locked", false));
            }
            if (!history.Exists(r => r.CoachOfYear && !r.Sacked))
                cups.Add(("gallery/trophy-coach-year-locked", false));

            var spots = new List<Vector2Int>();
            foreach (string key in new[] { "shelves", "cabinet" })
            {
                if (SeasonArt.Find("gallery/room")?.Layout?[key] is Newtonsoft.Json.Linq.JArray places)
                {
                    foreach (var at in places)
                        spots.Add(new Vector2Int((int)at[0], (int)at[1]));
                }
            }
            for (int i = 0; i < cups.Count && i < spots.Count; i++)
            {
                SeasonStrip cup = room.Stand(cups[i].Art, spots[i]);
                if (cup == null || !cups[i].Won)
                    continue;
                SeasonStrip shine = room.Stand("gallery/shine", spots[i]);
                if (shine != null)
                    shining.Add(shine);
            }
        }

        private void Medals(VisualElement into)
        {
            var name = Ui.Text("", "bold t24 on-dark one-line");
            var about = Ui.Text("", "on-dark one-line");
            var grid = Ui.Element("medals");
            foreach (Medal medal in (Medal[])Enum.GetValues(typeof(Medal)))
            {
                MedalState won = career.State.Medals.Find(m => m.Medal == medal);
                var words = Paper.Achievement(medal);
                string art = SeasonArt.Find("gallery/medal-" + Paper.Id(medal.ToString())) != null ? Paper.Id(medal.ToString())
                    : OtherArt.TryGetValue(medal, out string other) ? other : "locked";
                SeasonStrip picture = SeasonArt.Picture("gallery/medal-" + (won == null ? "locked" : art), 2);
                void Read()
                {
                    name.text = (string)words?["name"] + (won == null ? " · ainda não" : " · " + CareerUi.Date(won.Date) + " · " + Team(won.ClubId).Name);
                    about.text = (string)words?["description"] ?? "";
                }
                Button button = CareerUi.Holder(app, Read, won == null ? "btn medal medal-locked" : "btn medal medal-won",
                    picture ?? (VisualElement)Ui.Text(won == null ? "?" : "OK", "bold"));
                button.name = "medal-" + Paper.Id(medal.ToString());
                button.RegisterCallback<FocusInEvent>(_ => Read());
                button.RegisterCallback<PointerEnterEvent>(_ => Read());
                grid.Add(button);
            }
            int earned = career.State.Medals.Count;
            name.text = earned + " de " + grid.childCount + " medalhas";
            about.text = earned == 0 ? Paper.EmptyShelf("coach-medals", career.State.History.Count) : "";
            into.Add(grid);
            into.Add(name);
            into.Add(about);
        }

        private static void Note(VisualElement into, string text) => into.Add(Ui.Text(text, "t24 gallery-note"));

        private static void Line(VisualElement into, string id, string value) =>
            into.Add(Ui.Element("summary-line", Ui.Text(Paper.RecordLabel(id), "t24 summary-name"), Ui.Text(value, "bold t24")));

        private void ClubCorner()
        {
            Spell spell = career.Spell;
            int clubId = spell != null ? spell.ClubId : career.State.ClubId;
            if (clubId < 0)
            {
                Note(body, Paper.EmptyShelf("club-campaigns", 0));
                return;
            }
            Club club = Team(clubId);
            List<SeasonRecord> seasons = career.State.History.FindAll(
                r => r.ClubId == clubId && (spell == null || (r.Year >= spell.FromYear && r.Year <= spell.ToYear)));

            var left = new ScrollView { horizontalScrollerVisibility = ScrollerVisibility.Hidden };
            left.AddToClassList("gallery-side");
            left.AddToClassList("arrive");
            VisualElement shelf = CareerUi.Card(left, "Taças no clube", club.Name);
            var row = Ui.Element("row");
            foreach (SeasonRecord r in seasons)
            {
                if (r.Champion)
                {
                    SeasonStrip cup = SeasonArt.Picture(SeriesArt(r.Level), 3);
                    row.Add(Ui.Element("end-spot", cup ?? (VisualElement)Art.Icon("trophy", Ui.Color("#ffd21f"), 4),
                        Ui.Text(r.Year.ToString(), "bold")));
                }
            }
            if (row.childCount == 0)
                Note(shelf, Paper.EmptyShelf("club-cups", clubId));
            else
                shelf.Add(row);

            VisualElement campaigns = CareerUi.Card(left, "Campanhas", null);
            foreach (SeasonRecord r in seasons)
                Note(campaigns, r.Year + " · " + CareerUi.DivisionName(career.Content, r.Level) + " · " + r.Position + "º · "
                    + r.Points + " pontos" + (r.Champion ? " · campeão" : r.Promoted ? " · acesso" : r.Relegated ? " · queda" : "")
                    + (r.Sacked ? " · saída" : ""));
            if (seasons.Count == 0)
                Note(campaigns, Paper.EmptyShelf("club-campaigns", clubId));
            body.Add(left);

            var right = new ScrollView { horizontalScrollerVisibility = ScrollerVisibility.Hidden };
            right.AddToClassList("gallery-side");
            right.AddToClassList("arrive");
            VisualElement records = CareerUi.Card(right, "Recordes", null);
            if (spell == null || spell.Games == 0)
                Note(records, Paper.EmptyShelf("club-records", clubId));
            else
                Records(records, spell, seasons);
            body.Add(right);
        }

        private void Records(VisualElement into, Spell spell, List<SeasonRecord> seasons)
        {
            void Own(string label, string value) =>
                into.Add(Ui.Element("summary-line", Ui.Text(label, "t24 summary-name"), Ui.Text(value, "bold t24")));
            string Mark(MatchMark m) => m.GoalsFor + " x " + m.GoalsAgainst + " · " + Team(m.OpponentId).Name + " (" + m.Year + ")";

            Line(into, "games", spell.Games.ToString());
            if (seasons.Count > 0)
            {
                SeasonRecord best = seasons[0];
                int points = 0;
                foreach (SeasonRecord r in seasons)
                {
                    if (r.Level < best.Level || (r.Level == best.Level && r.Position < best.Position))
                        best = r;
                    points = Math.Max(points, r.Points);
                }
                Line(into, "best-position", best.Position + "º · " + CareerUi.DivisionName(career.Content, best.Level));
                Line(into, "most-points", points.ToString());
            }
            if (spell.ClubId == career.State.ClubId && !spell.Ended)
            {
                int goals = 0, clean = 0;
                foreach (Fixture f in ThisSeason(spell.ClubId))
                {
                    bool home = f.Home == spell.ClubId;
                    goals += home ? f.HomeGoals : f.AwayGoals;
                    clean += (home ? f.AwayGoals : f.HomeGoals) == 0 ? 1 : 0;
                }
                Line(into, "season-goals", goals.ToString());
                Line(into, "season-clean-sheets", clean.ToString());
                if (career.State.ResultStreak > 0)
                    Line(into, "streak", career.State.ResultStreak.ToString());
            }
            if (spell.BestWin.OpponentId >= 0)
                Own("Maior vitória", Mark(spell.BestWin));
            if (spell.WorstLoss.OpponentId >= 0)
                Own("Pior derrota", Mark(spell.WorstLoss));
            Own("Vitórias em fila", spell.BestWinRun.ToString());
            Own("Jogos sem perder", spell.BestUnbeaten.ToString());
            if (spell.ScorerId >= 0)
                Own("Artilheiro", career.Content.Base.GetPlayer(spell.ScorerId).Name + " · " + spell.ScorerGoals + " em " + spell.ScorerYear);
        }

        private IEnumerable<Fixture> ThisSeason(int clubId)
        {
            int level = career.LevelOf(clubId);
            if (level == 0)
                yield break;
            foreach (Fixture f in career.State.Divisions[level - 1].Fixtures)
            {
                if (f.Played && (f.Home == clubId || f.Away == clubId))
                    yield return f;
            }
        }

        private void Cuttings()
        {
            var list = new ScrollView { horizontalScrollerVisibility = ScrollerVisibility.Hidden };
            list.AddToClassList("gallery-side");
            list.AddToClassList("arrive");
            var grid = Ui.Element("cuttings");
            List<Clipping> kept = career.State.Clippings;
            for (int i = kept.Count - 1; i >= 0; i--)
            {
                Clipping page = kept[i];
                (string headline, _) = Paper.Story(career.Content, page, career.State.CoachName);
                Button cutting = CareerUi.Holder(app,
                    () => app.Push(new NewspaperView(app, career, page, () => app.Pop())), "btn cutting",
                    Ui.Text(CareerUi.Date(page.Date), "semi"),
                    Ui.Text(headline, "bold t24 cutting-title"));
                cutting.name = "cutting-" + i;
                grid.Add(cutting);
            }
            if (kept.Count == 0)
                Note(grid, Paper.EmptyShelf("cutouts", career.State.History.Count));
            list.Add(grid);
            body.Add(list);
        }
    }
}
