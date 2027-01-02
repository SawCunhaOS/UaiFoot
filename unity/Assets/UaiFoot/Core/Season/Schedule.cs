// Fixtures by the circle method with Berger's home and away (crates/core/src/competitions/league.rs) and the dates
// of the season (docs/design/season.md, "Calendário").
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    internal static class Schedule
    {
        private static readonly DateTime Epoch = new DateTime(1970, 1, 1);

        /// <summary>The Sundays (counting from 1) followed by a Wednesday round.</summary>
        private static bool MidweekAfter(int sunday) => sunday % 15 == 3 || sunday % 15 == 7 || sunday % 15 == 11 || sunday % 15 == 14;

        public static int Day(int year, int month, int day) => (new DateTime(year, month, day) - Epoch).Days;

        public static DayOfWeek DayOfWeek(int date) => Epoch.AddDays(date).DayOfWeek;

        /// <summary>One date per round: Sundays from the first of April, with the four midweek rounds.</summary>
        public static int[] Dates(int year, int rounds)
        {
            int april = Day(year, 4, 1);
            int sunday = april + (7 - (int)DayOfWeek(april)) % 7;
            var dates = new int[rounds];
            for (int round = 0, count = 1; round < rounds; count++, sunday += 7)
            {
                dates[round++] = sunday;
                if (MidweekAfter(count) && round < rounds)
                {
                    dates[round++] = sunday + 3;
                }
            }
            return dates;
        }

        /// <summary>The dates of a cup, one per phase, all counted from the first league Sunday.</summary>
        public static int[] CupDates(int year, CupRules rules, Cup cup)
        {
            int sunday = Dates(year, 1)[0];
            bool state = cup == Cup.State;
            int[] days = state ? rules.State.Days : rules.National.Days;
            var dates = new int[days.Length];
            for (int i = 0; i < days.Length; i++)
            {
                // the national cup: the Wednesday after that league Sunday
                dates[i] = state ? sunday - days[i] : sunday + 7 * (days[i] - 1) + 3;
            }
            return dates;
        }

        /// <summary>The Wednesdays of the continental cup, one per phase.</summary>
        public static int[] CupDates(int year, ContinentalRules rules)
        {
            int sunday = Dates(year, 1)[0];
            return Array.ConvertAll(rules.AfterSunday, s => sunday + 7 * (s - 1) + 3);
        }

        /// <summary>The first day of the year.</summary>
        public static int StartOf(int year, CupRules rules) => Dates(year, 1)[0] - (rules?.StartDaysBefore ?? PreseasonDays);

        private const int PreseasonDays = 6;

        /// <summary>
        /// The rounds of a league with an even number of clubs. The order of the clubs and who hosts first are drawn;
        /// home and away of a club differ by one at most. The second turn mirrors the first.
        /// </summary>
        public static List<(int Home, int Away)[]> Rounds(IReadOnlyList<int> clubs, int turns, ChaCha8Rng rng)
        {
            int n = clubs.Count;
            if (n < 2 || n % 2 != 0 || turns < 1 || turns > 2)
            {
                throw new ArgumentException("An even number of clubs and one or two turns.");
            }
            var order = new int[n];
            for (int i = 0; i < n; i++)
            {
                order[i] = clubs[i];
            }
            for (int i = n - 1; i > 0; i--)
            {
                int j = (int)rng.Below((uint)i + 1);
                (order[i], order[j]) = (order[j], order[i]);
            }
            bool invert = rng.Below(2) == 1;
            int m = n - 1;
            var rounds = new List<(int, int)[]>(m * turns);
            for (int r = 0; r < m; r++)
            {
                var games = new (int, int)[n / 2];
                for (int k = 0; k < n / 2; k++)
                {
                    // the club at index m stays, the others turn: home alternates with the distance k, and for the
                    // fixed club with the round
                    (int a, int b, bool aHosts) = k == 0 ? (r, m, r % 2 == 0) : ((r + k) % m, (r + m - k) % m, k % 2 != 0);
                    games[k] = aHosts != invert ? (order[a], order[b]) : (order[b], order[a]);
                }
                rounds.Add(games);
            }
            for (int r = 0; r < m && turns == 2; r++)
            {
                rounds.Add(Array.ConvertAll(rounds[r], g => (g.Item2, g.Item1)));
            }
            return rounds;
        }
    }
}
