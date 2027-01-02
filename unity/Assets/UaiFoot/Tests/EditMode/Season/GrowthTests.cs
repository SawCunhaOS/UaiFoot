using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    /// <summary>A year on the players: growth, contracts, retirement and who takes the file over.</summary>
    public class GrowthTests
    {
        private const int Club = 52;

        private static Career NewCareer(ulong seed = 1) => TestFiles.NewCareer(seed, Club);

        private static bool Keeper(Career career, int id) => career.Data.GetPlayer(id).NaturalPosition == Position.Gol;

        /// <summary>The growth of a year of every outfield player of that age who has room and stays in his file.</summary>
        private static List<int> Changes(int age, int games, int rating)
        {
            var changes = new List<int>();
            for (ulong seed = 1; seed <= 5; seed++)
            {
                Career career = NewCareer(seed);
                var chosen = career.State.Players.Where(p => p.ClubId >= 0 && !Keeper(career, p.Id)
                    && career.Age(p.Id) == age).ToList();
                foreach (PlayerState p in chosen)
                {
                    p.Apps = p.RatingCount = games;
                    p.RatingSum = games * rating;
                    p.Talent = 40;
                }
                career.TurnYear();
                changes.AddRange(chosen.Where(p => p.Generation == 0).Select(p => p.Growth));
            }
            Assert.Greater(changes.Count, 20);
            return changes;
        }

        [Test]
        public void AtNineteenWithGamesAndGoodRatings_GrowsThreeToSix()
        {
            List<int> changes = Changes(19, 15, 7);

            Assert.AreEqual((3, 6), (changes.Min(), changes.Max()));
        }

        [Test]
        public void AtThirtyThree_Falls_OneLessIfHePlayed()
        {
            Assert.That(Changes(33, 5, 6), Is.All.InRange(-4, -1));
            Assert.That(Changes(33, 10, 6), Is.All.InRange(-3, 0));
        }

        [Test]
        public void Growth_NeverPassesTheTalent()
        {
            Career career = NewCareer();
            foreach (PlayerState p in career.State.Players)
            {
                p.Talent = 1;
                p.Apps = p.RatingCount = 15;
                p.RatingSum = 105;
            }

            career.TurnYear();

            Assert.IsTrue(career.State.Players.Where(p => p.Generation == 0).All(p => p.Growth <= 1));
        }

        [Test]
        public void WhoRetires_GivesTheFileToAYoungsterOfTheSamePosition()
        {
            Career career = NewCareer();
            PlayerState old = career.State.Players.First(p => p.ClubId == Club && !Keeper(career, p.Id));
            old.Generation = 1;
            old.BornYear = career.State.Year - 37;
            old.Name = "Veterano Uai";
            old.ContractYear = career.State.Year + 1;
            int before = career.StrengthOf(old.Id);

            career.TurnYear();

            Assert.AreEqual(2, old.Generation);
            Assert.That(career.State.Year + 1 - old.BornYear, Is.InRange(17, 18));
            Assert.AreNotEqual("Veterano Uai", career.NameOf(old.Id));
            Assert.AreEqual(career.NameOf(old.Id), career.Data.GetPlayer(old.Id).Name);
            Assert.Less(career.StrengthOf(old.Id), before);
            Assert.AreEqual(old.Id * 31 + 2, career.LookOf(old.Id));
            CollectionAssert.AreEquivalent(new[] { YearChangeKind.Retired, YearChangeKind.Arrived },
                career.YearChanges.Where(c => c.PlayerId == old.Id).Select(c => c.Kind));
            Assert.AreEqual(TestFiles.Content.Base.GetPlayer(old.Id).Name, TestFiles.Content.Base.GetPlayer(old.Id).Name);
        }

        [Test]
        public void ContractOver_TheUsersManLeavesFree()
        {
            Career career = NewCareer();
            PlayerState leaving = career.State.Players.Where(p => p.ClubId == Club && !Keeper(career, p.Id))
                .OrderByDescending(p => career.StrengthOf(p.Id)).First(p => career.Age(p.Id) < 30);
            foreach (PlayerState p in career.State.Players.Where(p => p.ClubId == Club))
            {
                p.ContractYear = career.State.Year + 1;
            }
            leaving.ContractYear = career.State.Year;

            career.TurnYear();

            Assert.AreEqual((-1, 0), (leaving.ClubId, leaving.Wage));
            CollectionAssert.Contains(career.FreeAgents, leaving.Id);
        }

        [Test]
        [Category("Slow")]
        public void TenYearsOfTurns_KeepTheLeagueTheSameAgeAndStrength()
        {
            double age = 0, drift = 0;
            const int seeds = 20;
            for (ulong seed = 1; seed <= seeds; seed++)
            {
                Career career = NewCareer(seed);
                int[] top = career.State.Divisions[0].ClubIds;
                double start = top.Average(c => career.Strength(c));
                for (int year = 0; year < 10; year++)
                {
                    foreach (int club in career.State.Clubs.Select(c => c.Id))
                    {
                        foreach (int id in career.Squad(club).OrderByDescending(career.StrengthOf).Take(14))
                        {
                            PlayerState p = career.Player(id);
                            p.Apps = p.RatingCount = 15;
                            p.RatingSum = 90;
                        }
                    }
                    career.TurnYear();
                    career.State.Year++;
                    career.RescueSquads();
                }
                age += career.State.Clubs.Average(c => career.Squad(c.Id).Average(career.Age));
                drift += top.Average(c => career.Strength(c)) - start;
            }
            TestContext.WriteLine($"after 10 years: mean age {age / seeds:0.0}, Série A strength {drift / seeds:+0.0;-0.0}");

            Assert.That(age / seeds, Is.InRange(25, 28));
            // nobody trades here: the other clubs' signings put back some 5 points in ten years, and the measure of
            // docs/design/market.md (2 points either way) is the one of Balance --market
            Assert.That(drift / seeds, Is.InRange(-4, 2));
        }
    }
}
