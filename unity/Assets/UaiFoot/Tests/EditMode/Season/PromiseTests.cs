using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    /// <summary>The word given to a player, and the events that depend on the week and the personalities.</summary>
    public class PromiseTests
    {
        private const int Club = 52;

        private static Career AtMatchDay(ulong seed = 1)
        {
            Career career = TestFiles.NewCareer(seed, Club);
            while (career.AdvanceDay() != AdvanceStop.MatchDay)
            {
            }
            foreach (int id in TestFiles.Content.Squad(Club))
            {
                career.Player(id).Morale = 50;
            }
            return career;
        }

        private static IEnumerable<int> Squad => TestFiles.Content.Squad(Club);

        private static bool Starts(Career career, int id) => career.State.Lineup.Starters.Any(s => s.PlayerId == id);

        private static int Starter(Career career, Trait trait) =>
            Squad.First(id => career.TraitOf(id) == trait && Starts(career, id));

        private static int Outsider(Career career) =>
            Squad.Where(id => !Starts(career, id) && career.TraitOf(id) != Trait.Quiet && career.TraitOf(id) != Trait.Leader)
                .OrderBy(id => career.Data.GetPlayer(id).Attributes.Sum()).First();

        private static FriendlyMatch Played(Career career)
        {
            Assert.IsTrue(career.SetLineup(career.AutoLineup(career.State.Lineup.Formation, Posture.Equilibrada)).Ok);
            return SeasonPlay.Finish(career.CreateUserMatch());
        }

        private static RoundReport Check(Career career, FriendlyMatch match)
        {
            var report = new RoundReport();
            career.CheckPromises(career.NextFixture, match, report);
            return report;
        }

        [Test]
        public void TwoStartsInTime_KeepTheWord()
        {
            Career career = AtMatchDay();
            FriendlyMatch match = Played(career);
            int id = Starter(career, Trait.Leader);
            int other = Squad.First(i => i != id && career.TraitOf(i) == Trait.Homebody);
            career.AddPromise(id, PromiseKind.Starter);

            Assert.IsEmpty(Check(career, match).Kept);
            RoundReport second = Check(career, match);

            Assert.AreEqual(id, second.Kept.Single().PlayerId);
            Assert.IsEmpty(career.OpenPromises);
            Assert.AreEqual((58, 51), (career.Player(id).Morale, career.Player(other).Morale));
            Assert.AreEqual("promessa-cumprida", career.State.Scheduled.Single(s => s.PlayerId == id).EventId);
        }

        [TestCase(Trait.Vain, 38)]
        [TestCase(Trait.Quiet, 34)]
        public void FourRoundsWithoutStarting_BreakTheWord_AndHeComesToAsk(Trait trait, int morale)
        {
            Career career = AtMatchDay();
            FriendlyMatch match = Played(career);
            int id = Squad.First(i => career.TraitOf(i) == trait && !Starts(career, i));
            career.AddPromise(id, PromiseKind.Starter);

            for (int round = 0; round < 3; round++)
            {
                Assert.IsEmpty(Check(career, match).Broken);
            }
            RoundReport last = Check(career, match);

            Assert.AreEqual(id, last.Broken.Single().PlayerId);
            Assert.AreEqual(morale, career.Player(id).Morale);
            Scheduled chase = career.State.Scheduled.Single(s => s.EventId == "cobranca-promessa");
            Assert.AreEqual(id, chase.PlayerId);
            Assert.That(chase.Date - career.State.Date, Is.InRange(1, 6));
        }

        [Test]
        public void TheChase_ReachesTheInboxWithinSixDays()
        {
            Career career = AtMatchDay();
            int id = Outsider(career);
            career.AddPromise(id, PromiseKind.Starter);
            career.State.Promises.Single().RoundsLeft = 1;

            RoundReport report = SeasonPlay.Round(career);
            Assert.AreEqual(id, report.Broken.Single().PlayerId);
            int broken = career.State.Date;
            while (!career.State.Inbox.Any(i => i.EventId == "cobranca-promessa"))
            {
                Assert.Less(career.State.Date - broken, 6, "the chase never came");
                SeasonDay.Live(career, item => SeasonDay.AnyOption(career, item));
            }

            Assert.AreEqual(id, career.State.Inbox.Single(i => i.EventId == "cobranca-promessa").PlayerId);
        }

        [Test]
        public void ARoundHeCouldNotPlay_DoesNotCount()
        {
            Career career = AtMatchDay();
            int id = Outsider(career);
            career.AddPromise(id, PromiseKind.Starter);
            career.Player(id).InjuredUntil = career.State.Date + 30;

            SeasonPlay.Round(career);

            Assert.AreEqual(4, career.OpenPromises.Single().RoundsLeft);
        }

        [Test]
        public void BrokenWordToALeader_IsFeltByTheSquad()
        {
            Career career = AtMatchDay();
            FriendlyMatch match = Played(career);
            int id = Starter(career, Trait.Leader);
            int other = Squad.First(i => career.TraitOf(i) == Trait.Homebody);
            career.AddPromise(id, PromiseKind.Rest);
            Check(career, match);

            Assert.AreEqual(48, career.Player(other).Morale);
        }

        [Test]
        public void ThreeOpenAtMost_AndNoneThatContradicts()
        {
            Career career = AtMatchDay();
            int[] ids = Squad.Take(4).ToArray();

            career.AddPromise(ids[0], PromiseKind.Rest);
            Assert.IsFalse(career.CanPromise(ids[0], PromiseKind.Starter));
            career.AddPromise(ids[1], PromiseKind.Starter);
            Assert.IsFalse(career.CanPromise(ids[1], PromiseKind.Starter));
            Assert.IsFalse(career.CanPromise(ids[1], PromiseKind.Rest));
            Assert.IsTrue(career.CanPromise(ids[1], PromiseKind.Place));
            career.AddPromise(ids[2], PromiseKind.Place);

            Assert.IsFalse(career.CanPromise(ids[3], PromiseKind.Starter));
            CollectionAssert.AreEqual(new[] { ids[0], ids[1], ids[2] }, career.OpenPromises.Select(p => p.PlayerId));
        }

        [Test]
        public void AtRisk_OnlyInTheLastRoundOfTheTerm()
        {
            Career career = AtMatchDay();
            int id = Outsider(career);
            career.AddPromise(id, PromiseKind.Starter);

            Assert.IsEmpty(career.PromisesAtRisk(career.State.Lineup));
            career.State.Promises.Single().RoundsLeft = 1;

            CollectionAssert.AreEqual(new[] { id }, career.PromisesAtRisk(career.State.Lineup));
        }

        [Test]
        public void LosingTheJob_ForgetsTheWord()
        {
            Career career = AtMatchDay();
            career.AddPromise(Squad.First(), PromiseKind.Starter);

            career.SackUser();

            Assert.IsEmpty(career.OpenPromises);
        }

        [Test]
        public void ALeaveAskedFor_KeepsTheRestItGave_AndNoMedicalNotice()
        {
            Career career = TestFiles.NewCareer(1, Club);
            PlayerState player = career.Player(Squad.First());
            player.OnLeave = true;
            player.InjuredUntil = career.State.Date + 2;
            player.Condition = 96;

            career.AdvanceDay();
            career.AdvanceDay();

            Assert.AreEqual((0, false), (player.InjuredUntil, player.OnLeave));
            Assert.GreaterOrEqual(player.Condition, 96);
            Assert.IsFalse(career.State.Inbox.Any(i => i.EventId == "volta" && i.PlayerId == Squad.First()));
        }

        [Test]
        [Category("Slow")]
        public void EveryDrawnEventOfTheStage_ShowsUpOverManySeasons()
        {
            var missing = new HashSet<string>
            {
                "prancheta", "cone", "treino-aberto", "nome-jogada", "manjado", "receita", "padaria", "musculacao",
                "corrida-morro", "soneca", "pescaria", "capitao-fala", "esquentado", "espelho", "saudade",
                "festa-surpresa", "marcador", "titular-cobra", "fora-de-lugar", "pernas",
            };

            for (ulong seed = 1; seed <= 50 && missing.Count > 0; seed++)
            {
                Career career = TestFiles.NewCareer(seed, Club);
                bool running = true;
                while (running && missing.Count > 0)
                {
                    career.SetFocus((Focus)(career.State.Date / 7 % 3), career.State.FocusApproach);
                    running = SeasonDay.Live(career, item => SeasonDay.AnyOption(career, item));
                    missing.ExceptWith(career.State.Inbox.Select(i => i.EventId));
                }
            }

            CollectionAssert.IsEmpty(missing);
        }
    }
}
