using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class ConfidenceTests
    {
        // 52 % 3 = 1: a balanced board
        private const int Club = 52;

        private static Tuning T => TestFiles.Content.Tuning;

        [Test]
        public void Favourite_WinsLittleAndLosesMuch()
        {
            int favour = Confidence.Favour(T, 70, 66, true);
            Assert.AreEqual(45, favour);
            Assert.AreEqual(3, Confidence.Board(T, favour, 1, 0, 1, false, 1));
            Assert.AreEqual(-8, Confidence.Board(T, favour, 0, 1, -1, false, 1));
            Assert.AreEqual(-1, Confidence.Board(T, favour, 1, 1, 0, false, 1));
            Assert.AreEqual(-2, Confidence.Crowd(T, favour, 1, 1, 0, false));
            Assert.AreEqual(50, Confidence.Favour(T, 90, 60, true));
            Assert.AreEqual(-50, Confidence.Favour(T, 60, 90, false));
            Assert.AreEqual(-5, Confidence.Favour(T, 66, 66, false));
        }

        [Test]
        public void BigLoss_Streak_Derby_AndProfile()
        {
            Assert.AreEqual(-6 - 2, Confidence.Board(T, 0, 0, 3, -1, false, 1));
            Assert.AreEqual(-7 - 4, Confidence.Crowd(T, 0, 0, 3, -1, false));
            Assert.AreEqual(6 + 1, Confidence.Board(T, 0, 1, 0, 3, false, 1));
            Assert.AreEqual(-6 - 1, Confidence.Board(T, 0, 0, 1, -4, false, 1));
            Assert.AreEqual(12, Confidence.Board(T, 0, 1, 0, 1, true, 1));
            Assert.AreEqual(4, Confidence.Board(T, 0, 1, 0, 1, false, 0));
            Assert.AreEqual(7, Confidence.Board(T, 0, 1, 0, 1, false, 2));
            Assert.AreEqual(-7, Confidence.Board(T, 0, 0, 1, -1, false, 2));
            Assert.AreEqual(3, Confidence.Streak(2, 1, 0));
            Assert.AreEqual(1, Confidence.Streak(-2, 1, 0));
            Assert.AreEqual(-1, Confidence.Streak(4, 0, 1));
            Assert.AreEqual(0, Confidence.Streak(4, 1, 1));
        }

        private static void Play(Career career, int goalsFor, int goalsAgainst)
        {
            int other = career.State.Divisions[2].ClubIds[0] == Club ? career.State.Divisions[2].ClubIds[1] : career.State.Divisions[2].ClubIds[0];
            career.ApplyConfidence(new Fixture { Home = Club, Away = other, HomeGoals = goalsFor, AwayGoals = goalsAgainst });
        }

        private static Career UnderUltimatum()
        {
            Career career = TestFiles.NewCareer(1, Club);
            career.State.Board = 25;
            career.State.GamesInCharge = 4;
            Play(career, 0, 1);
            Assert.AreEqual(BoardPressure.Ultimatum, career.State.Pressure);
            Assert.AreEqual((4, 3), (career.State.PressurePoints, career.State.PressureGames));
            return career;
        }

        [Test]
        public void BeforeFiveGames_OnlyAnAlert()
        {
            Career career = TestFiles.NewCareer(1, Club);
            career.State.Board = 25;
            Play(career, 0, 1);
            Assert.AreEqual(BoardPressure.Alert, career.State.Pressure);
            Assert.AreEqual(1, career.State.GamesInCharge);
        }

        [Test]
        public void ThreeGamesWithThreePoints_Sacks()
        {
            Career career = UnderUltimatum();
            Play(career, 1, 0);
            Play(career, 0, 1);
            Assert.IsFalse(career.MustSack);
            Play(career, 0, 1);
            Assert.IsTrue(career.MustSack);
        }

        [Test]
        public void FourPoints_BringTheBoardBack()
        {
            Career career = UnderUltimatum();
            Play(career, 1, 0);
            Play(career, 1, 1);
            Assert.AreEqual(BoardPressure.None, career.State.Pressure);
            Assert.GreaterOrEqual(career.State.Board, 45);
            Assert.IsFalse(career.MustSack);
        }

        [Test]
        public void SackedInTheSeason_TakesAnotherClubAndGoesOn()
        {
            Career career = TestFiles.NewCareer(5, Club);
            while (career.AdvanceDay() != AdvanceStop.MatchDay)
            {
            }
            // an ultimatum no result of this match can meet
            career.State.Board = 10;
            career.State.Pressure = BoardPressure.Ultimatum;
            career.State.PressurePoints = 9;
            career.State.PressureGames = 1;
            RoundReport report = SeasonPlay.Round(career);
            Assert.AreEqual(AdvanceStop.Sacked, report.Stop);
            Assert.AreEqual(CareerPhase.Unemployed, career.State.Phase);
            Assert.AreEqual(-1, career.State.ClubId);
            Assert.IsNull(career.NextFixture);
            Assert.IsTrue(career.State.History[0].Sacked);
            Assert.AreEqual(20 - 12, career.State.Reputation);
            Assert.AreEqual(3, career.Offers.Count);
            CollectionAssert.DoesNotContain(career.State.OfferClubIds, Club);
            Assert.AreEqual(AdvanceStop.Sacked, career.AdvanceDay());

            int club = career.Offers[1].ClubId;
            career.AcceptOffer(club);
            Assert.AreEqual((club, CareerPhase.InSeason, 60, 0), (career.State.ClubId, career.State.Phase, career.State.Board, career.State.GamesInCharge));
            Assert.AreEqual(2, career.NextFixture.Round);
            Assert.IsTrue(career.CheckLineup(career.State.Lineup).Ok);
            Assert.AreEqual(0, career.Offers.Count);
            SeasonPlay.ToTheEnd(career);
        }

        [Test]
        public void Sunday_WithoutAGame_AndAnAngryCrowd_CostsTheBoard()
        {
            Career career = TestFiles.NewCareer(1, Club);
            career.State.Crowd = 29;
            int board = career.State.Board;
            career.SundayProtest();
            Assert.AreEqual(board - 2, career.State.Board);
            career.State.Crowd = 30;
            career.SundayProtest();
            Assert.AreEqual(board - 2, career.State.Board);
        }
    }
}
