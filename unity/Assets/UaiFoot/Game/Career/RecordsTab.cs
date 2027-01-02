using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// The records (E07-02): of the club, of the career and of the three divisions. What was set in the last closed year
    /// carries the badge, which blinks three times on the first visit.
    /// </summary>
    public sealed class RecordsTab : VisualElement
    {
        private const int Blinks = 3;

        // once for each year of each career, while the game is open
        private static readonly HashSet<string> seen = new HashSet<string>();

        private readonly App app;
        private readonly Career career;
        private readonly ScrollView list = new ScrollView { horizontalScrollerVisibility = ScrollerVisibility.Hidden };
        private readonly List<Button> parts = new List<Button>();
        private readonly List<SeasonStrip> badges = new List<SeasonStrip>();
        private readonly int closed;
        private readonly bool first;
        private float time;

        public RecordsTab(App app, Career career)
        {
            this.app = app;
            this.career = career;
            styleSheets.Add(Resources.Load<StyleSheet>("UI/HallStyle"));
            AddToClassList("records");
            AddToClassList("arrive");
            List<SeasonRecord> history = career.State.History;
            closed = history.Count > 0 ? history[history.Count - 1].Year : 0;
            first = seen.Add(career.State.Seed + ":" + closed);
            var buttons = Ui.Element("row records-parts");
            string[] ids = { "club", "career", "series" }, names = { "Clube", "Carreira", "Séries" };
            for (int i = 0; i < ids.Length; i++)
            {
                int part = i;
                Button button = CareerUi.Button(app, names[i], () => Show(part), null, "records-" + ids[i]);
                Ui.Markable(button);
                parts.Add(button);
                buttons.Add(button);
            }
            Add(buttons);
            var panel = Ui.Element("panel records-panel", list);
            Add(panel);
            Show(0);
        }

        public void Tick(float dt)
        {
            time += dt;
            foreach (SeasonStrip badge in badges)
            {
                // three times through, then it rests
                if (first && !app.Still && time < Blinks * badge.Duration)
                    badge.Loop(time);
                else
                    badge.Frame(0);
            }
        }

        private void Show(int part)
        {
            for (int i = 0; i < parts.Count; i++)
            {
                parts[i].EnableInClassList("btn-on", i == part);
                parts[i].MarkDirtyRepaint();
            }
            list.Clear();
            badges.Clear();
            if (part == 2)
                Series();
            else
                Own(part == 0 ? ClubId() : -1, part == 0);
            PixelType.ApplyAll(list);
        }

        // the club of the spell still being told
        private int ClubId() => career.Spell?.ClubId ?? career.State.ClubId;

        private string Team(int id) => career.Content.Base.GetClub(id).Name;

        private void Empty(string words)
        {
            VisualElement picture = SeasonArt.Picture("empty/records", Art.Pixel);
            if (picture != null)
                list.Add(Ui.Element("records-empty", picture));
            list.Add(Ui.Text(words, "semi t24 records-none"));
        }

        private void Line(string name, string value, string with = "", int year = 0)
        {
            var badge = Ui.Element("records-badge");
            if (year != 0 && year == closed && SeasonArt.Picture("career/record-badge", 2) is SeasonStrip strip)
            {
                badge.Add(strip);
                badges.Add(strip);
            }
            list.Add(Ui.Element(list.childCount % 2 == 0 ? "records-line" : "records-line zebra",
                badge,
                Ui.Text(name, "t24 one-line records-name"),
                Ui.Text(value, "bold t24 one-line records-value"),
                Ui.Text(with, "one-line records-with")));
        }

        private void Own(int clubId, bool club)
        {
            CareerState state = career.State;
            CareerRecords records = CareerRecords.Of(state, clubId);
            if (records.Games == 0 || (club && clubId < 0))
            {
                Empty("O livro está em branco. O primeiro jogo escreve a primeira linha.");
                return;
            }
            string Mark(MatchMark m) => m.GoalsFor + " x " + m.GoalsAgainst;
            string Against(MatchMark m) => "contra " + Team(m.OpponentId) + ", " + m.Year;

            Line("Jogos", records.Games.ToString());
            Line("Vitórias", records.Wins.ToString());
            Line("Títulos", (records.Titles + CareerRecords.CupsWon(state, clubId).Count).ToString());
            Line("Acessos", records.Promotions.ToString());
            SeasonRecord best = records.BestSeason;
            if (best != null)
                Line("Melhor campanha", best.Position + "º · " + CareerUi.DivisionName(career.Content, best.Level),
                    Team(best.ClubId) + ", " + best.Year, best.Year);
            if (records.BestWin != null)
                Line("Maior vitória", Mark(records.BestWin), Against(records.BestWin), records.BestWin.Year);
            if (records.WorstLoss != null)
                Line("Pior derrota", Mark(records.WorstLoss), Against(records.WorstLoss), records.WorstLoss.Year);
            Line("Vitórias seguidas", records.BestWinRun.ToString());
            Line("Jogos sem perder", records.BestUnbeaten.ToString());
            if (records.ScorerId >= 0)
                Line("Artilheiro de um ano", records.ScorerGoals + " gols", records.ScorerName + ", " + records.ScorerYear,
                    records.ScorerYear);
        }

        private void Series()
        {
            List<DivisionRecords> all = CareerRecords.Divisions(career.State);
            if (all.Count == 0)
            {
                Empty("Nenhum campeonato acabou ainda.");
                return;
            }
            foreach (DivisionRecords records in all)
            {
                list.Add(Ui.Text(CareerUi.DivisionName(career.Content, records.Level), "bold t24 records-head"));
                Line("Mais títulos", records.MostTitles.ToString(), Team(records.MostTitlesClubId));
                Line("Campeão com mais pontos", records.BestPoints.ToString(),
                    Team(records.BestPointsClubId) + ", " + records.BestPointsYear, records.BestPointsYear);
                if (records.ScorerName != null)
                    Line("Maior artilheiro", records.ScorerGoals + " gols", records.ScorerName + ", " + records.ScorerYear,
                        records.ScorerYear);
            }
        }
    }
}
