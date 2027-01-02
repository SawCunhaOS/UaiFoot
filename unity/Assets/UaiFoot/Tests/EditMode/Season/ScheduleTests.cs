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
    }
}
