using System;
using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class YearEndTests
    {
        private const int Club = 52;

        /// <summary>Every game with a random score: the year end only reads the tables.</summary>
        private static void FillSeason(Career career, Random random)
        {
            foreach (Fixture f in career.State.Divisions.SelectMany(d => d.Fixtures))
            {
                f.HomeGoals = random.Next(4);
                f.AwayGoals = random.Next(4);
            }
        }

        /// <summary>The user's club wins or loses everything.</summary>
        private static Career Season(int club, int userGoals, int otherGoals)
        {
            Career career = TestFiles.NewCareer(1, club);
            FillSeason(career, new Random(1));
            foreach (Fixture f in career.State.Divisions.SelectMany(d => d.Fixtures).Where(f => f.Home == club || f.Away == club))
            {
                f.HomeGoals = f.Home == club ? userGoals : otherGoals;
                f.AwayGoals = f.Away == club ? userGoals : otherGoals;
            }
            career.CloseSeason();
            return career;
        }

        [Test, Category("Slow")]
        public void AThousandYears_TwentyPerDivision_FourUpAndDown_NobodyRepeated()
        {
            var random = new Random(3);
            Career career = TestFiles.NewCareer(1, Club);
            for (ulong seed = 1; seed <= 1000; seed++)
            {
                career.State.Seed = seed;
                FillSeason(career, random);
                career.CloseSeason();
                SeasonSummary summary = career.Summary;
                int[][] before = career.State.Divisions.Select(d => d.ClubIds).ToArray();
                if (career.State.ClubId < 0)
                {
                    Assert.Throws<InvalidOperationException>(() => career.StartNextSeason());
                    Assert.AreEqual(3, career.Offers.Count);
                    career.AcceptOffer(career.Offers[0].ClubId);
                }
                int year = career.State.Year;
                career.StartNextSeason();

                Assert.AreEqual(year + 1, career.State.Year);
                int[][] after = career.State.Divisions.Select(d => d.ClubIds).ToArray();
                Assert.IsTrue(after.All(c => c.Length == 20), "seed " + seed);
                Assert.AreEqual(100, career.State.Pool.Length);
                Assert.AreEqual(160, after.SelectMany(c => c).Concat(career.State.Pool).Distinct().Count(), "seed " + seed);
                // four in and four out at each border: the middle divisions have two borders
                CollectionAssert.AreEqual(new[] { 4, 8, 8 }, after.Select((c, i) => c.Except(before[i]).Count()), "seed " + seed);
                Assert.AreEqual(4, after[0].Intersect(before[1]).Count());
                Assert.AreEqual(4, after[1].Intersect(before[2]).Count());
                Assert.AreEqual(4, after[1].Intersect(before[0]).Count());
                Assert.AreEqual(4, after[2].Intersect(before[1]).Count());
                Assert.AreEqual((12, 12), (summary.Promoted.Length, summary.Relegated.Length));
                // with the market, people come and go: the invariant is the squad of each club (T017 A8)
                foreach (int club in after.SelectMany(c => c))
                {
                    IReadOnlyList<int> squad = career.Squad(club);
                    Assert.That(squad.Count, Is.InRange(18, 30), "seed " + seed);
                    Assert.GreaterOrEqual(squad.Count(id => career.Data.GetPlayer(id).NaturalPosition == Position.Gol), 2, "seed " + seed);
                }
                CollectionAssert.IsOrdered(career.State.Players.Select(p => p.Id));
                CollectionAssert.AreEqual(after.SelectMany(c => c).OrderBy(c => c), career.State.Clubs.Select(c => c.Id));
                CollectionAssert.Contains(after.SelectMany(c => c), career.State.ClubId);
                Assert.AreEqual(CareerPhase.Preseason, career.State.Phase);
            }
        }

        [Test]
        public void Champion_GoesUp_GainsReputation_AndTheBoardTrusts()
        {
            Career career = Season(Club, 9, 0);
            SeasonSummary summary = career.Summary;
            Assert.IsTrue(summary.Record.Champion && summary.Record.Promoted && !summary.Record.Sacked);
            Assert.AreEqual((1, 57, 15), (summary.Record.Position, summary.Record.Points, summary.ReputationChange));
            Assert.AreEqual(35, career.State.Reputation);
            Assert.AreEqual(Club, summary.Champions[2]);
            CollectionAssert.Contains(summary.Promoted, Club);
            Assert.LessOrEqual(career.Offers.Count, 2);
            career.StartNextSeason();
            Assert.AreEqual((2, 75, 2028), (career.LevelOf(Club), career.State.Board, career.State.Year));
            Assert.IsNull(career.Summary);
            Assert.IsTrue(career.CheckLineup(career.State.Lineup).Ok);
            Assert.AreEqual(1, career.NextFixture.Round);
            Assert.AreEqual(1, career.State.History.Count);
        }

        [Test]
        public void LastInTheLastDivision_LeavesIt_WithThreeOffers()
        {
            // a weak club: its goal is only not to go down
            int weak = TestFiles.Content.Divisions[2].ClubIds.OrderBy(c => TestFiles.Content.Base.GetClub(c).Strength).First();
            Career career = Season(weak, 0, 9);
            Assert.IsTrue(career.Summary.Record.Relegated);
            // 16th accepted and finished 20th: not 8 below, and the goal is below 10th
            Assert.IsFalse(career.Summary.Sacked);
            Assert.AreEqual(-1, career.State.ClubId);
            Assert.AreEqual(20 - 10, career.State.Reputation);
            Assert.AreEqual(3, career.Offers.Count);
            Assert.IsTrue(career.Offers.All(o => o.Level == 3 && o.ClubId != weak));
            Assert.Throws<InvalidOperationException>(() => career.StartNextSeason());
            career.AcceptOffer(career.Offers[2].ClubId);
            career.StartNextSeason();
            Assert.AreEqual(0, career.LevelOf(weak));
            Assert.AreEqual(60, career.State.Board);
        }

        [Test]
        public void AStrongClubEndingLast_IsSacked_AndOffersFollowTheReputation()
        {
            int strong = TestFiles.Content.Divisions[0].ClubIds.OrderByDescending(c => TestFiles.Content.Base.GetClub(c).Strength).First();
            Career career = Season(strong, 0, 9);
            Assert.IsTrue(career.Summary.Sacked && career.Summary.Record.Relegated);
            Assert.AreEqual((-12, 60 - 12), (career.Summary.ReputationChange, career.State.Reputation));
            // 48: Série B and C
            Assert.IsTrue(career.Offers.Count == 3 && career.Offers.All(o => o.Level >= 2));
        }

        [Test]
        public void OpeningOffers_OneStrong_OneMiddle_OneWeak()
        {
            for (ulong seed = 1; seed <= 100; seed++)
            {
                IReadOnlyList<JobOffer> offers = Career.OpeningOffers(TestFiles.Content, seed);
                Assert.AreEqual(3, offers.Count);
                Assert.IsTrue(offers[0].StrengthRank >= 3 && offers[0].StrengthRank <= 7);
                Assert.IsTrue(offers[1].StrengthRank >= 8 && offers[1].StrengthRank <= 13);
                Assert.IsTrue(offers[2].StrengthRank >= 14 && offers[2].StrengthRank <= 20);
                Assert.IsTrue(offers.All(o => o.Level == 3 && TestFiles.Content.Divisions[2].ClubIds.Contains(o.ClubId)));
                Career career = TestFiles.NewCareer(seed, offers[0].ClubId);
                Assert.AreEqual(offers[0].Goal, career.State.Goal);
            }
        }
    }
}
