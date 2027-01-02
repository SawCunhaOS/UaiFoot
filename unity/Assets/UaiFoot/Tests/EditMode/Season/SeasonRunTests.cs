using System;
using System.Linq;
using System.Reflection;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class SeasonRunTests
    {
        private const int Club = 52;

        [Test, Category("Slow")]
        public void SameSeed_SameSeason_EvenSimulatedBackwardsOrReopenedEveryDay()
        {
            Career first = TestFiles.NewCareer(11, Club);
            SeasonPlay.ToTheEnd(first);

            Career backwards = TestFiles.NewCareer(11, Club);
            backwards.SimulateBackwards = true;
            SeasonPlay.ToTheEnd(backwards);
            Assert.AreEqual(SeasonPlay.Dump(first.State), SeasonPlay.Dump(backwards.State));

            Career reopened = TestFiles.NewCareer(11, Club);
            while (reopened.State.Phase != CareerPhase.SeasonOver)
            {
                SeasonPlay.Step(reopened);
                reopened = Career.Resume(TestFiles.Content, SeasonPlay.Copy(reopened.State));
            }
            Assert.AreEqual(SeasonPlay.Dump(first.State), SeasonPlay.Dump(reopened.State));

            Assert.IsTrue(first.State.Divisions.SelectMany(d => d.Fixtures).All(f => f.Played));
            Assert.AreEqual(19, first.Table(1)[0].Played);
            Assert.IsNull(first.NextFixture);
            Assert.AreEqual(21010, first.State.Date);
            Assert.AreEqual(first.Scorers(3, 1)[0].Goals, first.Scorers(3, 5).Max(s => s.Goals));
        }

        [Test]
        public void MatchDay_StopsAndChangesNothing()
        {
            Career career = TestFiles.NewCareer(2, Club);
            AdvanceStop stop = AdvanceStop.None;
            while (stop != AdvanceStop.MatchDay)
            {
                stop = career.AdvanceDay();
            }
            Assert.AreEqual(career.NextFixture.Date, career.State.Date);
            string before = SeasonPlay.Dump(career.State);
            Assert.AreEqual(AdvanceStop.MatchDay, career.AdvanceDay());
            Assert.AreEqual(before, SeasonPlay.Dump(career.State));
            Assert.AreEqual(29, career.PendingMatches);
            Assert.Throws<InvalidOperationException>(() => career.CloseRound());
        }

        [Test]
        public void FinishUserMatch_RefusesWhatIsNotTodaysOrNotOver_AndChangesNothing()
        {
            Career career = TestFiles.NewCareer(3, Club);
            Assert.Throws<InvalidOperationException>(() => career.CreateUserMatch(), "not a match day");
            while (career.AdvanceDay() != AdvanceStop.MatchDay)
            {
            }
            // an answer taken by default may have sent a starter on leave
            career.SetLineup(career.AutoLineup(career.State.Lineup.Formation, career.State.Lineup.Posture));
            FriendlyMatch abandoned = career.CreateUserMatch();
            FriendlyMatch match = career.CreateUserMatch();
            string before = SeasonPlay.Dump(career.State);
            Assert.Throws<InvalidOperationException>(() => career.FinishUserMatch(match), "not finished");
            Assert.Throws<InvalidOperationException>(() => career.FinishUserMatch(SeasonPlay.Finish(abandoned)), "replaced");
            Assert.AreEqual(before, SeasonPlay.Dump(career.State));
        }

        [Test]
        public void CloseRound_WritesTheScoreAndReportsTheRound()
        {
            Career career = TestFiles.NewCareer(4, Club);
            while (career.AdvanceDay() != AdvanceStop.MatchDay)
            {
            }
            Fixture next = career.NextFixture;
            int board = career.State.Board;
            RoundReport report = SeasonPlay.Round(career);
            Assert.AreSame(next, report.UserFixture);
            Assert.IsTrue(next.Played);
            Assert.AreEqual(board, report.BoardBefore);
            Assert.AreEqual(career.State.Board, report.BoardAfter);
            Assert.AreEqual(CareerPhase.InSeason, career.State.Phase);
            Assert.AreEqual(2, career.NextFixture.Round);
            Assert.AreEqual(1, career.Table(3).Single(r => r.ClubId == Club).Played);
        }

        [Test]
        public void Data_IsAPrivateCopyOfEveryField()
        {
            FriendlyData original = TestFiles.Content.Base;
            FriendlyData copy = original.Fork();
            const BindingFlags all = BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic;
            void Same(object a, object b)
            {
                Assert.AreNotSame(a, b);
                foreach (FieldInfo field in a.GetType().GetFields(all))
                {
                    Assert.AreEqual(field.GetValue(a), field.GetValue(b), a.GetType().Name + "." + field.Name);
                }
            }
            Same(original.GetClub(Club), copy.GetClub(Club));
            int player = original.GetClub(Club).DefaultLineup.Bench[0];
            Same(original.GetPlayer(player), copy.GetPlayer(player));
            Assert.AreEqual(original.Clubs.Count, copy.Clubs.Count);
            Assert.AreEqual(original.Referees.Count, copy.Referees.Count);
        }

        [Test]
        public void CoachName_IsCleaned()
        {
            string Name(string typed) => Career.Start(TestFiles.Content, 1, typed, Club).State.CoachName;
            Assert.AreEqual("Téc. Uai", Name("   "));
            Assert.AreEqual("Téc. Uai", Name(null));
            Assert.AreEqual("Zé d'Ávila-2", Name("  Zé d'Ávila-2 ⚽ "));
            Assert.AreEqual(24, Name(new string('a', 40)).Length);
        }
    }
}
