using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>Table, rounds and top scorers of a division.</summary>
    public sealed class LeagueView : CareerScreen
    {
        private const float RowHeight = 40f, SlideTime = 0.6f;
        private const int Rounds = 19, Movers = 4, ScorerCount = 15;
        private static readonly string[] Tabs = { "Tabela", "Rodadas", "Artilharia" };

        // where each club stood the last time its table was looked at: rows slide from there
        private static readonly Dictionary<int, Dictionary<int, int>> seen = new Dictionary<int, Dictionary<int, int>>();
        private static Career seenCareer;

        private readonly VisualElement tools, body;
        private readonly ScrollView list;
        private int tab, level, round;
        private bool entered;

        public override VisualElement FirstFocus => Root.Q<Button>("tab-" + tab) ?? base.FirstFocus;

        public LeagueView(App app, int tab = 0) : base(app, CareerPage.League, "League")
        {
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/LeagueStyle"));
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/ContinentStyle"));
            if (!ReferenceEquals(seenCareer, Career))
            {
                seenCareer = Career;
                seen.Clear();
            }
            this.tab = tab;
            level = Mathf.Max(1, Career.LevelOf(Career.State.ClubId));
            round = LastRound();
            if (Career.Cups.Count > 0)
                Content.Insert(0, CupTabs.Build(app, CupTab.League));
            tools = Get<VisualElement>("tools");
            body = Get<VisualElement>("head");
            list = Get<ScrollView>("list");
            Build();
        }

        // the last league round played, or the first: the next match of the career may be a cup tie
        private int LastRound()
        {
            int next = Rounds + 1;
            foreach (Fixture f in Career.State.Divisions[level - 1].Fixtures)
            {
                if (!f.Played && f.Round < next)
                    next = f.Round;
            }
            return Mathf.Clamp(next - 1, 1, Rounds);
        }

        public override void Enter()
        {
            entered = true;
            Fx.Enter(Motion, Get<VisualElement>("league-panel"), 0);
            if (tab == 0)
                SlideRows();
        }

        private void Build()
        {
            tools.Clear();
            var tabs = Ui.Element("tabs");
            for (int i = 0; i < Tabs.Length; i++)
            {
                int index = i;
                Button button = CareerUi.Button(app, Tabs[i], () => Change(() => this.tab = index), i == tab ? "tab tab-on" : "tab", "tab-" + i);
                tabs.Add(button);
            }
            tools.Add(tabs);
            var divisions = Ui.Element("row");
            foreach (DivisionInfo division in app.Content.Divisions)
            {
                int picked = division.Level;
                Button button = CareerUi.Button(app, division.Name, () => Change(() => level = picked), "plain", "level-" + division.Level);
                button.EnableInClassList("btn-on", division.Level == level);
                divisions.Add(button);
            }
            tools.Add(divisions);

            body.Clear();
            list.Clear();
            if (tab == 0)
                Table();
            else if (tab == 1)
                RoundList();
            else
                Scorers();
        }

        private void Change(System.Action change)
        {
            change();
            KeepFocus(Build);
            if (entered && tab == 0)
                SlideRows();
        }

        private void Table()
        {
            body.Add(Row("league-row league-head", "Pos.", "Clube", "Pts", "J", "V", "E", "D", "GP", "GC", "SG", ""));
            IReadOnlyList<TableRow> rows = Career.Table(level);
            bool started = rows.Count > 0 && rows[0].Played > 0;
            for (int i = 0; i < rows.Count; i++)
            {
                TableRow r = rows[i];
                Club club = app.Data.GetClub(r.ClubId);
                // promotion above Série A and the title below it are the same mark's other meaning
                string mark = level > 1 && i < Movers ? "Sobe" : level == 1 && i == 0 ? "Título" : i >= rows.Count - Movers ? "Cai" : "";
                int difference = r.GoalsFor - r.GoalsAgainst;
                VisualElement line = Row(i % 2 == 0 ? "league-row" : "league-row zebra",
                    r.Position + "º" + (r.ByLot && started ? "*" : ""), club.Name, r.Points.ToString(), r.Played.ToString(),
                    r.Wins.ToString(), r.Draws.ToString(), r.Losses.ToString(), r.GoalsFor.ToString(), r.GoalsAgainst.ToString(),
                    (difference > 0 ? "+" : "") + difference, mark);
                line.name = "club-row-" + r.ClubId;
                if (mark.Length > 0)
                    line.Q<Label>(className: "league-mark").AddToClassList(mark == "Cai" ? "mark-down" : "mark-up");
                if (r.ClubId == Career.State.ClubId)
                {
                    Ui.Paint(line, club);
                    line.Query<Label>().ForEach(label => label.style.color = Ui.On(Ui.Color(club.PrimaryColor)));
                    line.AddToClassList("mine");
                }
                list.Add(line);
                if (level == 1 && i == app.Content.ContinentalRules?.LeaguePlaces - 1)
                    list.Add(Ui.Element("league-continent", ApproachUi.Piece("continent/icon", 2),
                        Ui.Text("Vaga no Condor", "semi")));
            }
            if (started && new List<TableRow>(rows).Exists(r => r.ByLot))
                list.Add(Ui.Text("* Posição definida no sorteio.", "semi league-note"));
        }

        private static VisualElement Row(string classes, params string[] cells)
        {
            var line = Ui.Element(classes);
            line.Add(Ui.Text(cells[0], "league-pos bold"));
            line.Add(Ui.Text(cells[1], "league-club one-line semi"));
            line.Add(Ui.Text(cells[2], "league-value bold"));
            for (int i = 3; i < cells.Length - 1; i++)
                line.Add(Ui.Text(cells[i], "league-value"));
            line.Add(Ui.Text(cells[cells.Length - 1], "league-mark bold"));
            if (classes.Contains("league-head"))
                line.Query<Label>().ForEach(label => label.AddToClassList("on-dark"));
            return line;
        }

        private void SlideRows()
        {
            IReadOnlyList<TableRow> rows = Career.Table(level);
            seen.TryGetValue(level, out Dictionary<int, int> before);
            var now = new Dictionary<int, int>();
            for (int i = 0; i < rows.Count; i++)
            {
                int club = rows[i].ClubId;
                now[club] = i;
                VisualElement line = list.Q<VisualElement>("club-row-" + club);
                if (line == null)
                    continue;
                if (before != null && before.TryGetValue(club, out int old) && old != i)
                    Fx.Slide(Motion, line, 0f, (old - i) * RowHeight, SlideTime, 0.2f);
            }
            seen[level] = now;
            VisualElement mine = list.Q<VisualElement>(className: "mine");
            if (mine != null)
                list.schedule.Execute(() => list.ScrollTo(mine));
        }

        private void RoundList()
        {
            IReadOnlyList<Fixture> fixtures = Career.Round(level, round);
            var previous = CareerUi.Button(app, "Anterior", () => Change(() => round--), "plain", "round-previous");
            var following = CareerUi.Button(app, "Próxima", () => Change(() => round++), "plain", "round-next");
            previous.SetEnabled(round > 1);
            following.SetEnabled(round < Rounds);
            string date = fixtures.Count > 0 ? " · " + CareerUi.Date(fixtures[0].Date) : "";
            body.Add(Ui.Element("row", previous, Ui.Text(round + "ª rodada" + date, "bold t24 on-dark round-title"), following));
            foreach (Fixture fixture in fixtures)
                list.Add(CareerHomeView.ScoreLine(app, fixture, Career.State.ClubId));
        }

        private void Scorers()
        {
            body.Add(Ui.Element("league-row league-head",
                Ui.Text("Pos.", "league-pos on-dark"), Ui.Text("Jogador", "league-club on-dark"),
                Ui.Text("Clube", "league-club on-dark"), Ui.Text("Gols", "league-value on-dark")));
            IReadOnlyList<ScorerRow> rows = Career.Scorers(level, ScorerCount);
            if (rows.Count == 0)
            {
                list.Add(Ui.Text("Ninguém marcou ainda.", "bold t24 league-note"));
                return;
            }
            for (int i = 0; i < rows.Count; i++)
            {
                var line = Ui.Element(i % 2 == 0 ? "league-row" : "league-row zebra",
                    Ui.Text((i + 1) + "º", "league-pos bold"),
                    Ui.Text(app.Data.GetPlayer(rows[i].PlayerId).Name, "league-club one-line semi"),
                    Ui.Text(app.Data.GetClub(rows[i].ClubId).Name, "league-club one-line"),
                    Ui.Text(rows[i].Goals.ToString(), "league-value bold"));
                line.EnableInClassList("score-mine", rows[i].ClubId == Career.State.ClubId);
                list.Add(line);
            }
        }
    }
}
