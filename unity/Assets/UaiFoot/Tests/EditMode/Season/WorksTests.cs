using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class WorksTests
    {
        private static int ClubOfC => TestFiles.WithClub.Divisions[2].ClubIds[0];

        private static Career New(ulong seed = 5) => Career.Start(TestFiles.WithClub, seed, "Téc. Uai", ClubOfC);

        private static ClubState Safe(Career career) => career.State.Clubs.Single(c => c.Id == career.State.ClubId);

        [Test]
        public void TheBook_IsBornInTheRangeOfTheDivision()
        {
            for (int level = 0; level < 3; level++)
            {
                int[] range = TestFiles.WithClub.ClubRules.StartLevels[level];
                foreach (int club in TestFiles.WithClub.Divisions[level].ClubIds)
                {
                    Career career = Career.Start(TestFiles.WithClub, 3, "Téc. Uai", club);

                    Assert.That(career.Book.Levels.Sum(), Is.InRange(range[0], range[1]), "club " + club);
                    Assert.That(career.Book.Levels, Is.All.InRange(0, 3));
                }
            }
        }

        [Test]
        public void Stands_RaiseTheTakingsOfTheUserOnly()
        {
            Career career = New();
            int other = TestFiles.WithClub.Divisions[2].ClubIds[1];
            career.Book.Levels[(int)Work.Stands] = 2;

            Assert.AreEqual(248, 200 * career.GatePercent(career.State.ClubId) / 100);
            Assert.AreEqual(100, career.GatePercent(other));

            career.Book.Building = (int)Work.Stands + 1;

            Assert.AreEqual(218, 200 * career.GatePercent(career.State.ClubId) / 100);
        }

        [Test]
        public void TheOtherWorks_MoveTheirNumbers()
        {
            Career career = New();
            var home = new Fixture { Home = career.State.ClubId, Away = -1 };
            var away = new Fixture { Home = -1, Away = career.State.ClubId };
            career.Book.Levels[(int)Work.Pitch] = 3;
            career.Book.Levels[(int)Work.Lockers] = 2;
            career.Book.Levels[(int)Work.Training] = 1;

            Assert.AreEqual(70, career.InjuryPercent(home, career.State.ClubId));
            Assert.AreEqual(100, career.InjuryPercent(away, career.State.ClubId));
            Assert.AreEqual(2, career.MoraleBonus());
            Assert.AreEqual(0, career.ConditionBonus());
            career.State.FocusDays = 1;
            Assert.AreEqual(0, career.DrillBonusToday());
            career.State.FocusDays = 2;
            Assert.AreEqual(1, career.DrillBonusToday());

            career.Book.Levels[(int)Work.Training] = 3;
            career.State.FocusDays = 3;
            Assert.AreEqual(1, career.DrillBonusToday());
            Assert.AreEqual(1, career.ConditionBonus());
        }

        [Test]
        public void AWork_IsPaidInTwoHalves()
        {
            Career career = New();
            career.Book.Levels[(int)Work.Stands] = 0;
            Safe(career).Cash = 1000;

            Assert.AreEqual(300, career.WorkCost(Work.Stands));
            Assert.IsTrue(career.StartWork(Work.Stands).Ok);
            Assert.AreEqual(850, career.Cash);
            Assert.IsFalse(career.StartWork(Work.Pitch).Ok, "one job at a time");

            var report = new RoundReport();
            for (int round = 1; round <= 5; round++)
            {
                Assert.IsNull(report.Opened, "round " + round);
                career.TickWorks(report);
            }

            Assert.AreEqual(Work.Stands, report.Opened);
            Assert.AreEqual(700, career.Cash);
            Assert.AreEqual(1, career.Book.Levels[(int)Work.Stands]);
            Assert.AreEqual(0, career.Book.Building);
            Assert.AreEqual(1, career.Book.Plaques.Single().Level);
            Assert.AreEqual(TalkTopic.Sponsor, career.Talk, "the offers of the first day come before the work");
            career.State.SponsorOffers.Clear();
            Assert.AreEqual(TalkTopic.WorkDone, career.Talk);
        }

        [Test]
        public void WithoutMoneyOnDelivery_TheWorkStops_AndEndsLater()
        {
            Career career = New();
            career.Book.Levels[(int)Work.Stands] = 0;
            Safe(career).Cash = 250;
            Assert.IsTrue(career.StartWork(Work.Stands).Ok);

            var report = new RoundReport();
            for (int round = 1; round <= 7; round++)
            {
                career.TickWorks(report);
            }

            Assert.IsTrue(career.Book.Stopped);
            Assert.AreEqual(100, career.Cash);
            Assert.AreEqual(0, career.Book.Levels[(int)Work.Stands]);

            Safe(career).Cash = 150;
            career.TickWorks(report);

            Assert.AreEqual(Work.Stands, report.Opened);
            Assert.AreEqual(0, career.Cash);
            Assert.IsFalse(career.Book.Stopped);
        }

        [Test]
        public void OutOfTheLeague_AWorkMovesOnMondaysOnly()
        {
            Career career = New();
            career.Book.Levels[(int)Work.Stands] = 0;
            Safe(career).Cash = 5000;
            Assert.AreEqual(CareerPhase.Preseason, career.State.Phase);
            Assert.IsTrue(career.StartWork(Work.Stands).Ok);

            int mondays = 0, other = 0;
            for (int day = 0; day < 60 && career.State.Phase == CareerPhase.Preseason; day++)
            {
                int left = career.Book.RoundsLeft;
                if (!SeasonDay.Live(career, null) || career.State.Phase != CareerPhase.Preseason || career.Book.Building == 0)
                {
                    break;
                }
                bool monday = Schedule.DayOfWeek(career.State.Date) == System.DayOfWeek.Monday;
                Assert.AreEqual(monday ? left - 1 : left, career.Book.RoundsLeft, "day " + career.State.Date);
                mondays += monday ? 1 : 0;
                other += monday ? 0 : 1;
            }

            Assert.Greater(mondays, 0);
            Assert.Greater(other, 0);
        }

        [Test]
        public void InTheRed_NothingStartsAndNothingMoves()
        {
            Career career = New();
            career.Book.Levels[(int)Work.Pitch] = 0;
            Safe(career).Cash = -1;
            Assert.IsFalse(career.StartWork(Work.Pitch).Ok);

            Safe(career).Cash = 500;
            Assert.IsTrue(career.StartWork(Work.Pitch).Ok);
            int left = career.Book.RoundsLeft;
            Safe(career).Cash = -1;
            career.TickWorks(new RoundReport());

            Assert.IsTrue(career.Book.Stopped);
            Assert.AreEqual(left, career.Book.RoundsLeft);
        }

        [Test]
        public void LeavingAndComingBack_FindsTheSameWorks()
        {
            Career career = New();
            int first = career.State.ClubId, second = TestFiles.WithClub.Divisions[2].ClubIds[1];
            career.Book.Levels[(int)Work.Academy] = 0;
            Safe(career).Cash = 1000;
            Assert.IsTrue(career.StartWork(Work.Academy).Ok);

            career.State.OfferClubIds = new[] { second };
            career.AcceptOffer(second);
            ClubBook left = career.State.Books.Single(b => b.ClubId == first);
            int[] levels = (int[])left.Levels.Clone();

            Assert.AreEqual(1, levels[(int)Work.Academy], "the club finishes the job");
            Assert.AreEqual(1, left.Plaques.Count);
            Assert.AreEqual(second, career.Book.ClubId);

            career.State.OfferClubIds = new[] { first };
            career.AcceptOffer(first);

            CollectionAssert.AreEqual(levels, career.Book.Levels);
            Assert.AreEqual(1, career.Book.Plaques.Count);
        }

        [Test]
        public void WithoutTheFile_ThereAreNoWorks()
        {
            Career career = Career.Start(TestFiles.WithCups, 5, "Téc. Uai", ClubOfC);

            Assert.IsNull(career.Book);
            Assert.AreEqual(0, career.State.Books.Count);
            Assert.AreEqual(0, career.State.SponsorOffers.Count);
            Assert.AreEqual(0, career.WorkLevel(ClubOfC, Work.Stands));
            Assert.AreEqual(100, career.GatePercent(ClubOfC));
            Assert.AreEqual(TalkTopic.None, career.Talk);
            Assert.IsFalse(career.StartWork(Work.Pitch).Ok);
        }

        [Test]
        public void ASeasonWithAWorkAndASponsor_GivesTheSameBytesTwice()
        {
            byte[] Play(out Career career)
            {
                career = New(17);
                Safe(career).Cash = 2000;
                career.Book.Levels[(int)Work.Pitch] = 0;
                Assert.IsTrue(career.StartWork(Work.Pitch).Ok);
                Assert.IsTrue(career.SignSponsor(0).Ok);
                Career live = career;
                for (int day = 0; SeasonDay.Live(live, i => SeasonDay.AnyOption(live, i)); day++)
                {
                    Assert.Less(day, 400, "the season does not end");
                }
                return SaveCodec.Write(live.State, new SaveSummary { CoachName = "Zé" });
            }

            byte[] first = Play(out Career played), second = Play(out _);

            CollectionAssert.AreEqual(first, second);
            ClubBook book = played.State.Books[0];
            Assert.AreEqual(Work.Pitch, book.Plaques[0].Work);
        }
    }
}
