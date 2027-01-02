using System;
using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class LineupBuilderTests
    {
        private const int Club = 52;

        private static bool IsKeeper(Career career, int id) => Positions.IsGoalkeeper(career.Data.GetPlayer(id));

        private static int[] Everyone(LineupChoice choice) =>
            choice.Starters.Select(s => s.PlayerId).Concat(choice.Bench).ToArray();

        [Test]
        public void EveryClubAndFormation_GivesAValidLineup()
        {
            Career career = TestFiles.NewCareer(1, Club);
            Assert.AreEqual(8, career.Formations.Count);
            foreach (string formation in career.Formations)
            {
                LineupChoice choice = career.AutoLineup(formation, Posture.Ofensiva);
                LineupCheck check = career.CheckLineup(choice);
                Assert.IsTrue(check.Ok, formation + string.Join(" ", check.Problems));
                Assert.AreEqual(12, choice.Bench.Length);
                Assert.AreEqual((-1, -1), (choice.Starters[0].Row, choice.Starters[0].Col));
                Assert.IsTrue(IsKeeper(career, choice.Starters[0].PlayerId));
                Assert.AreEqual(11, career.Slots(formation).Count);
                Assert.AreEqual(Position.Gol, career.SlotPosition(-1, -1));
            }
            foreach (ClubState club in career.State.Clubs)
            {
                Assert.AreEqual(11, career.EngineLineup(club.Id).Starters.Count);
            }
        }

        [Test]
        public void TenAndThreeKeepersHurt_TheClosestToReturnPlay_NeverASuspendedOne()
        {
            Career career = TestFiles.NewCareer(1, Club);
            List<int> squad = TestFiles.Content.Squad(Club).ToList();
            List<int> keepers = squad.Where(id => IsKeeper(career, id)).ToList();
            List<int> others = squad.Except(keepers).ToList();
            Assert.AreEqual(3, keepers.Count);
            int day = career.State.Date;
            // 20 outfield: 10 hurt, 2 suspended, 8 fit; the three keepers hurt too
            var hurt = others.Take(10).Concat(keepers).ToList();
            for (int i = 0; i < hurt.Count; i++)
            {
                // the later in the list, the sooner back; the keepers after all the others
                career.Player(hurt[i]).InjuredUntil = day + (i < 10 ? 40 : 80) - i;
            }
            int[] suspended = { others[10], others[11] };
            foreach (int id in suspended)
            {
                career.Player(id).Suspended = 1;
            }

            // what AdvanceDay does on a round day, then the assistant's lineup
            career.EngineLineup(Club);
            LineupChoice choice = career.AutoLineup("4-3-3", Posture.Equilibrada);
            Assert.IsTrue(career.CheckLineup(choice).Ok);
            int[] playing = Everyone(choice);
            Assert.AreEqual(14, playing.Length);
            Assert.AreEqual(1, playing.Count(id => IsKeeper(career, id)));
            CollectionAssert.IsEmpty(playing.Intersect(suspended));
            // the keeper closest to return, then the closest of the others: the last of the list
            CollectionAssert.Contains(playing, keepers[2]);
            int fit = squad.Count - hurt.Count - suspended.Length;
            CollectionAssert.AreEquivalent(others.Take(10).Reverse().Take(14 - fit - 1), playing.Intersect(others.Take(10)));
            Assert.AreEqual(60, career.Player(keepers[2]).Condition);
            Assert.AreEqual(0, career.Player(keepers[2]).InjuredUntil);
        }

        [Test]
        public void NoKeeperAtAll_TheStrongestInGoalFillsIn()
        {
            Career career = TestFiles.NewCareer(1, Club);
            foreach (int id in TestFiles.Content.Squad(Club).Where(id => IsKeeper(career, id)))
            {
                career.Player(id).Suspended = 1;
            }
            LineupChoice choice = career.AutoLineup("4-4-2", Posture.Equilibrada);
            Assert.AreEqual(11, choice.Starters.Length);
            Assert.IsTrue(career.CheckLineup(choice).Ok);
            Assert.IsFalse(IsKeeper(career, choice.Starters[0].PlayerId));
        }

        private static void AssertRefused(Career career, LineupChoice choice, string reason, int culprit = -1)
        {
            string before = SeasonPlay.Dump(career.State);
            LineupCheck check = career.SetLineup(choice);
            Assert.IsFalse(check.Ok);
            StringAssert.Contains(reason, string.Join(" ", check.Problems));
            if (culprit >= 0)
            {
                CollectionAssert.Contains(check.PlayerIds, culprit);
            }
            Assert.AreEqual(before, SeasonPlay.Dump(career.State));
        }

        [Test]
        public void EveryReason_IsRefusedInPortuguese_AndTheLineupStays()
        {
            Career career = TestFiles.NewCareer(1, Club);
            LineupChoice Fresh() => career.AutoLineup("4-3-3", Posture.Equilibrada);
            LineupChoice choice = Fresh();
            int player = choice.Starters[5].PlayerId;

            career.Player(player).Suspended = 1;
            AssertRefused(career, choice, "está suspenso", player);
            career.Player(player).Suspended = 0;

            career.Player(player).InjuredUntil = career.State.Date + 3;
            AssertRefused(career, choice, "está machucado", player);
            career.Player(player).InjuredUntil = 0;

            choice = Fresh();
            choice.Bench[0] = player;
            AssertRefused(career, choice, "mais de uma vez", player);

            choice = Fresh();
            int stranger = TestFiles.Content.Squad(3 == Club ? 4 : TestFiles.Content.Divisions[0].ClubIds[0])[0];
            choice.Starters[5].PlayerId = stranger;
            AssertRefused(career, choice, "não é do seu elenco", stranger);

            choice = Fresh();
            Array.Resize(ref choice.Starters, 10);
            AssertRefused(career, choice, "11 titulares");

            choice = Fresh();
            choice.Starters[5].Row = choice.Starters[5].Col = -1;
            AssertRefused(career, choice, "um goleiro");

            choice = Fresh();
            choice.Starters[5].Row = choice.Starters[6].Row;
            choice.Starters[5].Col = choice.Starters[6].Col;
            AssertRefused(career, choice, "posições");

            choice = Fresh();
            choice.Formation = "2-2-6";
            AssertRefused(career, choice, "Formação");

            choice = Fresh();
            choice.Bench = choice.Bench.Concat(new[] { player }).ToArray();
            AssertRefused(career, choice, "banco");
        }

        [Test]
        public void SetLineup_KeepsItsOwnCopy()
        {
            Career career = TestFiles.NewCareer(1, Club);
            LineupChoice choice = career.AutoLineup("3-5-2", Posture.Defensiva);
            Assert.IsTrue(career.SetLineup(choice).Ok);
            string stored = SeasonPlay.Dump(career.State);
            choice.Starters[3].PlayerId = -1;
            choice.Bench[0] = -1;
            Assert.AreEqual(stored, SeasonPlay.Dump(career.State));
        }
    }
}
