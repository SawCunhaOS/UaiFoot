using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class StandingsTests
    {
        // the club that must come first has the higher id, so that the id never explains the order
        private static readonly int[] Clubs = { 1, 2, 3, 4, 5, 6, 7, 8, 9 };

        private static Fixture Game(int home, int away, int homeGoals, int awayGoals, int homeReds = 0, int homeYellows = 0) =>
            new Fixture
            {
                Home = home, Away = away, HomeGoals = homeGoals, AwayGoals = awayGoals,
                HomeReds = homeReds, HomeYellows = homeYellows,
            };

        private static List<TableRow> Table(ulong seed, params Fixture[] games) =>
            Standings.Build(Clubs, games, SeedTree.Stream(seed, 40, 2, 0, 1, null));

        private static void AssertAbove(List<TableRow> table, int first, int second)
        {
            Assert.Less(table.Single(r => r.ClubId == first).Position, table.Single(r => r.ClubId == second).Position);
        }

        [Test]
        public void Points_ComeFirst()
        {
            var table = Table(1, Game(2, 3, 1, 0), Game(1, 4, 5, 5));
            Assert.AreEqual(2, table[0].ClubId);
            Assert.AreEqual(3, table[0].Points);
            Assert.AreEqual(1, table[0].Wins);
        }

        [Test]
        public void Wins_BreakEqualPoints()
        {
            var table = Table(1, Game(2, 3, 1, 0), Game(2, 4, 0, 1), Game(2, 5, 0, 1),
                Game(1, 6, 2, 2), Game(1, 7, 2, 2), Game(1, 8, 2, 2));
            AssertAbove(table, 2, 1);
        }

        [Test]
        public void GoalDifference_BreaksEqualWins()
        {
            AssertAbove(Table(1, Game(1, 3, 1, 0), Game(2, 4, 3, 0)), 2, 1);
        }

        [Test]
        public void GoalsFor_BreaksEqualDifference()
        {
            AssertAbove(Table(1, Game(1, 3, 1, 0), Game(2, 4, 3, 2)), 2, 1);
        }

        [Test]
        public void HeadToHead_BreaksAFullTie()
        {
            var table = Table(1, Game(2, 1, 1, 0), Game(1, 3, 1, 0), Game(4, 2, 1, 0));
            Assert.AreEqual((3, 0, 1), (table.Single(r => r.ClubId == 1).Points,
                table.Single(r => r.ClubId == 1).GoalsFor - table.Single(r => r.ClubId == 1).GoalsAgainst,
                table.Single(r => r.ClubId == 1).GoalsFor));
            AssertAbove(table, 2, 1);
        }

        [Test]
        public void FewerReds_ThenFewerYellows()
        {
            AssertAbove(Table(1, Game(1, 3, 1, 0, homeReds: 1), Game(2, 4, 1, 0, homeYellows: 5)), 2, 1);
            AssertAbove(Table(1, Game(1, 3, 1, 0, homeYellows: 2), Game(2, 4, 1, 0, homeYellows: 1)), 2, 1);
        }

        [Test]
        public void ThreeTiedInACircle_FallToTheNextCriterion()
        {
            // 1 beat 2, 2 beat 3, 3 beat 1: head to head says nothing
            var table = Table(1, Game(1, 2, 1, 0, homeReds: 2), Game(2, 3, 1, 0, homeReds: 1), Game(3, 1, 1, 0));
            CollectionAssert.AreEqual(new[] { 3, 2, 1 }, table.Take(3).Select(r => r.ClubId).ToArray());
            Assert.IsFalse(table.Take(3).Any(r => r.ByLot));
        }

        [Test]
        public void Lot_SettlesWhatIsLeft_TheSameForTheSameSeed_AndIsMarked()
        {
            Fixture[] games = { Game(1, 3, 1, 0), Game(2, 4, 1, 0) };
            int[] Order(ulong seed) => Table(seed, games).Select(r => r.ClubId).ToArray();
            CollectionAssert.AreEqual(Order(3), Order(3));
            List<TableRow> table = Table(3, games);
            Assert.IsTrue(table[0].ByLot && table[1].ByLot);
            Assert.IsTrue(Enumerable.Range(1, 30).Select(s => Order((ulong)s)[0]).Distinct().Count() == 2);
            Assert.IsFalse(Table(3).Any(r => r.ByLot), "nothing played yet");
        }
    }
}
