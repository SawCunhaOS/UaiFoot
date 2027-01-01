// From crates/core/src/match_sim/ratings.rs: post-match ratings in half stars, integer hundredths.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    internal sealed partial class MatchState
    {
        private static int RatingPoints(Performance p, int outcome, int condition, RatingTable t)
        {
            int sum = t.Base + (p.Strength - t.ReferenceStrength) / Math.Max(t.StrengthStep, 1) * t.AdjustmentPerStep;
            void Add(int count, int unit) => sum += Math.Max(short.MinValue, Math.Min(count * unit, short.MaxValue));
            Add(p.Goals, t.Goal);
            Add(p.Assists, t.Assist);
            Add(p.PenaltiesWon, t.PenaltyWon);
            Add(p.ShotsOnTarget, t.ShotOnTarget);
            Add(p.Tackles, t.Tackle);
            Add(p.Clearances, t.Clearance);
            Add(p.KeyPasses, t.KeyPass);
            Add(p.Crosses, t.Cross);
            Add(p.FoulsWon, t.FoulWon);
            Add(p.Saves, t.Save);
            if (p.Position == Position.Gol)
            {
                Add(p.Conceded, t.ConcededKeeper);
            }
            else if (p.Position == Position.Zag || p.Position == Position.Ld || p.Position == Position.Le || p.Position == Position.Ala)
            {
                Add(p.Conceded, t.ConcededDefender);
            }
            Add(p.PenaltiesMissed, t.PenaltyMissed);
            Add(p.Fouls, t.FoulMade);
            Add(p.Yellows, t.Yellow);
            Add(p.SentOff ? 1 : 0, t.SentOff);
            Add(p.OwnGoals, t.OwnGoal);
            Add(outcome > 0 ? 1 : 0, t.Win);
            Add(outcome < 0 ? 1 : 0, t.Defeat);
            Add(condition < t.LowConditionLimit ? 1 : 0, t.LowCondition);
            return sum;
        }

        /// <summary>Ratings of everyone who played, by id. Meaningful after the final whistle.</summary>
        public List<PlayerRating> Ratings()
        {
            RatingTable table = Data.RatingTable;
            var ratings = new List<PlayerRating>(Performances.Count);
            PlayerRating best = null;
            // sorted by player id: on a tie the lowest id stays as man of the match
            foreach (Performance p in Performances.Values)
            {
                var rating = new PlayerRating { PlayerId = p.Player, ClubId = p.Club, Goals = p.Goals, Assists = p.Assists };
                ratings.Add(rating);
                if (p.Minutes < table.MinMinutes && !p.HasPlay)
                {
                    continue;
                }
                int side = p.Club == Teams[0].Club ? 0 : p.Club == Teams[1].Club ? 1 : -1;
                int outcome = side < 0 ? 0 : Teams[side].Goals.CompareTo(Teams[1 - side].Goals);
                int condition = 100;
                if (Data.TryPlayer(p.Player, out Player player))
                {
                    int drop = Data.ConditionDrop(p.Minutes, player.Attributes[(int)Attr.Resistencia]);
                    condition = drop > 0 ? Math.Min(Math.Max(0, player.Condition - drop), 100) : player.Condition;
                }
                int minimum = Math.Max(50, Math.Min(table.Minimum, 1000));
                int maximum = Math.Max(minimum, Math.Min(table.Maximum, 1000));
                int points = Math.Max(minimum, Math.Min(RatingPoints(p, outcome, condition, table), maximum));
                rating.HalfStars = Math.Max(1, Math.Min((points + 25) / 50, 20));
                if (best == null || rating.HalfStars > best.HalfStars)
                {
                    best = rating;
                }
            }
            if (best != null)
            {
                best.IsManOfTheMatch = true;
            }
            return ratings;
        }
    }
}
