using System;
using System.Collections.Generic;
using UaiFoot.Core;

namespace UaiFoot.Game
{
    /// <summary>
    /// The records of a career, or of the time at one club, out of what the save keeps (spells and seasons). For the
    /// records tab (E07-02). The records of the three divisions are not kept by the engine yet.
    /// </summary>
    public sealed class CareerRecords
    {
        public int Games, Wins, Draws, Losses, Titles, Promotions, BestWinRun, BestUnbeaten;
        /// <summary>Null while there is none.</summary>
        public MatchMark BestWin, WorstLoss;
        /// <summary>Most goals of one player in one season; -1 = nobody yet.</summary>
        public int ScorerId = -1, ScorerGoals, ScorerYear;
        /// <summary>As he was called that day.</summary>
        public string ScorerName;
        /// <summary>The highest finish of a season seen to its end; null before the first.</summary>
        public SeasonRecord BestSeason;

        /// <param name="clubId">Only what happened at that club; -1 for the whole career.</param>
        public static CareerRecords Of(CareerState state, int clubId = -1)
        {
            var records = new CareerRecords();
            foreach (Spell spell in state.Spells)
            {
                if (clubId >= 0 && spell.ClubId != clubId)
                    continue;
                records.Games += spell.Games;
                records.Wins += spell.Wins;
                records.Draws += spell.Draws;
                records.Losses += spell.Losses;
                records.BestWinRun = Math.Max(records.BestWinRun, spell.BestWinRun);
                records.BestUnbeaten = Math.Max(records.BestUnbeaten, spell.BestUnbeaten);
                if (Wider(spell.BestWin, records.BestWin))
                    records.BestWin = spell.BestWin;
                if (Wider(spell.WorstLoss, records.WorstLoss))
                    records.WorstLoss = spell.WorstLoss;
                if (spell.ScorerId >= 0 && spell.ScorerGoals > records.ScorerGoals)
                {
                    records.ScorerId = spell.ScorerId;
                    records.ScorerName = spell.ScorerName;
                    records.ScorerGoals = spell.ScorerGoals;
                    records.ScorerYear = spell.ScorerYear;
                }
            }
            foreach (SeasonRecord season in state.History)
            {
                if (clubId >= 0 && season.ClubId != clubId)
                    continue;
                records.Titles += season.Champion ? 1 : 0;
                records.Promotions += season.Promoted ? 1 : 0;
                if (!season.Sacked && Higher(season, records.BestSeason))
                    records.BestSeason = season;
            }
            return records;
        }

        private const int RemarkableApps = 15, Wall = 11, DebutWorth = 20, LongSeasons = 3;

        /// <summary>
        /// Who marked the career, at most eleven: matches, two a goal and twenty for who started with the user, adding up
        /// the stays; with each, the first fact about him that holds.
        /// </summary>
        public static List<Remarkable> Remarkables(CareerState state)
        {
            var byFile = new Dictionary<(int, int), Remarkable>();
            var all = new List<Remarkable>();
            foreach (Legend stay in state.Legends)
            {
                if (!byFile.TryGetValue((stay.PlayerId, stay.Generation), out Remarkable one))
                {
                    byFile.Add((stay.PlayerId, stay.Generation),
                        one = new Remarkable { Main = stay, FromYear = stay.FromYear, ToYear = stay.ToYear });
                    all.Add(one);
                }
                else if (stay.Apps > one.Main.Apps)
                {
                    one.Main = stay;
                }
                one.Apps += stay.Apps;
                one.Goals += stay.Goals;
                one.FromYear = Math.Min(one.FromYear, stay.FromYear);
                one.ToYear = Math.Max(one.ToYear, stay.ToYear);
            }
            int goals = 0, apps = 0;
            foreach (Remarkable one in all)
            {
                goals = Math.Max(goals, one.Goals);
                apps = Math.Max(apps, one.Apps);
            }
            Memory About(Remarkable one, MemoryKind kind) => state.Memories?.Find(
                m => m.Kind == kind && m.PlayerId == one.Main.PlayerId && m.PlayerName == one.Main.Name);
            int Score(Remarkable one) =>
                one.Apps + 2 * one.Goals + (About(one, MemoryKind.YouthDebut) != null ? DebutWorth : 0);

            all.RemoveAll(one => one.Apps < RemarkableApps);
            all.Sort((a, b) => Score(a) != Score(b) ? Score(b).CompareTo(Score(a))
                : a.Apps != b.Apps ? b.Apps.CompareTo(a.Apps) : a.Main.PlayerId.CompareTo(b.Main.PlayerId));
            if (all.Count > Wall)
                all.RemoveRange(Wall, all.Count - Wall);

            foreach (Remarkable one in all)
            {
                ExCoach coach = state.Coaches?.Find(
                    c => c.PlayerId == one.Main.PlayerId && c.Generation == one.Main.Generation);
                Memory debut = About(one, MemoryKind.YouthDebut), sold = About(one, MemoryKind.Sold);
                one.OtherClubId = -1;
                if (coach != null)
                    (one.Why, one.Year, one.OtherClubId) = (RemarkableWhy.Coach, coach.Since, coach.ClubId);
                else if (debut != null)
                    (one.Why, one.Year) = (RemarkableWhy.Kid, debut.Year);
                else if (goals > 0 && one.Goals == goals)
                    one.Why = RemarkableWhy.TopScorer;
                else if (one.Apps == apps)
                    one.Why = RemarkableWhy.MostApps;
                else if (sold != null)
                    (one.Why, one.Year, one.OtherClubId) = (RemarkableWhy.Sold, sold.Year, sold.OtherClubId);
                else
                    one.Why = one.ToYear - one.FromYear + 1 >= LongSeasons ? RemarkableWhy.Long : RemarkableWhy.Any;
            }
            return all;
        }

