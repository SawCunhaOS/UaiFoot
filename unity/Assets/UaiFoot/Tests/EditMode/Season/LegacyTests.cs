using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class LegacyTests
    {
        private static Career NewCareer(ulong seed) =>
            Career.Start(TestFiles.WithCups, seed, "Téc. Uai", TestFiles.WithCups.Divisions[2].ClubIds[0]);

        private static PlayerState Man(Career career, int index)
        {
            int id = career.Squad(career.State.ClubId)[index];
            return career.State.Players.First(p => p.Id == id);
        }

        [Test]
        public void TwoYearsAtTheClub_MakeOneLegend_AndAReusedFileAnother()
        {
            Career career = NewCareer(3);
            PlayerState p = Man(career, 0);

            p.Apps = 12;
            p.Goals = 3;
            career.CloseYearBook();
            career.ResetPeople(false);
            p.Apps = 20;
            p.CupGoals = 2;
            career.CloseYearBook();

            Legend legend = career.State.Legends.Single(l => l.PlayerId == p.Id);
            Assert.AreEqual((32, 5), (legend.Apps, legend.Goals));
            Assert.IsNotEmpty(legend.Name);

            p.Generation++;
            career.ResetPeople(false);
            p.Apps = 1;
            career.CloseYearBook();
            Assert.AreEqual(2, career.State.Legends.Count(l => l.PlayerId == p.Id));
        }

        [Test]
        public void ASale_CountsOnce_AndWhatWasPlayedElsewhereDoesNot()
        {
            Career career = NewCareer(3);
            PlayerState sold = Man(career, 12);
            sold.Apps = 10;
            int other = career.State.Divisions[2].ClubIds[1];

            career.Move(sold.Id, other, DealKind.Transfer, 100);
            sold.Apps = 15;
            career.CloseYearBook();

            Assert.AreEqual(10, career.State.Legends.Single(l => l.PlayerId == sold.Id).Apps);
            Assert.AreEqual(MemoryKind.Sold, career.State.Memories.Last().Kind);

            career.Move(sold.Id, career.State.ClubId, DealKind.Transfer, 100);
            sold.Apps = 18;
            career.CloseYearBook();
            Assert.AreEqual(13, career.State.Legends.Single(l => l.PlayerId == sold.Id).Apps);
        }

        [Test]
        public void TheFullList_DropsTheOldestCommonOne_NeverATitle()
        {
            Career career = NewCareer(3);
            career.State.Memories.Clear();
            career.Remember(MemoryKind.Title);
            career.Remember(MemoryKind.BigWin, a: 1);
            for (int i = 2; i <= 120; i++)
            {
                career.Remember(MemoryKind.BigWin, a: i);
            }

            Assert.AreEqual(120, career.State.Memories.Count);
            Assert.AreEqual(MemoryKind.Title, career.State.Memories[0].Kind);
            Assert.AreEqual(2, career.State.Memories[1].A);
        }

        [TestCase(Cup.National, 2, true, true, Front.CupTitle)]
        [TestCase(Cup.State, 0, true, true, Front.StateTitle)]
        [TestCase(Cup.National, 2, true, false, Front.GiantKilled)]
        [TestCase(Cup.National, 2, false, false, Front.CupOut)]
        [TestCase(Cup.National, 0, true, false, Front.CupThrough)]
        public void ACupTie_IsRecordedRememberedAndPrinted(Cup cup, int steps, bool through, bool champion, Front front)
        {
            Career career = NewCareer(3);
            career.DrawNational();
            int me = career.State.ClubId;
            int opponent = career.State.Divisions[steps == 0 ? 2 : 2 - steps].ClubIds[1];
            var tie = new Fixture
            {
                Id = 1, Cup = cup, Round = champion ? (cup == Cup.State ? 3 : 6) : 2, Home = me, Away = opponent,
                Date = career.State.Date, HomeGoals = 1, AwayGoals = 1, HomePens = through ? 5 : 3, AwayPens = 4,
            };
            career.TakePages();

            career.RecordTie(tie, new RoundReport { Through = through, Champion = champion });

            Clipping page = career.TakePages().Single();
            Assert.AreEqual((PageKind.Cup, front, cup, tie.Round, steps), (page.Kind, page.Front, page.Cup, page.Round, page.Steps));
            Assert.AreEqual(!through || champion ? 1 : 0, career.State.CupHistory.Count);
            Assert.AreEqual(champion, career.State.Memories.Any(m => m.Kind == MemoryKind.CupTitle));
            Assert.AreEqual(through && steps > 0, career.State.Memories.Any(m => m.Kind == MemoryKind.GiantKilled));
        }

        [Test]
        public void ThreeYears_KeepNineLeagues_WithTheScorersNameOfTheDay()
        {
            Career career = NewCareer(9);
            for (int year = 0; year < 3; year++)
            {
                if (year > 0)
                {
                    career.StartNextSeason();
                }
                SeasonPlay.ToTheEnd(career);
                if (career.State.ClubId < 0)
                {
                    career.AcceptOffer(career.Offers[0].ClubId);
                }
            }

            Assert.AreEqual(9, career.State.Leagues.Count);
            Assert.IsTrue(career.State.Leagues.All(l => l.ChampionId >= 0 && !string.IsNullOrEmpty(l.ScorerName)));
            Assert.LessOrEqual(career.State.Legends.Count, 200);
            Assert.LessOrEqual(career.State.Memories.Count, 120);
            Assert.Greater(career.State.Legends.Count, 10);
        }
    }
}
