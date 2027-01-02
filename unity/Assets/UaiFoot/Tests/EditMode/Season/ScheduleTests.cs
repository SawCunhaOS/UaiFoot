using System;
using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class ScheduleTests
    {
        [Test]
        public void EverySeed_NineteenRounds_EveryPairOnce_NineOrTenAtHome()
        {
            for (ulong seed = 1; seed <= 50; seed++)
            {
                Career career = TestFiles.NewCareer(seed, 52);
                foreach (DivisionState division in career.State.Divisions)
                {
                    var pairs = new HashSet<(int, int)>();
                    var home = division.ClubIds.ToDictionary(c => c, c => 0);
                    for (int round = 1; round <= 19; round++)
                    {
                        IReadOnlyList<Fixture> games = career.Round(division.Level, round);
                        Assert.AreEqual(10, games.Count);
                        CollectionAssert.AreEquivalent(division.ClubIds, games.SelectMany(f => new[] { f.Home, f.Away }));
                        foreach (Fixture f in games)
                        {
                            Assert.IsTrue(pairs.Add((Math.Min(f.Home, f.Away), Math.Max(f.Home, f.Away))), "seed " + seed);
                            home[f.Home]++;
                        }
                    }
                    Assert.AreEqual(190, pairs.Count);
                    Assert.IsTrue(home.Values.All(h => h == 9 || h == 10), "seed " + seed);
                }
                Assert.AreEqual(570, career.State.Divisions.SelectMany(d => d.Fixtures).Select(f => f.Id).Distinct().Count());
            }
        }

        [Test]
        public void Season2027_FallsOnTheDaysOfTheDesign()
        {
            Career career = TestFiles.NewCareer(1, 52);
            Assert.AreEqual(20912, career.Round(1, 1)[0].Date);
            Assert.AreEqual(21006, career.Round(1, 18)[0].Date);
            Assert.AreEqual(21010, career.Round(3, 19)[0].Date);
            Assert.AreEqual(20906, career.State.Date);
            int[] dates = Schedule.Dates(2027, 19);
            Assert.AreEqual(15, dates.Count(d => Schedule.DayOfWeek(d) == DayOfWeek.Sunday));
            Assert.AreEqual(4, dates.Count(d => Schedule.DayOfWeek(d) == DayOfWeek.Wednesday));
            CollectionAssert.IsOrdered(dates);
        }

        [Test]
        public void Cups2027_FallOnTheDaysOfTheDesign()
        {
            CupRules rules = TestFiles.WithCups.Cups;
            int Day(int month, int day) => (int)(new DateTime(2027, month, day) - new DateTime(1970, 1, 1)).TotalDays;

            Assert.AreEqual(Day(3, 18), Schedule.StartOf(2027, rules));
            CollectionAssert.AreEqual(new[] { Day(3, 24), Day(3, 28), Day(3, 31) }, Schedule.CupDates(2027, rules, Cup.State));
            CollectionAssert.AreEqual(new[] { Day(4, 14), Day(4, 28), Day(5, 12), Day(6, 2), Day(6, 23), Day(7, 14) },
                Schedule.CupDates(2027, rules, Cup.National));
            Assert.AreEqual(Schedule.Dates(2027, 19)[0] - 6, Schedule.StartOf(2027, null));
        }

        [Test]
        public void ThirtyYears_NobodyPlaysWithLessThanThreeDaysInBetween()
        {
            CupRules rules = TestFiles.WithCups.Cups;
            for (int year = 2027; year <= 2056; year++)
            {
                // the worst case: a club alive in everything
                int[] dates = Schedule.Dates(year, 19).Concat(Schedule.CupDates(year, rules, Cup.State))
                    .Concat(Schedule.CupDates(year, rules, Cup.National)).OrderBy(d => d).ToArray();
                for (int i = 1; i < dates.Length; i++)
                {
                    Assert.GreaterOrEqual(dates[i] - dates[i - 1], 3, year + ", match " + i);
                }
                Assert.Less(Schedule.StartOf(year, rules), dates[0]);
            }
        }

        [Test]
        public void TwoTurns_MirrorTheFirst()
        {
            int[] clubs = Enumerable.Range(0, 20).ToArray();
            var rounds = Schedule.Rounds(clubs, 2, SeedTree.Stream(1, 40, 1, 0, 1, null));
            Assert.AreEqual(38, rounds.Count);
            for (int r = 0; r < 19; r++)
            {
                CollectionAssert.AreEqual(rounds[r].Select(g => (g.Away, g.Home)), rounds[r + 19]);
            }
            CollectionAssert.IsOrdered(Schedule.Dates(2027, 38));
            Assert.AreEqual(38, Schedule.Dates(2027, 38).Distinct().Count());
        }

        [Test]
        public void TheDraw_ChangesWithTheSeed()
        {
            string Draw(ulong seed) => string.Join(",", TestFiles.NewCareer(seed, 52).Round(1, 1).Select(f => f.Home + "x" + f.Away));
            Assert.AreEqual(Draw(7), Draw(7));
            Assert.AreNotEqual(Draw(7), Draw(8));
        }

        [Test]
        public void From2027To2056_NoClubPlaysTwiceInLessThanThreeDays()
        {
            CupRules cups = TestFiles.Everything.Cups;
            for (int year = 2027; year <= 2056; year++)
            {
                int[] league = Schedule.Dates(year, 19);
                int[] national = Schedule.CupDates(year, cups, Cup.National);
                // a year with the state cup has no continental one, and the other way round
                foreach (int[] extra in new[]
                    { Schedule.CupDates(year, cups, Cup.State), Schedule.CupDates(year, TestFiles.Everything.ContinentalRules) })
                {
                    int[] all = league.Concat(national).Concat(extra).OrderBy(d => d).ToArray();
                    for (int i = 1; i < all.Length; i++)
                    {
                        Assert.GreaterOrEqual(all[i] - all[i - 1], 3, "year " + year);
                    }
                }
            }
        }
    }
}
