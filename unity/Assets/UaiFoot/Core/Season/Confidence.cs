// The two bars and the goal of the board: pure sums of docs/design/season.md, "Confiança" and "Começar".
using System;

namespace UaiFoot.Core
{
    internal static class Confidence
    {
        /// <summary>How much the match was expected to be won, in percent: -50..50.</summary>
        public static int Favour(Tuning t, int strength, int other, bool home) =>
            Math.Max(-t.FavourLimit, Math.Min(t.FavourLimit,
                (strength - other) * t.FavourPerStrength + (home ? t.FavourHome : t.FavourAway)));

        /// <summary>+3 = three wins in a row, -2 = two defeats; a draw ends both.</summary>
        public static int Streak(int streak, int goalsFor, int goalsAgainst) =>
            goalsFor > goalsAgainst ? Math.Max(streak, 0) + 1 : goalsFor < goalsAgainst ? Math.Min(streak, 0) - 1 : 0;

        /// <param name="streak">With this result already counted.</param>
        /// <param name="clubId">Gives the profile of the board: patient, balanced or demanding.</param>
        public static int Board(Tuning t, int favour, int goalsFor, int goalsAgainst, int streak, bool derby, int clubId)
        {
            int delta = goalsFor > goalsAgainst ? t.BoardWin * (100 - favour) / 100
                : goalsFor == goalsAgainst ? -favour / t.BoardDrawDivisor
                : -t.BoardLoss * (100 + favour) / 100;
            delta = Extras(t, delta, t.BoardBigLoss, goalsAgainst - goalsFor, streak, derby);
            int profile = clubId % 3 == 0 ? t.BoardPatientPercent : clubId % 3 == 1 ? t.BoardBalancedPercent : t.BoardDemandingPercent;
            return delta * profile / 100;
        }

        public static int Crowd(Tuning t, int favour, int goalsFor, int goalsAgainst, int streak, bool derby)
        {
            int delta = goalsFor > goalsAgainst ? t.CrowdWin * (100 - favour) / 100
                : goalsFor == goalsAgainst ? -favour / t.CrowdDrawDivisor
                : -t.CrowdLoss * (100 + favour) / 100;
            return Extras(t, delta, t.CrowdBigLoss, goalsAgainst - goalsFor, streak, derby);
        }

        /// <summary>The worst position the board accepts, by the strength rank in the division.</summary>
        public static int Goal(Tuning t, int strengthRank) =>
            strengthRank <= t.GoalTopRank ? t.GoalTopPosition
            : strengthRank <= t.GoalMidRank ? t.GoalMidPosition
            : t.GoalLowPosition;

        private static int Extras(Tuning t, int delta, int bigLoss, int lostBy, int streak, bool derby)
        {
            if (lostBy >= t.BigLossGoals)
            {
                delta -= bigLoss;
            }
            if (Math.Abs(streak) >= t.StreakFrom)
            {
                delta += Math.Sign(streak) * t.StreakBonus;
            }
            return derby ? delta * t.DerbyMultiplier : delta;
        }
    }
}