        /// <summary>The records of each division since the career began; empty before a year is closed.</summary>
        public static List<DivisionRecords> Divisions(CareerState state)
        {
            var all = new List<DivisionRecords>();
            if (state.Leagues == null)
                return all;
            for (int level = 1; level <= 3; level++)
            {
                List<LeagueSummary> years = state.Leagues.FindAll(l => l.Level == level);
                if (years.Count == 0)
                    continue;
                var records = new DivisionRecords { Level = level };
                var titles = new Dictionary<int, int>();
                foreach (LeagueSummary year in years)
                {
                    titles.TryGetValue(year.ChampionId, out int count);
                    titles[year.ChampionId] = ++count;
                    // who got there first stays on a tie
                    if (count > records.MostTitles)
                        (records.MostTitlesClubId, records.MostTitles) = (year.ChampionId, count);
                    if (year.Points > records.BestPoints)
                        (records.BestPointsClubId, records.BestPoints, records.BestPointsYear) =
                            (year.ChampionId, year.Points, year.Year);
                    if (year.ScorerGoals > records.ScorerGoals)
                        (records.ScorerName, records.ScorerGoals, records.ScorerYear) =
                            (year.ScorerName, year.ScorerGoals, year.Year);
                }
                all.Add(records);
            }
            return all;
        }

        /// <summary>The cups won, oldest first; the save keeps the last tie of each, and a won one is the title.</summary>
        public static List<CupRecord> CupsWon(CareerState state, int clubId = -1) =>
            state.CupHistory.FindAll(r => r.Won && (clubId < 0 || r.ClubId == clubId));

        public static string CupTitle(CupRecord record) =>
            record.Cup == Cup.State ? $"Campeão do {CupUi.Name(record.Cup)} ({record.State})" : "Campeão da " + CupUi.Name(record.Cup);

        // by the margin, then by the goals of the side that scored more; the first one stays on a tie
        private static bool Wider(MatchMark mark, MatchMark old)
        {
            if (mark == null || mark.OpponentId < 0)
                return false;
            if (old == null)
                return true;
            int margin = Math.Abs(mark.GoalsFor - mark.GoalsAgainst), before = Math.Abs(old.GoalsFor - old.GoalsAgainst);
            return margin > before
                || (margin == before && Math.Max(mark.GoalsFor, mark.GoalsAgainst) > Math.Max(old.GoalsFor, old.GoalsAgainst));
        }

        // level 1 is the top division
        private static bool Higher(SeasonRecord season, SeasonRecord old) =>
            old == null || season.Level < old.Level
            || (season.Level == old.Level && (season.Position < old.Position
                || (season.Position == old.Position && season.Points > old.Points)));
    }

    /// <summary>A player who marked the user's career, adding up his stays; Main is the longest one.</summary>
    public sealed class Remarkable
    {
        public Legend Main;
        public int Apps, Goals, FromYear, ToYear;
        public RemarkableWhy Why;
        public int Year, OtherClubId;
    }

    public enum RemarkableWhy { Coach, Kid, TopScorer, MostApps, Sold, Long, Any }

    public sealed class DivisionRecords
    {
        public int Level, MostTitlesClubId, MostTitles, BestPointsClubId, BestPoints, BestPointsYear, ScorerGoals, ScorerYear;
        public string ScorerName;
    }
}
