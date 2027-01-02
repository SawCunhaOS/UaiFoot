using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    public enum GalleryTab { Coach, Club, Records, Legends, Cuttings }

    /// <summary>
    /// The room with five corners, the whole screen of it: the coach (cups on the shelves, medals on the green board,
    /// details in a panel that opens on focus), the club of the current spell, the records, the wall of who marked the
    /// career and the cuttings of the paper.
    /// </summary>
    public sealed class GalleryView : ScreenView
    {
        private readonly Career career;
        private readonly Action back;
        private readonly VisualElement body, screen, head;
        private CoverStage room;
        private VisualElement detail;
        private readonly List<Button> tabs = new List<Button>();
        private readonly List<SeasonStrip> shining = new List<SeasonStrip>();
        private GalleryTab tab;
        private readonly Button retire;
        private Action<float> tick;

        public override VisualElement FirstFocus => tabs[(int)tab];

        public GalleryView(App app, Career career, Action back, GalleryTab open = GalleryTab.Coach) : base(app, "Stage")
        {
            this.career = career;
            this.back = back;
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Career"));
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Story"));
            screen = Get<VisualElement>("body");
            screen.AddToClassList("gallery");
            var top = Ui.Element("gallery-top");
            // the book is closed from the coach's own corner, and only of the career being played
            if (career == app.Career && career.State.Phase != CareerPhase.Retired && career.State.History.Count > 0)
            {
                retire = CareerUi.Button(app, career.CanRetire ? "Encerrar a carreira" : "Termine a temporada antes",
                    () => RetireView.Ask(app, Root), "gallery-retire", "gallery-retire");
                retire.SetEnabled(career.CanRetire);
                top.Add(retire);
            }
            string[] names = { "Técnico", "Clube", "Recordes", "Marcantes", "Recortes" };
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
            body.pickingMode = PickingMode.Ignore;
            screen.Add(body);
            screen.Add(top);
            // over the cabinet, the one place of the room with nothing of the player's on it
            head = Ui.Element("gallery-head");
            head.pickingMode = PickingMode.Ignore;
            screen.Add(head);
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
            tick?.Invoke(Mathf.Min(dt, 0.1f));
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
            tick = null;
            if (retire != null)
                retire.style.display = tab == GalleryTab.Coach ? DisplayStyle.Flex : DisplayStyle.None;
            head.Clear();
            head.Add(Ui.Text("Galeria", "story-plate j t48"));
            room?.RemoveFromHierarchy();
            // the board of medals is low and to the left: that corner of the drawing is the one kept
            room = new CoverStage("gallery/room", 0.33f, 1f);
            screen.Insert(0, room);
            if (tab == GalleryTab.Coach)
                Coach();
            else if (tab == GalleryTab.Club)
                ClubCorner();
            else if (tab == GalleryTab.Records)
            {
                Shade();
                var records = new RecordsTab(app, career);
                tick = records.Tick;
                body.Add(records);
            }
            else if (tab == GalleryTab.Legends)
            {
                Shade();
                var legends = new LegendsTab(app, career);
                tick = legends.Tick;
                body.Add(legends);
            }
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

        private static string CupArt(Cup cup) =>
            "gallery/trophy-" + (cup == Cup.State ? "estadual" : cup == Cup.Continental ? "continental" : "copa-nacional");

        private void Coach()
        {
            List<SeasonRecord> history = career.State.History;
            ArtStage stage = room.Stage;
            Shelves(stage, history, CareerRecords.CupsWon(career.State));
            // down on the carpet, in front of the spotlight
            var coach = stage.Stand("coach/coach-" + CoachFace.Of(career.State) + "-arms-up",
                stage.Point("spotlight", 400, 214) + new Vector2Int(0, 18), 3);
            if (coach != null)
                shining.Add(coach);
            detail = Detail("gallery-detail");
            detail.AddToClassList("hidden");
            Medals(stage);

            var count = Ui.Element("gallery-count", Ui.Text(career.State.Medals.Count + " de " + Enum.GetValues(typeof(Medal)).Length + " medalhas", "story-plate bold t24"));
            if (career.State.Medals.Count == 0)
                count.Add(Ui.Text(Paper.EmptyShelf("coach-medals", history.Count), "story-plate"));
            count.Add(CareerUi.Button(app, "Números", Numbers, null, "gallery-numbers"));
            head.Add(count);
            body.Add(detail);
        }

        private static VisualElement Detail(string classes)
        {
            var panel = new ScrollView { horizontalScrollerVisibility = ScrollerVisibility.Hidden };
            foreach (string name in classes.Split(' '))
                panel.AddToClassList(name);
            return panel;
        }

        private void Open()
        {
            detail.Clear();
            bool shut = detail.ClassListContains("hidden");
            detail.RemoveFromClassList("hidden");
            if (shut && detail.panel != null)
                Fx.Slide(Motion, detail, 480f, 0f, 0.2f);
        }

        private void Numbers()
        {
            List<SeasonRecord> history = career.State.History;
            Open();
            VisualElement cups = CareerUi.Card(detail, "Taças e acessos", null);
            foreach (SeasonRecord r in history)
            {
                if (r.Champion || r.Promoted)
                    cups.Add(Ui.Text(r.Year + " · " + (r.Champion ? "Campeão da " : "Acesso na ")
                        + CareerUi.DivisionName(career.Content, r.Level) + " · " + Team(r.ClubId).Name, "t24 gallery-note"));
            }
            foreach (CupRecord r in CareerRecords.CupsWon(career.State))
                Note(cups, r.Year + " · " + CareerRecords.CupTitle(r) + " · " + Team(r.ClubId).Name);
            if (cups.childCount == 0)
                Note(cups, Paper.EmptyShelf("coach-cups", history.Count));

            VisualElement numbers = CareerUi.Card(detail, "Números", null);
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
            Line(numbers, "titles", (history.FindAll(r => r.Champion).Count + CareerRecords.CupsWon(career.State).Count).ToString());
            Line(numbers, "promotions", history.FindAll(r => r.Promoted).Count.ToString());
            Line(numbers, "goals-met", history.FindAll(r => !r.Sacked && r.Position <= r.Goal).Count.ToString());
            Line(numbers, "sackings", history.FindAll(r => r.Sacked).Count.ToString());
            Line(numbers, "reputation", career.State.Reputation.ToString());
            PixelType.ApplyAll(detail);
        }

        // one cup per title on the shelves; a series or a cup never won shows its silhouette. The shelves are
        // filled in order and there are ten places, so the silhouettes are the ones left out of a full room.
        private void Shelves(ArtStage room, List<SeasonRecord> history, List<CupRecord> knockouts)
        {
            var cups = new List<(string Art, bool Won)>();
            foreach (CupRecord r in knockouts)
                cups.Add((CupArt(r.Cup), true));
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
            foreach (Cup kind in new[] { Cup.National, Cup.Continental, Cup.State })
            {
                if (!knockouts.Exists(r => r.Cup == kind))
                    cups.Add((CupArt(kind) + "-locked", false));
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

        // each medal on its own place of the green board
        private void Medals(ArtStage stage)
        {
            var places = SeasonArt.Find("gallery/room")?.Layout?["medals"] as Newtonsoft.Json.Linq.JArray;
            var medals = (Medal[])Enum.GetValues(typeof(Medal));
            for (int i = 0; i < medals.Length; i++)
            {
                Medal medal = medals[i];
                MedalState won = career.State.Medals.Find(m => m.Medal == medal);
                var words = Paper.Achievement(medal);
                string art = "gallery/medal-" + (won == null ? "locked" : Paper.Id(medal.ToString()));
                SeasonStrip picture = SeasonArt.Picture(art, stage.Scale);
                void Read()
                {
                    Open();
                    SeasonStrip close = SeasonArt.Picture(art + "-big", stage.Scale);
                    if (close != null)
                        detail.Add(Ui.Element("medal-big", close));
                    detail.Add(Ui.Text((string)words?["name"] ?? "", "bold t36 detail-line"));
                    detail.Add(Ui.Text(won == null ? "Ainda não" : CareerUi.Date(won.Date) + " · " + Team(won.ClubId).Name, "semi t24 detail-line"));
                    detail.Add(Ui.Text((string)words?["description"] ?? "", "t24 detail-line"));
                    PixelType.ApplyAll(detail);
                }
                Button button = CareerUi.Holder(app, Read, "medal",
                    picture ?? (VisualElement)Ui.Text(won == null ? "?" : "OK", "bold"));
                button.name = "medal-" + Paper.Id(medal.ToString());
                button.RegisterCallback<FocusInEvent>(_ => Read());
                button.RegisterCallback<PointerEnterEvent>(_ => Read());
                Vector2Int at = places != null && i < places.Count
                    ? new Vector2Int((int)places[i][0], (int)places[i][1])
                    : new Vector2Int(30 + i % 10 * 28, 208 + i / 10 * 28);
                button.style.width = button.style.height = 24 * stage.Scale;
                stage.Put(button, at.x, at.y);
            }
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

            var won = new List<SeasonRecord>();
            foreach (SeasonRecord r in seasons)
            {
                if (r.Champion)
                    won.Add(r);
            }
            List<CupRecord> knockouts = CareerRecords.CupsWon(career.State, clubId)
                .FindAll(r => spell == null || (r.Year >= spell.FromYear && r.Year <= spell.ToYear));
            Shelves(room.Stage, won, knockouts);

            VisualElement panel = Detail("gallery-detail gallery-club arrive");
            VisualElement shelf = CareerUi.Card(panel, "Taças no clube", club.Name);
            foreach (SeasonRecord r in won)
                Note(shelf, r.Year + " · Campeão da " + CareerUi.DivisionName(career.Content, r.Level));
            foreach (CupRecord r in knockouts)
                Note(shelf, r.Year + " · " + CareerRecords.CupTitle(r));
            if (won.Count == 0 && knockouts.Count == 0)
                Note(shelf, Paper.EmptyShelf("club-cups", clubId));

            List<VisualElement> plates = PlaqueWindow.Plates(career, career.State.Books?.Find(b => b.ClubId == clubId),
                p => spell == null || (p.Year >= spell.FromYear && p.Year <= spell.ToYear));
            if (plates.Count > 0)
            {
                Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/SponsorStyle"));
                VisualElement works = CareerUi.Card(panel, "Obras", null);
                foreach (VisualElement plate in plates)
                    works.Add(plate);
            }

            VisualElement records = CareerUi.Card(panel, "Recordes", null);
            if (spell == null || spell.Games == 0)
                Note(records, Paper.EmptyShelf("club-records", clubId));
            else
                Records(records, spell, seasons);

            VisualElement campaigns = CareerUi.Card(panel, "Campanhas", null);
            foreach (SeasonRecord r in seasons)
                Note(campaigns, r.Year + " · " + CareerUi.DivisionName(career.Content, r.Level) + " · " + r.Position + "º · "
                    + r.Points + " pontos" + (r.Champion ? " · campeão" : r.Promoted ? " · acesso" : r.Relegated ? " · queda" : "")
                    + (r.Sacked ? " · saída" : ""));
            if (seasons.Count == 0)
                Note(campaigns, Paper.EmptyShelf("club-campaigns", clubId));
            body.Add(panel);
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
                // the name of the day: the file may belong to somebody else by now
                Own("Artilheiro", spell.ScorerName + " · " + spell.ScorerGoals + " em " + spell.ScorerYear);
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

        private void Shade()
        {
            var shade = Ui.Element("cover shade");
            shade.pickingMode = PickingMode.Ignore;
            room.Add(shade);
        }

        private void Cuttings()
        {
            Shade();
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
