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
