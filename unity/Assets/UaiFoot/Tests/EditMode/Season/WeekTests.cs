using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    /// <summary>The focus of the week, the rehearsal and what the user's side takes to the pitch.</summary>
    public class WeekTests
    {
        private const int Club = 52;

        private static Career NewCareer(ulong seed = 1) => TestFiles.NewCareer(seed, Club);

        private static PlayerState Man(Career career, Trait trait) =>
            TestFiles.Content.Squad(Club).Where(id => career.TraitOf(id) == trait).Select(career.Player).First();

        private static PlayerState Ordinary(Career career) => Man(career, Trait.Leader);

        private static void Train(Career career, int days)
        {
            for (int i = 0; i < days; i++)
            {
                career.TrainDay();
            }
        }

        private static void MatchDay(Career career)
        {
            while (career.AdvanceDay() != AdvanceStop.MatchDay)
            {
            }
        }

        [Test]
        public void NewClub_RehearsesByWhatSuitsTheEleven_AndDrillsTheBest()
        {
            Career career = NewCareer();

            var rehearsals = career.State.Rehearsal.OrderByDescending(r => r).ToArray();

            CollectionAssert.AreEqual(new[] { 60, 40, 20, 20, 20 }, rehearsals);
            Assert.AreEqual(60, career.Rehearsal(career.BestFit));
            Assert.AreEqual(career.BestFit, career.State.Lineup.Approach);
            Assert.AreEqual((Focus.Tactical, career.BestFit), (career.State.Focus, career.State.FocusApproach));
        }

        [Test]
        public void SixTacticalDays_AddTwelve_AndCostOneOfConditionADay()
        {
            Career career = NewCareer();
            career.State.Rehearsal[(int)Approach.HighPress] = 40;
            career.SetFocus(Focus.Tactical, Approach.HighPress);
            PlayerState player = Ordinary(career), hardWorker = Man(career, Trait.Hardworker);
            player.Condition = hardWorker.Condition = 90;

            Train(career, 6);

            Assert.AreEqual(52, career.Rehearsal(Approach.HighPress));
            Assert.AreEqual(84, player.Condition);
            Assert.AreEqual(90, hardWorker.Condition);
        }

        [Test]
        public void EleventhDayOfTheSame_IsWorthHalf_UntilThreeDaysOfAnother()
        {
            Career career = NewCareer();
            Approach drilled = Approach.Wings;
            career.State.Rehearsal[(int)drilled] = 10;
            career.SetFocus(Focus.Tactical, drilled);
            Train(career, 10);
            Assert.AreEqual(30, career.Rehearsal(drilled));
            Assert.IsTrue(career.FocusTired);

            Train(career, 1);
            Assert.AreEqual(31, career.Rehearsal(drilled));

            // one day away does not rest anybody
            career.SetFocus(Focus.Rest, drilled);
            Train(career, 1);
            career.SetFocus(Focus.Tactical, drilled);
            int before = career.Rehearsal(drilled);
            Train(career, 1);
            Assert.AreEqual(before + 1, career.Rehearsal(drilled));

            career.SetFocus(Focus.Rest, drilled);
            Train(career, 3);
            career.SetFocus(Focus.Tactical, drilled);
            before = career.Rehearsal(drilled);
            Train(career, 1);
            Assert.AreEqual(before + 2, career.Rehearsal(drilled));
        }

        [Test]
        public void Rest_LiftsWhoIsDownTwiceAsFast_AndCostsTheBestRehearsedApproach()
        {
            Career career = NewCareer();
            career.SetFocus(Focus.Rest, Approach.Wings);
            PlayerState down = Ordinary(career), fine = Man(career, Trait.Hardworker), home = Man(career, Trait.Homebody);
            down.Morale = 36;
            fine.Morale = home.Morale = 50;
            down.Condition = home.Condition = 50;
            Approach best = (Approach)System.Array.IndexOf(career.State.Rehearsal, 60);

            Train(career, 2);

            Assert.AreEqual((38, 51, 52), (down.Morale, fine.Morale, home.Morale));
            Assert.AreEqual((52, 54), (down.Condition, home.Condition));
            Assert.AreEqual(59, career.Rehearsal(best));
        }

        [Test]
        public void ThreePhysicalDays_LowerTheInjuryRiskOfTheNextMatchOnly()
        {
            Career career = NewCareer();
            career.SetFocus(Focus.Physical, Approach.Wings);
            Train(career, 2);
            Assert.AreEqual(10000, career.PlanFor(career.NextFixture, Club).InjuryBps);

            Train(career, 1);

            Assert.AreEqual(7500, career.PlanFor(career.NextFixture, Club).InjuryBps);
            MatchDay(career);
            SeasonPlay.Round(career);
            Assert.AreEqual(0, career.State.PhysicalDays);
        }

        [Test]
        public void TheMatch_RehearsesWhatWasPlayed_AndTheReportSaysIt()
        {
            Career career = NewCareer();
            MatchDay(career);
            Approach played = career.State.Lineup.Approach;
            int before = career.Rehearsal(played);

            RoundReport report = SeasonPlay.Round(career);

            Assert.AreEqual((played, before, before + 5), (report.Approach, report.RehearsalBefore, report.RehearsalAfter));
            Assert.AreEqual((int)played, career.State.RecentApproaches.Last());
            Assert.AreEqual((int)report.Duel, career.State.LastDuel);
        }

        [Test]
        public void Monday_RustsWhatWasNotUsedOrDrilled()
        {
            Career career = NewCareer();
            MatchDay(career);
            SeasonPlay.Round(career);
            career.State.RehearsedWeek = 1 << (int)Approach.HighPress;
            int[] before = (int[])career.State.Rehearsal.Clone();

            career.AdvanceDay();

            for (int a = 0; a < before.Length; a++)
            {
                bool drilled = a == (int)career.State.FocusApproach;
                int expected = a == (int)Approach.HighPress ? before[a] : System.Math.Max(10, before[a] - 2);
                Assert.AreEqual(drilled ? expected + 2 : expected, career.Rehearsal((Approach)a), ((Approach)a).ToString());
            }
        }

        [Test]
        public void NewSeasonAtTheSameClub_LosesAQuarter_NeverBelowTwenty()
        {
            Career career = NewCareer();
            career.State.Rehearsal = new[] { 100, 60, 40, 24, 10 };

            career.AgeRehearsal();

            CollectionAssert.AreEqual(new[] { 75, 45, 30, 20, 20 }, career.State.Rehearsal);
        }

        [Test]
        public void WholeSeason_WithFocusAndApproachChanges_GivesTheSameBytesTwice()
        {
            byte[] Play()
            {
                Career career = NewCareer(11);
                var random = new System.Random(5);
                while (career.State.Phase != CareerPhase.SeasonOver && career.State.Phase != CareerPhase.Unemployed)
                {
                    career.SetFocus((Focus)random.Next(3), (Approach)random.Next(5));
                    if (random.Next(10) == 0)
                    {
                        LineupChoice choice = career.AutoLineup(career.State.Lineup.Formation, (Posture)random.Next(5));
                        choice.Approach = (Approach)random.Next(5);
                        career.SetLineup(choice);
                    }
                    SeasonDay.Live(career, item => SeasonDay.AnyOption(career, item));
                }
                return SaveCodec.Write(career.State, new SaveSummary { CoachName = "x" });
            }

            CollectionAssert.AreEqual(Play(), Play());
        }
    }
}
