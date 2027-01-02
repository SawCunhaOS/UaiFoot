using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The way to a cup (E05-01 and E05-03): the list of a big phase, the bracket from the last sixteen on.</summary>
    public sealed class CupView : CareerScreen
    {
        private const float Margin = 12f, Width = 1288f - 2f * Margin, Top = 32f, Height = 596f, Card = 64f, ContinentalCard = 72f, SlideTime = 0.3f;

        // ties already seen played: a winner slides into the next column only the first time
        private static readonly HashSet<int> seen = new HashSet<int>();
        private static Career seenCareer;

        private readonly Cup kind;
        private readonly CupState cup;
        private readonly VisualElement body;
        private readonly List<(VisualElement Row, float From)> arrivals = new List<(VisualElement, float)>();
        private bool showGroups;
        private Button swap;

        public override VisualElement FirstFocus =>
            Root.Q<Button>("cup-tab-" + CupUi.Key(kind)) ?? base.FirstFocus;

        public CupView(App app, Cup cup) : base(app, CareerPage.League, "Cup")
        {
            kind = cup;
            this.cup = Career.FindCup(cup);
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/CupStyle"));
            if (cup == Cup.Continental)
                Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/ContinentStyle"));
            Content.Insert(0, CupTabs.Build(app, cup == Cup.State ? CupTab.State
                : cup == Cup.Continental ? CupTab.Continental : CupTab.National));
            if (!ReferenceEquals(seenCareer, Career))
            {
                seenCareer = Career;
                seen.Clear();
            }
            body = Get<VisualElement>("cup-body");
            Header(Get<VisualElement>("cup-header"));
            if (this.cup == null || this.cup.Phase == 0)
                Empty();
            else if (kind == Cup.Continental && (showGroups = Career.IsGroupPhase(kind, this.cup.Phase)))
                Groups();
            else if (kind == Cup.Continental)
                Bracket();
            else if ((Teams >> this.cup.Phase) > 8)
                List();
            else
                Bracket();
        }

        private int Teams => kind == Cup.State ? 8 : 64;
        private int Phases => Career.PhaseCount(kind);
        private int Games(int phase) => kind != Cup.Continental ? Teams >> phase : phase == Phases ? 1 : 2;

        public override void Enter()
        {
            Fx.Enter(Motion, body, 0);
            foreach ((VisualElement row, float from) in arrivals)
                Fx.Slide(Motion, row, from, 0f, SlideTime, 0.2f);
        }

        private void Header(VisualElement header)
        {
            header.Add(ApproachUi.Piece(CupUi.Icon(kind), 3));
            string name = CupUi.Name(kind) + (kind == Cup.State && !string.IsNullOrEmpty(cup?.State) ? " · " + cup.State : "");
            if (cup == null || cup.Phase == 0)
            {
                header.Add(Ui.Text(name, "j t36 one-line"));
                return;
            }
            int group = kind == Cup.Continental && Career.IsGroupPhase(kind, cup.Phase)
                ? Career.ContinentalGroupOf(Career.State.ClubId) : -1;
            header.Add(Ui.Text(name + " · " + (group >= 0 ? CupUi.GroupName(group) : CupUi.Phase(kind, cup.Phase)), "j t36 one-line"));
            Fixture mine = Career.UserTie(kind);
            string next = "";
            if (mine != null && !mine.Played)
            {
                int other = mine.Home == Career.State.ClubId ? mine.Away : mine.Home;
                next = "Próximo: " + CareerUi.ShortDate(mine.Date) + " · " + app.Data.GetClub(other).Name;
                int[] prizes = kind == Cup.Continental ? app.Content.ContinentalRules?.Prize
                    : (kind == Cup.State ? app.Content.Cups?.State : app.Content.Cups?.National)?.Prize;
                if (app.Content.Market != null && prizes != null && mine.Round <= prizes.Length)
                    next += (Career.IsGroupPhase(kind, mine.Round) ? " · vitória vale " : " · passar vale ")
                        + MarketUi.Money(prizes[mine.Round - 1]);
            }
            if (kind == Cup.Continental && Career.ContinentalGroupOf(Career.State.ClubId) < 0)
                next = "Três primeiros da Série A, ou a copa. Um deles é a porta.";
            header.Add(Ui.Text(next, "semi t24 cup-next one-line"));
            // once the groups are over both can be looked at
            if (kind == Cup.Continental && !Career.IsGroupPhase(kind, cup.Phase))
            {
                swap = CareerUi.Button(app, "Ver os grupos", Swap, "plain cup-swap", "cup-swap");
                header.Add(swap);
            }
            if (cup.ChampionId >= 0)
                header.Add(Ui.Text(cup.ChampionId == Career.State.ClubId ? "É campeão!"
                    : "Campeão: " + app.Data.GetClub(cup.ChampionId).Name, "badge bold t24 one-line cup-champion"));
            else if (!Career.AliveIn(kind) && WasIn())
            {
                // the drawing has its own words
                VisualElement banner = ApproachUi.Piece("cup/banner-out", 2);
                banner.AddToClassList("cup-banner");
                header.Add(banner);
            }
        }

        private bool WasIn() =>
            Array.Exists(cup.Ties, f => f.Home == Career.State.ClubId || f.Away == Career.State.ClubId);

        private void Empty() =>
            body.Add(Ui.Element("cup-empty",
                ApproachUi.Piece("empty/cup-draw", 4),
                Ui.Text("As bolinhas ainda estão no saco.", "semi t36")));

        // ---- the continent's groups, two by two, the user's first ----

        private void Swap()
        {
            showGroups = !showGroups;
            swap.text = showGroups ? "Ver a chave" : "Ver os grupos";
            body.Clear();
            arrivals.Clear();
            body.RemoveFromClassList("groups-body");
            body.AddToClassList("panel");
            if (showGroups)
                Groups();
            else
                Bracket();
            PixelType.ApplyAll(body);
        }

        private void Groups()
        {
            body.RemoveFromClassList("panel");
            body.AddToClassList("groups-body");
            var grid = Ui.Element("groups");
            body.Add(grid);
            int mine = Career.ContinentalGroupOf(Career.State.ClubId);
            var order = new List<int>();
            if (mine >= 0)
                order.Add(mine);
            for (int group = 0; group < ContinentalRules.Groups; group++)
            {
                if (group != mine)
                    order.Add(group);
            }
            foreach (int group in order)
                grid.Add(GroupPanel(group, group == mine));
        }

        private VisualElement GroupPanel(int group, bool mine)
        {
            var panel = Ui.Element("panel group");
            panel.name = "group-" + group;
            panel.Add(Ui.Text(CupUi.GroupName(group), "bold t24 group-title"));
            panel.Add(GroupRow("group-head", null, "Clube", "P", "V", "E", "D", "SG", ""));
            IReadOnlyList<TableRow> rows = Career.GroupTable(group);
            for (int i = 0; i < rows.Count; i++)
            {
                TableRow r = rows[i];
                // nobody leads before the first game
                bool leads = i == 0 && r.Played > 0;
                int difference = r.GoalsFor - r.GoalsAgainst;
                VisualElement line = GroupRow(leads ? "group-row group-leader" : "group-row", Badge(r.ClubId), ClubName(r.ClubId),
                    r.Points.ToString(), r.Wins.ToString(), r.Draws.ToString(), r.Losses.ToString(),
                    (difference > 0 ? "+" : "") + difference, leads ? "Passa" : "");
                line.EnableInClassList("group-mine", r.ClubId == Career.State.ClubId);
                panel.Add(line);
            }
            if (!mine)
                return panel;
            foreach (Fixture tie in cup.Ties)
            {
                if (Career.IsGroupPhase(Cup.Continental, tie.Round)
                    && (tie.Home == Career.State.ClubId || tie.Away == Career.State.ClubId))
                {
                    panel.Add(Ui.Element("group-game",
                        Ui.Text(CareerUi.ShortDate(tie.Date), "group-date"),
                        Ui.Text(ClubName(tie.Home), "group-home one-line"),
                        Ui.Text(CupUi.Score(tie), "bold group-score"),
                        Ui.Text(ClubName(tie.Away), "group-away one-line")));
                }
            }
            return panel;
        }

        private VisualElement Badge(int clubId)
        {
            if (!Career.IsForeign(clubId))
                return Ui.Crest(app.Data.GetClub(clubId), 1);
            return ApproachUi.Piece("continent/mini-" + Career.ForeignLeague(clubId), 1);
        }

        private static VisualElement GroupRow(string classes, VisualElement badge, params string[] cells)
        {
            var line = Ui.Element(classes);
            var mark = Ui.Element("group-badge");
            if (badge != null)
                mark.Add(badge);
            line.Add(mark);
            line.Add(Ui.Text(cells[0], "group-club one-line"));
            for (int i = 1; i < cells.Length - 1; i++)
                line.Add(Ui.Text(cells[i], "group-value"));
            line.Add(Ui.Text(cells[cells.Length - 1], "bold group-through"));
            return line;
        }

        // ---- a big phase: mine on top, everybody in two columns ----

        private void List()
        {
            IReadOnlyList<Fixture> ties = Career.Ties(kind, cup.Phase);
            Fixture mine = Career.UserTie(kind);
            if (mine != null && mine.Round == cup.Phase)
            {
                string steps = CupUi.Steps(Career, mine.Home == Career.State.ClubId ? mine.Away : mine.Home);
                var box = Ui.Element("cup-mine",
                    Ui.Text(ClubName(mine.Home) + "  " + CupUi.Score(mine) + "  " + ClubName(mine.Away), "j t36"),
                    Ui.Text(CareerUi.ShortDate(mine.Date) + (steps == null ? "" : " · " + steps), "semi t24"));
                body.Add(box);
            }
            var scroll = new ScrollView();
            scroll.AddToClassList("grow");
            var rows = Ui.Element("cup-list");
            foreach (Fixture tie in ties)
            {
                // a button, so that keyboard and gamepad can walk the list and scroll it
                Button row = CareerUi.Holder(app, () => { }, "btn cup-row",
                    Ui.Text(ClubName(tie.Home), "cup-row-home one-line"),
                    Ui.Text(CupUi.Score(tie), "bold cup-row-score one-line"),
                    Ui.Text(ClubName(tie.Away), "cup-row-away one-line"));
                row.name = "tie-" + tie.Id;
                row.RegisterCallback<FocusInEvent>(_ => scroll.ScrollTo(row));
                if (tie.Home == Career.State.ClubId || tie.Away == Career.State.ClubId)
                    row.AddToClassList("btn-on");
                rows.Add(row);
            }
            scroll.Add(rows);
            body.Add(scroll);
        }

        private string ClubName(int id) => app.Data.GetClub(id).Name;

        // ---- the bracket ----

        private void Bracket()
        {
            int first = kind == Cup.State ? 1 : kind == Cup.National ? 3 : Phases - 1;
            Fixture[][] columns = CupUi.Columns(cup, first, Phases);
            float width = kind == Cup.National ? 300f : 400f;
            float card = kind == Cup.Continental ? ContinentalCard : Card;
            float gap = (Width - columns.Length * width) / (columns.Length - 1);
            var area = Ui.Element("grow");
            area.style.marginLeft = area.style.marginRight = Margin;
            body.Add(area);
            for (int c = 0; c < columns.Length; c++)
            {
                int phase = first + c, games = Games(phase);
                float x = c * (width + gap), slot = Height / games;
                Label title = Ui.Text(CupUi.Phase(kind, phase), "bold t24 cup-column-title");
                title.style.left = x;
                title.style.width = width;
                area.Add(title);
                // the national cup draws each phase: who meets whom is unknown until then, so no lines yet
                if (kind == Cup.National && c > 0 && columns[c].Length == 0 && columns[c - 1].Length > 0)
                {
                    Label later = Ui.Text("Sai no sorteio", "semi cup-column-title cup-column-later");
                    later.style.left = x;
                    later.style.width = width;
                    area.Add(later);
                }
                for (int i = 0; i < games; i++)
                {
                    Fixture tie = i < columns[c].Length ? columns[c][i] : null;
                    float y = Top + slot * i + (slot - card) / 2f;
                    VisualElement box = CardOf(tie, x, y, width, phase == Phases, c > 0 ? width + gap : 0f);
                    box.style.height = card;
                    area.Add(box);
                    // the state's and the continent's brackets are fixed; the national one only once the next phase is drawn
                    if (c < columns.Length - 1 && (kind != Cup.National || columns[c + 1].Length > 0))
                        Join(area, tie, x + width, y + card / 2f, gap, Top + slot * 2f * (i / 2) + slot, i % 2 == 0);
                }
            }
            foreach (Fixture tie in cup.Ties)
            {
                if (tie.Played)
                    seen.Add(tie.Id);
            }
        }

        private VisualElement CardOf(Fixture tie, float x, float y, float width, bool final, float slideFrom)
        {
            var card = Ui.Element("cup-card");
            card.style.left = x;
            card.style.top = y;
            card.style.width = width;
            if (tie == null)
            {
                card.AddToClassList("cup-card-empty");
                return card;
            }
            bool mine = tie.Home == Career.State.ClubId || tie.Away == Career.State.ClubId;
            card.EnableInClassList("cup-card-user", mine);
            card.EnableInClassList("cup-card-champion", final && cup.ChampionId >= 0);
            foreach (bool home in new[] { true, false })
            {
                int club = home ? tie.Home : tie.Away;
                var side = Ui.Element("cup-side",
                    Ui.Text(ClubName(club), tie.Played && tie.Winner == club ? "bold cup-club one-line" : "cup-club one-line"),
                    Ui.Text(!tie.Played ? ""
                        : (home ? tie.HomeGoals : tie.AwayGoals)
                            + (tie.HomePens >= 0 ? " (" + (home ? tie.HomePens : tie.AwayPens) + ")" : ""), "bold cup-goals"));
                side.EnableInClassList("cup-side-mine", club == Career.State.ClubId);
                card.Add(side);
                if (slideFrom > 0f && !tie.Played && CameToday(club, tie.Round - 1))
                    arrivals.Add((side, -slideFrom));
            }
            return card;
        }

        // whether the game that took the club here has not been shown yet
        private bool CameToday(int club, int phase) =>
            Array.Exists(cup.Ties, f => f.Round == phase && f.Played && f.Winner == club && !seen.Contains(f.Id));

        private void Join(VisualElement area, Fixture tie, float x, float y, float gap, float to, bool upper)
        {
            bool mine = tie != null && tie.Played && tie.Winner == Career.State.ClubId;
            Line(area, mine, x, y - 2f, gap / 2f, 4f);
            Line(area, mine, x + gap / 2f - 2f, Mathf.Min(y, to), 4f, Mathf.Abs(to - y));
            if (upper || mine)
                Line(area, mine, x + gap / 2f, to - 2f, gap / 2f, 4f);
        }

        private static void Line(VisualElement area, bool mine, float x, float y, float width, float height)
        {
            var line = Ui.Element(mine ? "cup-line cup-line-mine" : "cup-line");
            line.style.left = x;
            line.style.top = y;
            line.style.width = width;
            line.style.height = height;
            area.Add(line);
        }
    }
}
