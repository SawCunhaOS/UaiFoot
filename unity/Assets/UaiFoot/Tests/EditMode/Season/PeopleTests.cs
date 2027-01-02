using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class PeopleTests
    {
        private const int Club = 52;

        private static Career AtMatchDay(ulong seed, int club)
        {
            Career career = TestFiles.NewCareer(seed, club);
            while (career.AdvanceDay() != AdvanceStop.MatchDay)
            {
            }
            return career;
        }

        /// <summary>Today's match of the user, finished, with nobody booked or hurt: the test writes what it needs.</summary>
        private static FriendlyMatch CleanMatch(Career career, params int[] out_)
        {
            LineupChoice usual = career.State.Lineup;
            Assert.IsTrue(career.SetLineup(career.AutoLineup(usual.Formation, usual.Posture)).Ok);
            FriendlyMatch match = SeasonPlay.Finish(career.CreateUserMatch());
            foreach (Performance p in match.Live.State.Performances.Values)
            {
                p.Yellows = 0;
                p.SentOff = false;
                p.InjuryDays = 0;
            }
            return match;
        }

        private static RoundReport Apply(Career career, Fixture fixture, FriendlyMatch match)
        {
            var report = new RoundReport { NewlyInjured = new List<int>(), NewlySuspended = new List<int>() };
            career.ApplyMatch(fixture, match, report);
            return report;
        }

        /// <summary>The day after the round, without playing the other games.</summary>
        private static void PassTheRound(Career career)
        {
            foreach (Fixture f in career.State.Divisions.SelectMany(d => d.Fixtures).Where(f => f.Date == career.State.Date))
            {
                f.HomeGoals = f.AwayGoals = 0;
            }
        }

        private static int Starter(Career career, int index) => career.State.Lineup.Starters[index].PlayerId;

        [Test]
        public void ThirdYellow_MissesTheNextMatch_AndPlaysTheOneAfter()
        {
            Career career = AtMatchDay(1, Club);
            FriendlyMatch match = CleanMatch(career);
            int id = Starter(career, 5);
            career.Player(id).Yellows = 2;
            match.Live.State.Performances[id].Yellows = 1;
            RoundReport report = Apply(career, career.NextFixture, match);
            CollectionAssert.AreEqual(new[] { id }, report.NewlySuspended);
            Assert.AreEqual(1, career.Player(id).Suspended);
            Assert.AreEqual(0, career.Player(id).Yellows);
            Assert.IsFalse(career.IsAvailable(id));

            PassTheRound(career);
            while (career.AdvanceDay() != AdvanceStop.MatchDay)
            {
            }
            Assert.IsFalse(career.IsAvailable(id));
            match = CleanMatch(career);
            Assert.IsFalse(match.Live.State.Performances.ContainsKey(id), "he sits this one out");
            Apply(career, career.NextFixture, match);
            Assert.IsTrue(career.IsAvailable(id));
        }

        [Test]
        public void SecondYellowSendsOff_AndDoesNotCount_ADirectRedKeepsTheEarlierYellow()
        {
            Career career = AtMatchDay(1, Club);
            FriendlyMatch match = CleanMatch(career);
            int twice = Starter(career, 5), direct = Starter(career, 6);
            career.Player(twice).Yellows = 2;
            Performance a = match.Live.State.Performances[twice], b = match.Live.State.Performances[direct];
            a.Yellows = 2;
            a.SentOff = true;
            b.Yellows = 1;
            b.SentOff = true;
            Apply(career, career.NextFixture, match);
            Assert.AreEqual((1, 2), (career.Player(twice).Suspended, career.Player(twice).Yellows));
            Assert.AreEqual((1, 1), (career.Player(direct).Suspended, career.Player(direct).Yellows));
        }

        [Test]
        public void NinetyMinutes_ThenTwoDaysOfRest()
        {
            // 25 years old in 2027
            Career probe = TestFiles.NewCareer(1, Club);
            int id = probe.State.Players.First(p => TestFiles.Content.BirthYear(p.Id) == 2002).Id;
            int club = probe.State.Clubs.First(c => TestFiles.Content.Squad(c.Id).Contains(id)).Id;
            Career career = AtMatchDay(1, club);
            Player player = career.Data.GetPlayer(id);
            player.Attributes = (int[])player.Attributes.Clone();
            player.Attributes[(int)Attr.Resistencia] = 65;

            FriendlyMatch match = CleanMatch(career);
            Performance perf = match.Live.State.Performances.TryGetValue(id, out Performance found)
                ? found
                : match.Live.State.Performances[id] = new Performance { Player = id };
            perf.Minutes = 90;
            career.Player(id).Condition = 100;
            Apply(career, career.NextFixture, match);
            Assert.AreEqual(73, career.Player(id).Condition);
            Assert.AreEqual(1, career.Player(id).Streak);

            PassTheRound(career);
            career.AdvanceDay();
            career.AdvanceDay();
            Assert.AreEqual(85, career.Player(id).Condition);
        }

        [Test]
        public void Injury_KeepsOutForItsDays_AndReturnsAtEighty()
        {
            Career career = AtMatchDay(1, Club);
            FriendlyMatch match = CleanMatch(career);
            int id = Starter(career, 3), today = career.State.Date;
            match.Live.State.Performances[id].InjuryDays = 3;
            RoundReport report = Apply(career, career.NextFixture, match);
            CollectionAssert.AreEqual(new[] { id }, report.NewlyInjured);
            Assert.AreEqual(today + 3, career.Player(id).InjuredUntil);
            PassTheRound(career);
            career.AdvanceDay();
            career.AdvanceDay();
            Assert.IsFalse(career.IsAvailable(id));
            career.AdvanceDay();
            Assert.IsTrue(career.IsAvailable(id));
            // back on a training day: the tactical drill costs who is not a hard worker
            int drilled = career.TraitOf(id) == Trait.Hardworker ? 80 : 79;
            Assert.AreEqual((0, drilled), (career.Player(id).InjuredUntil, career.Player(id).Condition));
        }

        [Test]
        public void MoraleAndCohesion_FollowTheResultAndTheEleven()
        {
            Career career = AtMatchDay(1, Club);
            FriendlyMatch match = CleanMatch(career);
            MatchState state = match.Live.State;
            int side = career.NextFixture.Home == Club ? 0 : 1;
            state.Teams[side].Goals = 3;
            state.Teams[1 - side].Goals = 0;
            var squad = TestFiles.Content.Squad(Club);
            int starter = Starter(career, 4), unused = squad.First(id => !state.Performances.ContainsKey(id));
            state.Performances[starter].Goals = 1;
            // whatever the week's inbox did
            career.Player(starter).Morale = career.Player(unused).Morale = 55;
            career.State.Clubs.Single(c => c.Id == Club).Cohesion = 50;
            ClubState club = career.State.Clubs.Single(c => c.Id == Club);
            club.LastEleven = career.State.Lineup.Starters.Select(s => s.PlayerId).OrderBy(i => i).ToArray();
            Apply(career, career.NextFixture, match);
            // the values are tuned by the balance tool: the rule is which of them add up
            Tuning t = TestFiles.Content.Tuning;
            int Felt(int id, int change, Career.MoraleCause cause) => career.TraitMorale(id, change, cause);
            Assert.AreEqual(55 + Felt(starter, t.MoraleWin, Career.MoraleCause.Result)
                + Felt(starter, t.MoraleStarter, Career.MoraleCause.Bench) + Felt(starter, t.MoraleGoal, Career.MoraleCause.Goal),
                career.Player(starter).Morale);
            Assert.AreEqual(55 + Felt(unused, t.MoraleWin, Career.MoraleCause.Result)
                + Felt(unused, t.MoraleUnused, Career.MoraleCause.Bench), career.Player(unused).Morale);
            Assert.AreEqual(1, career.Player(unused).UnusedInRow);
            Assert.AreEqual(53, club.Cohesion);
            Assert.AreEqual(1, career.Player(starter).Apps);
            Assert.AreEqual(1, career.Player(starter).Goals);
            Assert.AreEqual(1, career.Player(starter).RatingCount);
            Assert.AreEqual(1, career.Player(starter).LastGoals);
            Assert.AreEqual(career.Player(starter).RatingSum, career.Player(starter).LastRating);
            Assert.AreEqual((0, 0), (career.Player(unused).LastGoals, career.Player(unused).LastRating));
        }

        [Test]
        public void Monday_PullsMoraleBackToTheMiddle()
        {
            Career career = AtMatchDay(1, Club);
            int high = TestFiles.Content.Squad(Club)[0], low = TestFiles.Content.Squad(Club)[1];
            career.Player(high).Morale = 95;
            career.Player(low).Morale = 15;
            PassTheRound(career);
            Tuning t = TestFiles.Content.Tuning;
            int target = career.MoraleTargetFor(Club), before = career.Player(high).Morale, under = career.Player(low).Morale;
            career.AdvanceDay();
            // rounded away from the target's distance, so it does arrive
            int Step(int gap) => (gap + t.MoraleDivisor - 1) / t.MoraleDivisor;
            Assert.AreEqual((before - Step(before - target), under + Step(target - under)),
                (career.Player(high).Morale, career.Player(low).Morale));
        }

        [Test]
        public void Veteran_RecoversOneLess()
        {
            Career career = TestFiles.NewCareer(1, Club);
            int old = career.State.Players.First(p => 2027 - TestFiles.Content.BirthYear(p.Id) >= 32).Id;
            career.Player(old).Condition = 50;
            career.State.Date++;
            career.RecoverDay();
            int stamina = career.Data.GetPlayer(old).Attributes[(int)Attr.Resistencia];
            Assert.AreEqual(50 + 4 + stamina / 25 - 1, career.Player(old).Condition);
        }
    }
}
