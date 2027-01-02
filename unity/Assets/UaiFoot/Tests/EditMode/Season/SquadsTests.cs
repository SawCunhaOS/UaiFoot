using System;
using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    /// <summary>Who plays where, and the one way of changing it.</summary>
    public class SquadsTests
    {
        private const int Club = 52;

        private static Career NewCareer() => TestFiles.NewCareer(1, Club);

        private static int[] Clubs => TestFiles.Content.Divisions.SelectMany(d => d.ClubIds).ToArray();

        [Test]
        public void NewCareer_HasTheSquadsAndStrengthOfTheData()
        {
            Career career = NewCareer();

            foreach (int club in Clubs)
            {
                CollectionAssert.AreEqual(TestFiles.Content.Squad(club), career.Squad(club));
                Assert.AreEqual(career.Data.GetClub(club).Strength, career.Strength(club));
                Assert.IsTrue(career.Squad(club).All(id => career.ClubOf(id) == club));
            }
            CollectionAssert.IsEmpty(career.FreeAgents);
        }

        [Test]
        public void Move_ChangesBothSquads_LeavesTheSlotEmpty_AndIsRecorded()
        {
            Career career = NewCareer();
            int player = career.State.Lineup.Starters[5].PlayerId;
            int to = Clubs.First(c => c != Club);

            career.Move(player, to, DealKind.Transfer, 580);

            CollectionAssert.DoesNotContain(career.Squad(Club), player);
            CollectionAssert.Contains(career.Squad(to), player);
            CollectionAssert.IsOrdered(career.Squad(to));
            Assert.AreEqual(-1, career.State.Lineup.Starters[5].PlayerId);
            Assert.IsFalse(career.CheckLineup(career.State.Lineup).Ok);
            Deal deal = career.State.Deals.Single();
            Assert.AreEqual((player, Club, to, 580), (deal.PlayerId, deal.From, deal.To, deal.Price));
        }

        [Test]
        public void Strength_OfAChangedSquad_IsMeasuredAgain()
        {
            Career career = NewCareer();
            var best = career.Squad(Club).OrderByDescending(career.StrengthOf).Take(5).ToList();
            int before = career.Strength(Club);

            foreach (int id in best)
            {
                career.Move(id, -1, DealKind.Release, 0);
            }

            Assert.Less(career.Strength(Club), before);
            CollectionAssert.AreEquivalent(best, career.FreeAgents);
        }

        [Test]
        public void Move_ThatWouldLeaveSeventeenOrOneKeeper_IsRefused()
        {
            Career career = NewCareer();
            bool Keeper(int id) => career.Data.GetPlayer(id).NaturalPosition == Position.Gol;

            foreach (int id in career.Squad(Club).Where(Keeper).ToList())
            {
                if (career.CanMove(id, -1).Ok)
                {
                    career.Move(id, -1, DealKind.Release, 0);
                }
            }
            Assert.AreEqual(2, career.Squad(Club).Count(Keeper));

            foreach (int id in career.Squad(Club).Where(id => !Keeper(id)).ToList())
            {
                if (career.CanMove(id, -1).Ok)
                {
                    career.Move(id, -1, DealKind.Release, 0);
                }
            }
            Assert.AreEqual(18, career.Squad(Club).Count);
            int last = career.Squad(Club).First(id => !Keeper(id));
            Assert.AreEqual("Se ele sair, falta gente para treinar.", career.CanMove(last, -1).Message);
            Assert.Throws<InvalidOperationException>(() => career.Move(last, -1, DealKind.Release, 0));
        }

        [Test]
        public void FiveHundredMoves_KeepEveryPlayerAtOneClubAndTheLimits()
        {
            Career career = NewCareer();
            var random = new Random(3);
            int people = career.State.Players.Length;
            int[] clubs = Clubs.Concat(new[] { -1 }).ToArray();

            for (int moved = 0; moved < 500;)
            {
                int player = career.State.Players[random.Next(people)].Id;
                int to = clubs[random.Next(clubs.Length)];
                if (career.CanMove(player, to).Ok)
                {
                    career.Move(player, to, DealKind.Transfer, 0);
                    moved++;
                }
            }

            var seen = new List<int>(career.FreeAgents);
            foreach (int club in Clubs)
            {
                IReadOnlyList<int> squad = career.Squad(club);
                Assert.That(squad.Count, Is.InRange(18, 30));
                Assert.GreaterOrEqual(squad.Count(id => career.Data.GetPlayer(id).NaturalPosition == Position.Gol), 2);
                seen.AddRange(squad);
            }
            CollectionAssert.AreEqual(career.State.Players.Select(p => p.Id), seen.OrderBy(id => id));
        }
    }
}
