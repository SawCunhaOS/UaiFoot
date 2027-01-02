using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    /// <summary>The five approaches and the numbers of tactics.json.</summary>
    public class ApproachTests
    {
        private static readonly Approach[] All = (Approach[])System.Enum.GetValues(typeof(Approach));

        private static PlanRules Rules => PlanRules.Parse(TestFiles.Text("Resources/Data/tactics.json"));

        private static SidePlan Plan(Approach approach, int rehearsal = 80) =>
            new SidePlan { Approach = approach, Main = approach, Rehearsal = rehearsal };

        [Test]
        public void EachApproach_BeatsTwoAndLosesToTwo_BothWaysRound()
        {
            foreach (Approach mine in All)
            {
                CollectionAssert.AreEqual(All.Where(a => Approaches.Duel(mine, a) == DuelResult.Won), Approaches.Beats(mine));
                CollectionAssert.AreEqual(All.Where(a => Approaches.Duel(mine, a) == DuelResult.Lost), Approaches.LosesTo(mine));
                Assert.AreEqual(2, Approaches.Beats(mine).Count);
                Assert.AreEqual(2, Approaches.LosesTo(mine).Count);
                foreach (Approach theirs in All)
                {
                    Assert.AreEqual(-(int)Approaches.Duel(theirs, mine), (int)Approaches.Duel(mine, theirs));
                }
            }
        }

        [Test]
        public void Chance_WinningTheDuelRehearsedAt80_GrowsByTheDuelShare()
        {
            int chance = Rules.Chance(2600, Posture.Equilibrada, Plan(Approach.ShortPassing), Posture.Equilibrada,
                Plan(Approach.LongBall));

            Assert.AreEqual(2870, chance);
        }

        [Test]
        public void Chance_LosingTheDuel_UsesTheRehearsalOfWhoWins()
        {
            int chance = Rules.Chance(2600, Posture.Equilibrada, Plan(Approach.LongBall, 10), Posture.Equilibrada,
                Plan(Approach.ShortPassing, 100));

            Assert.AreEqual(2600 * 8700 / 10000, chance);
        }

        [Test]
        public void Chance_RetrancaAgainstOfensivaWithoutDuel_MultipliesBothPostures()
        {
            Assert.AreEqual(1350, Rules.Chance(2600, Posture.Retranca, null, Posture.Ofensiva, null));
        }

        [Test]
        public void Chance_NeverPassesTheCeiling()
        {
            Assert.AreEqual(9500, Rules.Chance(9000, Posture.TudoAoAtaque, null, Posture.TudoAoAtaque, null));
        }

        [TestCase(-20, Posture.Retranca)]
        [TestCase(-7, Posture.Retranca)]
        [TestCase(-6, Posture.Defensiva)]
        [TestCase(-3, Posture.Defensiva)]
        [TestCase(-2, Posture.Equilibrada)]
        [TestCase(3, Posture.Equilibrada)]
        [TestCase(4, Posture.Ofensiva)]
        public void AiPosture_FollowsTheStrengthGap(int gap, Posture expected)
        {
            Assert.AreEqual(expected, Rules.AiPosture(gap));
        }

        [Test]
        public void Preferred_TiesKeepTheEnumOrder()
        {
            Assert.AreEqual((Approach.ShortPassing, Approach.HighPress), PlanRules.Preferred(new[] { 0, 0, 0, 0, 0 }));
            Assert.AreEqual((Approach.LongBall, Approach.HighPress), PlanRules.Preferred(new[] { -10, 40, 40 - 1, 50, 40 }));
        }

        [Test]
        public void Parse_RefusesAnUnknownKey()
        {
            string json = TestFiles.Text("Resources/Data/tactics.json").Replace("\"version\":1,", "\"version\":1,\"extra\":1,");

            Assert.Throws<System.FormatException>(() => PlanRules.Parse(json));
        }

        [Test]
        public void EveryClub_HasTwoLeadersAndThreeHotheads()
        {
            SeasonContent content = TestFiles.Content;
            foreach (int club in content.Divisions.SelectMany(d => d.ClubIds).Concat(content.Pool))
            {
                List<Trait> traits = content.Squad(club).Select(content.TraitOf).ToList();
                Assert.AreEqual(2, traits.Count(t => t == Trait.Leader), "club " + club);
                Assert.AreEqual(3, traits.Count(t => t == Trait.Hothead), "club " + club);
            }
        }
    }
}
