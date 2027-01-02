using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    /// <summary>The approaches and postures inside a match.</summary>
    public class PlanTests
    {
        private static FriendlyData Data => TestFiles.Content.Base;

        private static (int Home, int Away) Clubs
        {
            get
            {
                int[] ids = TestFiles.Content.Divisions[2].ClubIds;
                return (ids[0], ids[1]);
            }
        }

        private static FriendlyMatch NewMatch(ulong seed, int userSide = 0) =>
            new FriendlyMatch(Data, Clubs.Home, Clubs.Away, seed, userSide);

        private static SidePlan Plan(FriendlyMatch match, int side) => match.Live.State.Teams[side].Plan;

        private static void Set(FriendlyMatch match, int side, Approach approach)
        {
            SidePlan plan = Plan(match, side);
            plan.Fits = new int[Approaches.Count];
            plan.Main = approach;
            plan.Use(approach);
        }

        /// <summary>Both sides keep this posture to the end: no reaction to the score.</summary>
        private static void Hold(FriendlyMatch match, int side, Posture posture)
        {
            Team team = match.Live.State.Teams[side];
            team.Tactic.ChangePosture(posture);
            team.Tactic.BasePosture = null;
            team.Recalculate(11);
        }

        private static void PlayTo(FriendlyMatch match, int minute)
        {
            while (match.Clock.Minute < minute && !match.Finished)
            {
                match.Step();
            }
        }

        private static List<string> Play(FriendlyMatch match, int changeAt = int.MaxValue, Approach to = default)
        {
            var log = new List<string>();
            while (!match.Finished)
            {
                if (match.Clock.Minute == changeAt && match.ApproachChangesLeft == 1)
                {
                    Assert.IsTrue(match.ChangeApproach(to).Ok);
                }
                foreach (MatchEvent e in match.Step())
                {
                    if (e.Kind != MatchEventKind.ApproachChanged)
                    {
                        log.Add(e.ToString());
                    }
                }
                log.Add("ball " + match.PossessionSide);
            }
            return log;
        }

        [Test]
        public void ChangeWithTheSameNumbers_LeavesEveryEventAndPossessionAsItWas()
        {
            // both beat ShortPassing, with the same rehearsal and no fit: any difference would be a draw out of order
            for (ulong seed = 1; seed <= 10; seed++)
            {
                FriendlyMatch stays = NewMatch(seed), changes = NewMatch(seed);
                foreach (FriendlyMatch m in new[] { stays, changes })
                {
                    Set(m, 0, Approach.HighPress);
                    Set(m, 1, Approach.ShortPassing);
                }

                CollectionAssert.AreEqual(Play(stays), Play(changes, 30, Approach.Wings), "seed " + seed);
            }
        }

        [Test]
        public void ChangeAtMinute30_TakesEffectAt35_AndTheSecondOfTheHalfIsRefused()
        {
            FriendlyMatch match = NewMatch(3);
            Set(match, 0, Approach.HighPress);
            PlayTo(match, 30);

            Assert.IsTrue(match.ChangeApproach(Approach.Wings).Ok);
            CommandResult second = match.ChangeApproach(Approach.LongBall);

            Assert.IsFalse(second.Ok);
            Assert.AreEqual("Uma troca por tempo, chefe.", second.Reason);
            Assert.AreEqual(0, match.ApproachChangesLeft);
            PlayTo(match, 34);
            Assert.AreEqual(Approach.HighPress, match.KnownApproach(0));
            MatchEvent changed = match.Step().Single(e => e.Kind == MatchEventKind.ApproachChanged && e.ClubId == Clubs.Home);
            Assert.AreEqual(35, changed.Minute);
            Assert.AreEqual((int)Approach.Wings, changed.Detail);
            Assert.AreEqual(Approach.Wings, match.KnownApproach(0));
        }

        [Test]
        public void ChangeAtHalfTime_IsFreeAndEntersAtMinute46()
        {
            FriendlyMatch match = NewMatch(3);
            Set(match, 0, Approach.HighPress);
            PlayTo(match, 40);
            Assert.IsTrue(match.ChangeApproach(Approach.Wings).Ok);
            while (match.Phase != MatchPhase.HalfTime)
            {
                match.Step();
            }

            Assert.AreEqual(1, match.ApproachChangesLeft);
            Assert.IsTrue(match.ChangeApproach(Approach.LongBall).Ok);
            Assert.IsTrue(match.ChangeApproach(Approach.CounterAttack).Ok);
            match.Step();
            MatchEvent changed = match.Step().Single(e => e.Kind == MatchEventKind.ApproachChanged && e.ClubId == Clubs.Home);

            Assert.AreEqual(46, changed.Minute);
            Assert.AreEqual((int)Approach.CounterAttack, changed.Detail);
            Assert.AreEqual(1, match.ApproachChangesLeft, "the half-time change is free");
        }

        [Test]
        public void ChangeInTheLastMinutesOfAHalf_TakesEffectWithTheNextOne()
        {
            FriendlyMatch match = NewMatch(3);
            Set(match, 0, Approach.HighPress);
            while (match.Phase != MatchPhase.HalfTime)
            {
                if (match.Clock.Minute == 45 && match.ApproachChangesLeft == 1)
                {
                    Assert.IsTrue(match.ChangeApproach(Approach.Wings).Ok);
                }
                match.Step();
            }
            match.Step();

            Assert.AreEqual(46, match.Step().Single(e => e.Kind == MatchEventKind.ApproachChanged && e.ClubId == Clubs.Home).Minute);
        }

        [Test]
        public void OtherSideOnItsSecondApproach_IsToldAtMinute15()
        {
            FriendlyMatch match = NewMatch(5);
            Set(match, 1, Approach.HighPress);
            Plan(match, 1).Main = Approach.LongBall;
            PlayTo(match, 14);
            Assert.AreEqual(Approach.LongBall, match.KnownApproach(1));

            MatchEvent told = match.Step().Single(e => e.Kind == MatchEventKind.ApproachChanged);

            Assert.AreEqual(15, told.Minute);
            Assert.AreEqual(Clubs.Away, told.ClubId);
            Assert.AreEqual(Approach.HighPress, match.KnownApproach(1));
        }

        [Test]
        public void ChancePercent_IsTheProductOfBothPostures_WithoutADuel()
        {
            int[] own = { 4300, 7700, 10000, 12300, 14500 }, concede = { 4300, 7350, 10000, 12080, 15600 };
            FriendlyMatch match = NewMatch(1);
            Set(match, 0, Approach.Wings);
            Set(match, 1, Approach.Wings);
            match.Step();
            for (int mine = 0; mine < 5; mine++)
            {
                for (int theirs = 0; theirs < 5; theirs++)
                {
                    Hold(match, 0, (Posture)mine);
                    Hold(match, 1, (Posture)theirs);

                    (int ours, int them) = match.ChancePercent(0);

                    Assert.AreEqual(own[mine] * concede[theirs] / 1000000, ours, $"{(Posture)mine} x {(Posture)theirs}");
                    Assert.AreEqual(own[theirs] * concede[mine] / 1000000, them, $"{(Posture)mine} x {(Posture)theirs}");
                }
            }
        }

        [Test]
        public void RetrancaOnBothSides_ScoresLessThanHalfTheGoalsOfEquilibrada()
        {
            int Goals(Posture posture)
            {
                int goals = 0;
                for (ulong seed = 1; seed <= 400; seed++)
                {
                    FriendlyMatch match = NewMatch(seed, -1);
                    Hold(match, 0, posture);
                    Hold(match, 1, posture);
                    SeasonPlay.Finish(match);
                    goals += match.Score(0) + match.Score(1);
                }
                return goals;
            }

            Assert.Less(Goals(Posture.Retranca) * 2, Goals(Posture.Equilibrada));
        }

        [Test]
        public void InjuryFactor_ScalesTheRiskOfThatSideOnly()
        {
            int home = 0, away = 0;
            for (ulong seed = 1; seed <= 60; seed++)
            {
                FriendlyMatch match = NewMatch(seed, -1);
                Plan(match, 0).InjuryBps = 0;
                SeasonPlay.Finish(match);
                home += match.Events.Count(e => e.Kind == MatchEventKind.Injury && e.ClubId == Clubs.Home);
                away += match.Events.Count(e => e.Kind == MatchEventKind.Injury && e.ClubId == Clubs.Away);
            }

            Assert.AreEqual(0, home);
            Assert.Greater(away, 0);
        }

        [Test]
        public void SevenPlayersAndASideWithoutPlan_PlayToTheEnd()
        {
            for (ulong seed = 1; seed <= 10; seed++)
            {
                FriendlyMatch match = NewMatch(seed, -1);
                match.Live.State.Teams[0].Plan = null;
                Team short7 = match.Live.State.Teams[1];
                short7.Players.RemoveRange(short7.Players.Count - 4, 4);

                // its own chances have no duel and no fit; the other side keeps its fit
                Assert.AreEqual(100, match.ChancePercent(0).Ours);
                Assert.DoesNotThrow(() => SeasonPlay.Finish(match));
                Assert.AreEqual(DuelResult.Even, match.DuelFor(0));
                Assert.IsNull(match.KnownApproach(0));
            }
        }

        [Test]
        public void MenuFriendly_GivesBothSidesTheirBestApproachRehearsedAt70()
        {
            FriendlyMatch match = NewMatch(1);

            for (int side = 0; side < 2; side++)
            {
                SidePlan plan = Plan(match, side);
                Assert.AreEqual(70, plan.Rehearsal);
                Assert.AreEqual(plan.Fits.Max(), plan.FitBps);
                Assert.AreEqual(plan.Main, match.KnownApproach(side));
            }
        }
    }
}
