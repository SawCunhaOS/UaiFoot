using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class CupDayTests
    {
        private static Career NewCareer(ulong seed, int division = 2) =>
            Career.Start(TestFiles.WithCups, seed, "Téc. Uai", TestFiles.WithCups.Divisions[division].ClubIds[0]);

        private static void ToMatchDay(Career career)
        {
            for (int i = 0; i < 100 && career.AdvanceDay() != AdvanceStop.MatchDay; i++)
            {
            }
            Assert.AreEqual(career.State.Date, career.NextFixture.Date);
        }

        [Test]
        public void TheFirstMatchOfTheYear_IsACupTie_AndLeavesTheLeagueAlone()
        {
            Career career = NewCareer(5);
            ToMatchDay(career);
            Fixture tie = career.NextFixture;
            Assert.AreEqual(Cup.State, tie.Cup);
            Assert.AreEqual(0, tie.Level);
            var players = career.State.Players.Select(p => (p.Id, p.Yellows, p.Goals)).ToList();
            var job = (career.State.PressurePoints, career.State.GamesInCharge, career.State.Pressure, career.State.LastRound.Wages);

            RoundReport report = SeasonPlay.Round(career);

            Assert.IsTrue(tie.Played);
            Assert.GreaterOrEqual(tie.Winner, 0);
            Assert.AreEqual(tie.Winner == career.State.ClubId, report.Through);
            Assert.AreEqual(report.Through, career.AliveIn(Cup.State));
            Assert.IsTrue(career.State.Divisions.All(d => d.Fixtures.All(f => !f.Played)));
            CollectionAssert.AreEqual(players, career.State.Players.Select(p => (p.Id, p.Yellows, p.Goals)).ToList());
            Assert.AreEqual(job,
                (career.State.PressurePoints, career.State.GamesInCharge, career.State.Pressure, career.State.LastRound.Wages));
            Assert.AreEqual(CareerPhase.Preseason, career.State.Phase);
            Assert.LessOrEqual(career.State.Players.Sum(p => p.CupGoals), tie.HomeGoals + tie.AwayGoals);
            Assert.AreEqual(2, career.Ties(Cup.State, 2).Count);
        }

        [Test]
        public void AClubOutsideTheDivisions_PlaysWithTheDataLineup_AndNothingOfItIsKept()
        {
            for (int pick = 0; pick < 60; pick++)
            {
                Career career = Career.Start(TestFiles.WithCups, 1, "Téc. Uai", TestFiles.WithCups.Divisions[pick / 20].ClubIds[pick % 20]);
                Fixture tie = career.FindCup(Cup.State)?.Ties.FirstOrDefault(f => career.LevelOf(f.Home) == 0 || career.LevelOf(f.Away) == 0);
                if (tie == null)
                {
                    continue;
                }
                int outside = career.LevelOf(tie.Home) == 0 ? tie.Home : tie.Away;
                int players = career.State.Players.Length, clubs = career.State.Clubs.Length;

                career.DrawNational();
                career.FinishCups();

                Assert.IsTrue(tie.Played);
                Assert.AreEqual(players, career.State.Players.Length);
                Assert.AreEqual(clubs, career.State.Clubs.Length);
                Assert.IsFalse(career.State.Players.Any(p => p.ClubId == outside));
                Assert.AreEqual(TestFiles.Data.GetClub(outside).Strength, career.Strength(outside));
                return;
            }
            Assert.Fail("no club brought a neighbour from outside the divisions");
        }

        [Test]
        public void ThirdAgainstFirst_WeighsThreeThousandEachWay()
        {
            Career career = NewCareer(5);
            int third = career.State.ClubId, first = career.State.Divisions[0].ClubIds[0];
            var league = new Fixture { Id = 1, Home = third, Away = first, Date = career.State.Date, Level = 3 };
            var cup = new Fixture { Id = 1, Home = third, Away = first, Date = career.State.Date, Cup = Cup.National, Round = 2 };

            foreach (int club in new[] { third, first })
            {
                SidePlan plain = career.PlanFor(league, club), weighed = career.PlanFor(cup, club);
                Assert.AreEqual(club == third ? -3000 : 3000, weighed.FitBps - plain.FitBps);
            }
        }

        [Test]
        public void TwoSeasonsWithCups_GiveTheSameBytes_WhateverTheOrderOfTheMatches()
        {
            Career one = NewCareer(9), two = NewCareer(9);
            two.SimulateBackwards = true;

            SeasonPlay.ToTheEnd(one);
            SeasonPlay.ToTheEnd(two);

            Assert.AreEqual(SeasonPlay.Dump(one.State), SeasonPlay.Dump(two.State));

            one.StartNextSeason();
            two.StartNextSeason();
            Assert.AreEqual(SeasonPlay.Dump(one.State), SeasonPlay.Dump(two.State));
            Assert.AreEqual(2028, one.State.Year);
            Assert.AreEqual(Schedule.StartOf(2028, TestFiles.WithCups.Cups), one.State.Date);
            Assert.IsTrue(one.Cups.All(c => c.ChampionId < 0));
            SeasonPlay.ToTheEnd(one);
        }
    }
}
