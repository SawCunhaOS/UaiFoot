using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class CupDrawTests
    {
        private static int Strength(int id) => TestFiles.Data.GetClub(id).Strength;

        private static Career NewCareer(ulong seed, int division = 2) =>
            Career.Start(TestFiles.WithCups, seed, "Téc. Uai", TestFiles.WithCups.Divisions[division].ClubIds[0]);

        [Test]
        public void ThousandSeeds_DrawOnePotAgainstTheOther_AndNobodyTwice()
        {
            Career career = NewCareer(1);
            int user = career.State.ClubId;
            int[] clubs = career.FindCup(Cup.National).Alive;
            var strong = new HashSet<int>(clubs.OrderByDescending(Strength).ThenBy(id => id).Take(32));
            int date = career.State.Date;
            var leagueIds = new HashSet<int>(career.State.Divisions.SelectMany(d => d.Fixtures).Select(f => f.Id));

            Assert.AreEqual(64, clubs.Distinct().Count());
            CollectionAssert.Contains(clubs, user);
            for (ulong seed = 0; seed < 1000; seed++)
            {
                var rng = SeedTree.Stream(seed, 44, 2, date, 1, null);
                var cup = new CupState { Cup = Cup.National, Phase = 1, Alive = clubs, Ties = CupDraw.FirstNational(2027, clubs, Strength, date, rng) };
                Assert.AreEqual(32, cup.Ties.Length);
                foreach (Fixture f in cup.Ties)
                {
                    Assert.AreNotEqual(strong.Contains(f.Home), strong.Contains(f.Away), "seed " + seed);
                }
                var ids = new List<int>();
                while (true)
                {
                    Fixture[] phase = cup.Ties.Where(f => f.Round == cup.Phase).ToArray();
                    Assert.AreEqual(phase.Length * 2, phase.SelectMany(f => new[] { f.Home, f.Away }).Distinct().Count(), "seed " + seed);
                    ids.AddRange(phase.Select(f => f.Id));
                    if (phase.Length == 1)
                    {
                        break;
                    }
                    foreach (Fixture f in phase)
                    {
                        f.HomeGoals = 1;
                        f.AwayGoals = 0;
                    }
                    cup.Alive = phase.Select(f => f.Home).OrderBy(id => id).ToArray();
                    cup.Ties = cup.Ties.Concat(CupDraw.Next(2027, cup, date, rng)).ToArray();
                    cup.Phase++;
                }
                Assert.AreEqual(63, ids.Distinct().Count());
                Assert.IsFalse(ids.Any(leagueIds.Contains));
            }
        }

        [TestCase("MG")]
        [TestCase("RR")]
        [TestCase("SP")]
        public void TheStateCup_HasEightClubs_AndTheUsersIsOne(string state)
        {
            Club weakest = TestFiles.Data.Clubs.Where(c => c.State == state).OrderBy(c => c.Strength).ThenBy(c => c.Id).First();

            int[] clubs = CupDraw.StateClubs(TestFiles.Data, state, weakest.Id, 8);

            Assert.AreEqual(8, clubs.Distinct().Count());
            CollectionAssert.Contains(clubs, weakest.Id);
            Assert.IsTrue(clubs.All(id => TestFiles.Data.GetClub(id).State == state));
        }

        [Test]
        public void TheFourStrongestOfTheState_HostDifferentQuarterFinals()
        {
            Career career = NewCareer(3);
            CupState cup = career.FindCup(Cup.State);
            var top = cup.Alive.OrderByDescending(Strength).ThenBy(id => id).Take(4);

            CollectionAssert.AreEquivalent(top, cup.Ties.Select(f => f.Home));
            Assert.IsTrue(career.State.DrawDue);
            Assert.AreEqual(0, career.FindCup(Cup.National).Phase);
        }

        [Test]
        public void TwoHundredYearsOfCups_EndWithOneChampionEach_AndEveryTieHasAWinner()
        {
            for (ulong seed = 0; seed < 200; seed++)
            {
                Career career = NewCareer(seed);
                career.DrawNational();

                career.FinishCups();

                foreach (CupState cup in career.Cups)
                {
                    Assert.AreEqual(1, cup.Alive.Length, "seed " + seed);
                    Assert.AreEqual(cup.Alive[0], cup.ChampionId);
                    Assert.AreEqual(cup.Cup == Cup.State ? 7 : 63, cup.Ties.Length);
                    Assert.IsTrue(cup.Ties.All(f => f.Winner >= 0));
                    // the state cup goes straight to the penalties
                    Assert.IsTrue(cup.Ties.All(f => f.HomeGoals != f.AwayGoals || f.HomePens >= 0));
                    Assert.IsTrue(cup.Ties.All(f => f.HomePens < 0 || f.HomeGoals == f.AwayGoals));
                    Assert.IsTrue(cup.Cup == Cup.National ? cup.Ties.All(f => f.HomePens < 0 || f.ExtraTime) : cup.Ties.All(f => !f.ExtraTime));
                }
            }
        }

        [Test]
        public void AWholeYear_OnlyStopsForTheUsersMatches_AndEndsWithBothChampions()
        {
            for (ulong seed = 1; seed <= 3; seed++)
            {
                Career career = NewCareer(seed);
                for (int i = 0; i < 400 && career.State.Phase != CareerPhase.SeasonOver; i++)
                {
                    if (career.State.Phase == CareerPhase.Unemployed)
                    {
                        career.AcceptOffer(career.Offers[0].ClubId);
                    }
                    else if (career.AdvanceDay() == AdvanceStop.MatchDay)
                    {
                        Fixture next = career.NextFixture;
                        Assert.AreEqual(career.State.Date, next.Date, "a match day without a match of ours");
                        SeasonPlay.Round(career);
                    }
                }
                Assert.AreEqual(CareerPhase.SeasonOver, career.State.Phase);
                Assert.IsTrue(career.Cups.All(c => c.ChampionId >= 0 && c.Ties.All(f => f.Winner >= 0)));
            }
        }
    }
}
