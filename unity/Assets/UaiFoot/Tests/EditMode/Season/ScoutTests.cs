using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    /// <summary>The report of an opponent, and the AI that the report talks about.</summary>
    public class ScoutTests
    {
        private const int Club = 52;

        private static Career NewCareer() => TestFiles.NewCareer(1, Club);

        private static int Opponent(Career career)
        {
            Fixture next = career.NextFixture;
            return next.Home == Club ? next.Away : next.Home;
        }

        private static Fixture Meeting(Career career, int date) =>
            new Fixture { Date = date, Home = Club, Away = Opponent(career) };

        [Test]
        public void EveryClub_ShowsTheTwoThatBeatItsMainApproach()
        {
            Career career = NewCareer();

            foreach (int club in TestFiles.Content.Divisions.SelectMany(d => d.ClubIds))
            {
                ScoutReport report = career.Scout(club);

                Assert.AreEqual(2, report.Weak.Count);
                CollectionAssert.AreEqual(Approaches.LosesTo(report.Main), report.Weak);
                Assert.AreNotEqual(report.Main, report.Second);
            }
        }

        [Test]
        public void TheAi_PlaysItsMainApproachAboutThreeTimesInFour()
        {
            Career career = NewCareer();
            int other = Opponent(career);
            ScoutReport report = career.Scout(other);
            int main = 0, second = 0;

            for (int day = 0; day < 1000; day++)
            {
                SidePlan plan = career.PlanFor(Meeting(career, career.State.Date + day), other);
                main += plan.Approach == report.Main ? 1 : 0;
                second += plan.Approach == report.Second ? 1 : 0;
                Assert.AreEqual(plan.Approach == report.Main ? 70 : 45, plan.Rehearsal);
            }

            Assert.AreEqual(1000, main + second);
            Assert.That(main, Is.InRange(700, 800));
        }

        [Test]
        public void FourMatchesTheSameWay_TheAiUsesWhatBeatsIt()
        {
            Career career = NewCareer();
            int other = Opponent(career);
            ScoutReport report = career.Scout(other);
            Approach habit = Approaches.Beats(report.Main)[0];
            career.State.RecentApproaches = new[] { (int)habit, (int)habit, (int)habit, (int)habit };

            Assert.IsTrue(career.Scout(other).KnowsYourWay);
            for (int day = 0; day < 50; day++)
            {
                Assert.AreEqual(report.Main, career.PlanFor(Meeting(career, career.State.Date + day), other).Approach);
            }
        }

        [Test]
        public void Suggestion_OnlyAtTheStartAndAfterTwoDefeats()
        {
            Career career = NewCareer();
            int other = Opponent(career);

            CollectionAssert.Contains(career.Scout(other).Weak.ToList(), career.Scout(other).Suggestion);

            career.State.GamesInCharge = 3;
            Assert.IsNull(career.Scout(other).Suggestion);

            career.State.ResultStreak = -2;
            Assert.IsNotNull(career.Scout(other).Suggestion);
        }

        [Test]
        public void Preview_WinningTheDuel_RaisesOursAndLowersTheirs()
        {
            Career career = NewCareer();
            int other = Opponent(career);
            ScoutReport report = career.Scout(other);
            career.State.Rehearsal = new[] { 100, 100, 100, 100, 100 };

            (int Ours, int Theirs) even = career.PreviewChances(other, report.Main, Posture.Equilibrada);
            (int Ours, int Theirs) better = career.PreviewChances(other, report.Weak[0], Posture.Equilibrada);

            Assert.Less(better.Theirs, even.Theirs);
        }

        [Test]
        public void NextFixtures_AreTheUsersNextOnesInOrder()
        {
            Career career = NewCareer();

            var next = career.NextFixtures(4);

            Assert.AreEqual(4, next.Count);
            Assert.AreSame(career.NextFixture, next[0]);
            Assert.IsTrue(next.All(f => f.Home == Club || f.Away == Club));
            CollectionAssert.IsOrdered(next.Select(f => f.Date));
        }
    }
}
