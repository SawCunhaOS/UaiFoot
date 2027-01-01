// What the engine tells the staging. The Rust has no such data, so there is no golden for it: these check that it
// agrees with the events. That it draws nothing is what the goldens show.
using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public sealed class PresentationTests
    {
        private static FriendlyData Data => TestFiles.Data;

        private static FriendlyMatch NewMatch(int n, int userSide = -1) => new FriendlyMatch(
            Data, Data.Clubs[n * 5 % Data.Clubs.Count].Id, Data.Clubs[(n * 11 + 1) % Data.Clubs.Count].Id, (ulong)n,
            userSide, true);

        private static bool IsPlayed(MatchPhase phase) =>
            phase == MatchPhase.FirstHalf || phase == MatchPhase.SecondHalf
            || phase == MatchPhase.ExtraFirstHalf || phase == MatchPhase.ExtraSecondHalf;

        [Test]
        public void Possession_side_is_told_for_every_minute_played_and_for_nothing_else()
        {
            for (int n = 0; n < 20; n++)
            {
                FriendlyMatch match = NewMatch(n);
                Assert.That(match.PossessionSide, Is.EqualTo(-1));
                var minutes = new int[2];
                while (!match.Finished)
                {
                    MatchPhase phase = match.Phase;
                    match.Step();
                    if (IsPlayed(phase))
                    {
                        Assert.That(match.PossessionSide, Is.InRange(0, 1));
                        minutes[match.PossessionSide]++;
                    }
                    else
                    {
                        Assert.That(match.PossessionSide, Is.EqualTo(-1), phase.ToString());
                    }
                }
                Assert.That(minutes, Is.EqualTo(match.Live.State.Possession));
            }
        }

        [Test]
        public void Shots_tell_how_they_went_in_agreement_with_the_events()
        {
            var outcomes = new HashSet<ShotOutcome>();
            var origins = new HashSet<ShotOrigin>();
            for (int n = 0; n < 400; n++)
            {
                FriendlyMatch match = NewMatch(n);
                while (!match.Finished)
                {
                    List<MatchEvent> step = match.Step().ToList();
                    for (int i = 0; i < step.Count; i++)
                    {
                        MatchEvent e = step[i];
                        string at = $"match {n}: {e}";
                        if (e.Kind == MatchEventKind.OwnGoal)
                        {
                            Assert.That((e.Shot.Origin, e.Shot.Outcome), Is.EqualTo((ShotOrigin.OpenPlay, ShotOutcome.Goal)), at);
                        }
                        else if (e.Kind != MatchEventKind.Shot && e.Kind != MatchEventKind.Goal)
                        {
                            Assert.That((e.Shot.Origin, e.Shot.Outcome, e.Shot.Deflected),
                                Is.EqualTo((ShotOrigin.Unknown, ShotOutcome.Unknown, false)), at);
                        }
                        if (e.Kind != MatchEventKind.Shot)
                        {
                            continue;
                        }
                        ShotInfo shot = e.Shot;
                        origins.Add(shot.Origin);
                        outcomes.Add(shot.Outcome);
                        bool Follows(MatchEventKind kind) => step.Skip(i + 1).Any(x => x.Kind == kind);
                        bool Preceded(MatchEventKind kind) => step.Take(i).Any(x => x.Kind == kind);

                        Assert.That(shot.Origin, Is.Not.EqualTo(ShotOrigin.Unknown), at);
                        Assert.That(shot.Origin == ShotOrigin.Penalty, Is.EqualTo(Preceded(MatchEventKind.PenaltyAwarded)), at);
                        if (shot.Origin == ShotOrigin.DirectFreeKick)
                        {
                            Assert.That(Preceded(MatchEventKind.Foul), Is.True, at);
                        }
                        Assert.That(shot.Outcome == ShotOutcome.Unknown,
                            Is.EqualTo(shot.Origin == ShotOrigin.DirectFreeKick && shot.Outcome != ShotOutcome.Goal), at);
                        Assert.That(shot.Outcome == ShotOutcome.Goal, Is.EqualTo(Follows(MatchEventKind.Goal)), at);
                        Assert.That(shot.Outcome == ShotOutcome.HardSave, Is.EqualTo(Follows(MatchEventKind.DifficultSave)), at);
                        if (shot.Outcome == ShotOutcome.Goal)
                        {
                            ShotInfo goal = step.First(x => x.Kind == MatchEventKind.Goal).Shot;
                            Assert.That((goal.Origin, goal.Outcome, goal.Deflected), Is.EqualTo((shot.Origin, shot.Outcome, shot.Deflected)), at);
                        }
                        if (shot.Outcome == ShotOutcome.Blocked)
                        {
                            Assert.That(shot.Deflected, Is.True, at);
                        }
                    }
                }
            }
            Assert.That(outcomes, Is.EquivalentTo(System.Enum.GetValues(typeof(ShotOutcome))));
            Assert.That(origins, Is.EquivalentTo(new[] { ShotOrigin.OpenPlay, ShotOrigin.DirectFreeKick, ShotOrigin.Penalty }));
        }

        [Test]
        public void Posture_and_formation_show_the_users_and_the_ais_changes()
        {
            FriendlyMatch match = NewMatch(3, 0);
            Club home = Data.GetClub(Data.Clubs[15].Id);
            Assert.That(match.Formation(0), Is.EqualTo(home.DefaultLineup.Formation));
            Assert.That(match.Posture(0), Is.EqualTo(home.DefaultLineup.Posture));
            match.Step();
            Assert.That(match.ChangePosture(Posture.Retranca).Ok, Is.True);
            Assert.That(match.Posture(0), Is.EqualTo(Posture.Retranca));

            bool aiChanged = false;
            for (int n = 0; n < 20 && !aiChanged; n++)
            {
                FriendlyMatch other = NewMatch(n);
                Posture before = other.Posture(0);
                while (!other.Finished && !aiChanged)
                {
                    other.Step();
                    aiChanged = other.Posture(0) != before;
                }
            }
            Assert.That(aiChanged, Is.True);
        }
    }
}
