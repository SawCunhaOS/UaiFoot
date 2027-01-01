using System;
using System.Collections.Generic;
using System.IO;
using NUnit.Framework;
using UaiFoot.Core;
using UaiFoot.Game;
using UnityEngine;

namespace UaiFoot.Tests
{
    public class MatchDirectorTests
    {
        private const float Frame = 1f / 30f;
        // longest a single engine step may stay on screen
        private const float StepLimit = 60f;
        // a shot covers about 30 px in the longest frame (quiet tempo); a teleport covers far more
        private const float MaxBallStep = 45f;

        private static FriendlyData data;

        private static FriendlyData Data
        {
            get
            {
                if (data != null)
                    return data;
                var folder = new DirectoryInfo(Directory.GetCurrentDirectory());
                while (folder != null)
                {
                    string path = Path.Combine(folder.FullName, "Assets/UaiFoot/Resources/Data/friendly.json");
                    if (File.Exists(path))
                        return data = FriendlyData.Parse(File.ReadAllText(path));
                    folder = folder.Parent;
                }
                throw new FileNotFoundException("Assets/UaiFoot/Resources/Data/friendly.json");
            }
        }

        private sealed class Run
        {
            public MatchSession Session;
            public readonly List<MatchEvent> Cues = new List<MatchEvent>();
            public readonly List<string> Problems = new List<string>();
            public float Seconds, FirstHalfSeconds;
            public int Frames, CarriedFrames, PressedFrames, CrowdedFrames;
            public int QuietSteps, Celebrations;
            public float LongestBallStep;
            private int scored;
            private Vector2 lastBall;
            private bool lastSeen, lastParty;
            private MatchPhase lastPhase;
            // the side the engine gave the ball in a step with nothing else to show
            private int quietSide = -1, eventsBefore;
            private MatchPhase quietPhase;

            public Run(int home, int away, ulong seed, int userSide, bool knockout)
            {
                var match = new FriendlyMatch(Data, home, away, seed, userSide, knockout);
                Session = new MatchSession(Data, home, away, match, userSide, (int)seed);
                Session.Director.Cue += OnCue;
                Session.Stepped += () =>
                {
                    // the step before is fully on screen now: this one is only queued
                    MatchDirector director = Session.Director;
                    if (quietSide >= 0 && director.Phase == quietPhase)
                    {
                        QuietSteps++;
                        if (director.Possession != quietSide && Problems.Count < 20)
                            Problems.Add($"engine gave the ball to side {quietSide}, side {director.Possession} ended with it");
                    }
                    bool quiet = match.Events.Count == eventsBefore && !match.Finished;
                    quietSide = quiet ? match.PossessionSide : -1;
                    quietPhase = director.Phase;
                    eventsBefore = match.Events.Count;
                };
            }

            private void InspectFlow()
            {
                MatchDirector director = Session.Director;
                Ball ball = director.Ball;
                // a change of phase is a cut: both teams are placed again
                if (lastSeen && !ball.Hidden && director.Phase == lastPhase)
                {
                    float step = (ball.Pos - lastBall).magnitude;
                    LongestBallStep = Mathf.Max(LongestBallStep, step);
                    if (step > MaxBallStep && Problems.Count < 20)
                        Problems.Add($"ball jumped {step:0} px from {lastBall} to {ball.Pos}");
                }
                lastSeen = !ball.Hidden;
                lastBall = ball.Pos;
                lastPhase = director.Phase;

                bool openPlay = director.Phase != MatchPhase.PenaltyShootout && director.Phase != MatchPhase.Finished
                    && !Session.Match.Finished;
                bool party = false;
                for (int i = 0; openPlay && i < MatchDirector.RefereeIndex; i++)
                {
                    Actor a = director.Actors[i];
                    if (!a.Visible || a.Clip != "celebrate")
                        continue;
                    party = true;
                    if (Problems.Count >= 20)
                        continue;
                    bool inNet = PitchSpec.Goal(true).Contains(ball.Pos) || PitchSpec.Goal(false).Contains(ball.Pos);
                    if (!inNet)
                        Problems.Add($"ball at {ball.Pos} while actor {i} still celebrates");
                    var left = new Vector2(PitchSpec.Left, PitchSpec.MidY);
                    var right = new Vector2(PitchSpec.Right, PitchSpec.MidY);
                    if ((a.Pos - left).magnitude < 45f || (a.Pos - right).magnitude < 45f)
                        Problems.Add($"actor {i} celebrates in the goal mouth at {a.Pos}");
                    for (int j = 0; j < i; j++)
                    {
                        Actor b = director.Actors[j];
                        if (b.Visible && b.Clip == "celebrate" && (a.Pos - b.Pos).magnitude < 8f)
                            Problems.Add($"actors {j} and {i} celebrate on top of each other at {a.Pos}");
                    }
                }
                if (party && !lastParty)
                    Celebrations++;
                lastParty = party;
            }

            private void OnCue(MatchEvent e)
            {
                Cues.Add(e);
                if (e.Kind != MatchEventKind.Goal && e.Kind != MatchEventKind.OwnGoal)
                    return;
                MatchDirector director = Session.Director;
                int beneficiary = e.HomeScore + e.AwayScore > 0 && e.HomeScore > scored ? 0 : 1;
                scored = e.HomeScore;
                Rect goal = PitchSpec.Goal(director.AttacksRight(beneficiary));
                if (!goal.Contains(director.Ball.Pos))
                    Problems.Add($"{e}: ball at {director.Ball.Pos}, expected inside {goal}");
            }

            public void Play(Action<MatchSession, int> everyFrame = null)
            {
                float sinceStep = 0f;
                Session.Stepped += () => sinceStep = 0f;
                while (!Session.Over)
                {
                    if (FirstHalfSeconds == 0f && (Session.AtHalfTime || Session.Phase == MatchPhase.HalfTime))
                        FirstHalfSeconds = Seconds;
                    everyFrame?.Invoke(Session, Frames);
                    // the press that leaves the half time screen
                    if (Session.AtHalfTime)
                        Session.StartSecondHalf();
                    Session.Update(Frame);
                    Seconds += Frame;
                    sinceStep += Frame;
                    Frames++;
                    Inspect();
                    InspectFlow();
                    Assert.Less(sinceStep, StepLimit, "a play never finished");
                    Assert.Less(Seconds, 3600f, "the match never finished");
                }
            }

            private void Inspect()
            {
                MatchDirector director = Session.Director;
                for (int i = 0; i <= MatchDirector.RefereeIndex; i++)
                {
                    Actor a = director.Actors[i];
                    if (!a.Visible)
                        continue;
                    bool inside = a.Pos.x >= PitchSpec.Left && a.Pos.x <= PitchSpec.Right
                        && a.Pos.y >= PitchSpec.Top && a.Pos.y <= PitchSpec.Bottom + 30f;
                    if (!inside && Problems.Count < 20)
                        Problems.Add($"actor {i} out of bounds at {a.Pos}");
                }

                Vector2 ball = director.Ball.Pos;
                if (float.IsNaN(ball.x) || ball.x < 0f || ball.x > PitchSpec.Width || ball.y < 0f || ball.y > PitchSpec.Height)
                    Problems.Add($"ball left the art at {ball}");

                int carrier = director.Carrier;
                bool openPlay = Session.Phase == MatchPhase.FirstHalf || Session.Phase == MatchPhase.SecondHalf;
                if (!openPlay || carrier < 0 || director.Actors[carrier].Keeper)
                    return;
                CarriedFrames++;
                float nearest = float.MaxValue;
                int crowd = 0;
                for (int i = 0; i < MatchDirector.RefereeIndex; i++)
                {
                    Actor a = director.Actors[i];
                    if (!a.Visible || i == carrier)
                        continue;
                    float d = (a.Pos - director.Actors[carrier].Pos).magnitude;
                    if (a.Side != director.Actors[carrier].Side)
                        nearest = Mathf.Min(nearest, d);
                    if (d < 45f)
                        crowd++;
                }
                if (nearest < 60f)
                    PressedFrames++;
                if (crowd > 6)
                    CrowdedFrames++;
            }

            public void Check()
            {
                Assert.IsEmpty(Problems, string.Join("\n", Problems));
                CollectionAssert.AreEqual(Texts(Session.Match.Events), Texts(Cues), "every event is staged once, in order");
                Assert.IsFalse(Session.Director.Busy);
            }

            private static List<string> Texts(IReadOnlyList<MatchEvent> events)
            {
                var result = new List<string>();
                foreach (MatchEvent e in events)
                    result.Add(e.ToString());
                return result;
            }
        }

        private static int Club(int index) => Data.Clubs[index % Data.Clubs.Count].Id;

        [TestCase(0, 1, 1UL, false)]
        [TestCase(2, 9, 2UL, false)]
        [TestCase(30, 31, 3UL, false)]
        [TestCase(100, 7, 4UL, false)]
        [TestCase(12, 200, 5UL, true)]
        [TestCase(40, 41, 6UL, true)]
        public void WholeMatchIsStaged(int home, int away, ulong seed, bool knockout)
        {
            var run = new Run(Club(home), Club(away), seed, -1, knockout);
            run.Play();
            run.Check();
        }

        [Test]
        public void ManyMatchesIncludingShootoutsAreStaged()
        {
            var kinds = new HashSet<MatchEventKind>();
            for (ulong seed = 10; seed < 70; seed++)
            {
                var run = new Run(Club((int)seed), Club((int)seed + 97), seed, -1, true);
                run.Play();
                run.Check();
                foreach (MatchEvent e in run.Cues)
                    kinds.Add(e.Kind);
            }
            TestContext.WriteLine("kinds staged: " + string.Join(", ", kinds));
            CollectionAssert.IsSubsetOf(new[]
            {
                MatchEventKind.Goal, MatchEventKind.Shot, MatchEventKind.DifficultSave, MatchEventKind.Corner,
                MatchEventKind.Foul, MatchEventKind.Tackle, MatchEventKind.Substitution, MatchEventKind.ShootoutKick,
            }, kinds);
        }

        [Test]
        public void BallTravelsCelebrationsSpreadAndPossessionFollowsTheEngine()
        {
            int quiet = 0, celebrations = 0;
            float longest = 0f;
            for (ulong seed = 500; seed < 560; seed++)
            {
                var run = new Run(Club((int)seed), Club((int)seed + 53), seed, -1, true);
                run.Play();
                run.Check();
                quiet += run.QuietSteps;
                celebrations += run.Celebrations;
                longest = Mathf.Max(longest, run.LongestBallStep);
            }
            TestContext.WriteLine($"{quiet} quiet steps, {celebrations} celebrations, longest ball step {longest:0} px");
            Assert.Greater(quiet, 0);
            Assert.Greater(celebrations, 0);
        }

        [Test]
        public void ShotsEndWhereTheEngineSays()
        {
            var checkedShots = new Dictionary<ShotOutcome, int>();
            var missed = new List<string>();
            for (ulong seed = 600; seed < 660; seed++)
            {
                var run = new Run(Club((int)seed), Club((int)seed + 31), seed, -1, false);
                MatchDirector director = run.Session.Director;
                MatchEvent shot = default;
                bool watching = false, reached = false;
                Action close = () =>
                {
                    if (!watching)
                        return;
                    watching = false;
                    checkedShots.TryGetValue(shot.Shot.Outcome, out int n);
                    checkedShots[shot.Shot.Outcome] = n + 1;
                    if (!reached)
                        missed.Add($"seed {seed}: {shot} {shot.Shot.Outcome}");
                };
                director.Cue += e =>
                {
                    // the next cue of the move comes after the ball got there
                    close();
                    if (e.Kind != MatchEventKind.Shot)
                        return;
                    ShotOutcome outcome = e.Shot.Outcome;
                    if (outcome != ShotOutcome.Woodwork && outcome != ShotOutcome.Blocked)
                        return;
                    shot = e;
                    watching = true;
                    reached = false;
                };
                run.Play((session, frame) =>
                {
                    if (!watching)
                        return;
                    Vector2 ball = director.Ball.Pos;
                    if (shot.Shot.Outcome == ShotOutcome.Woodwork)
                    {
                        float x = PitchSpec.GoalLine(director.AttacksRight(director.SideOfClub(shot.ClubId)));
                        for (int post = -1; post <= 1; post += 2)
                            reached |= (ball - new Vector2(x, PitchSpec.MidY + post * PitchSpec.GoalHalfMouth)).magnitude < 14f;
                    }
                    else
                    {
                        int defending = 1 - director.SideOfClub(shot.ClubId);
                        for (int i = defending * 11; i < defending * 11 + 11; i++)
                            reached |= director.Actors[i].Visible && (ball - director.Actors[i].Pos).magnitude < 20f;
                    }
                });
                close();
                run.Check();
            }
            TestContext.WriteLine(string.Join(", ", checkedShots));
            Assert.IsEmpty(missed, string.Join("\n", missed));
            Assert.IsTrue(checkedShots.ContainsKey(ShotOutcome.Woodwork));
            Assert.IsTrue(checkedShots.ContainsKey(ShotOutcome.Blocked));
        }

        [Test]
        public void AttackingPosturePushesTheLinesUp()
        {
            float MeanDepth(Posture posture)
            {
                var match = new FriendlyMatch(Data, Club(0), Club(1), 1UL);
                var director = new MatchDirector(1, Club(0), Club(1));
                director.SetPosture(0, posture);
                director.SetLineups(match.OnPitch(0), match.OnPitch(1));
                for (int i = 0; i < 150; i++)
                    director.Update(Frame);
                float sum = 0f;
                int count = 0;
                for (int i = 0; i < MatchDirector.PlayersPerSide; i++)
                {
                    Actor a = director.Actors[i];
                    if (!a.Visible || a.Keeper)
                        continue;
                    // the home side attacks to the right in the first half
                    sum += a.Pos.x;
                    count++;
                }
                return sum / count;
            }

            Assert.Greater(MeanDepth(Posture.TudoAoAtaque), MeanDepth(Posture.Retranca) + 60f);
        }

        [Test]
        public void HalfLastsAboutTwoMinutesAtNormalSpeed()
        {
            float total = 0f;
            for (ulong seed = 1; seed <= 5; seed++)
            {
                var run = new Run(Club(3), Club(4), seed, -1, false);
                run.Play();
                TestContext.WriteLine($"seed {seed}: first half {run.FirstHalfSeconds:0}s, match {run.Seconds:0}s");
                total += run.FirstHalfSeconds;
            }
            Assert.That(total / 5f, Is.InRange(90f, 170f));
        }

        [Test]
        public void DefendersPressTheCarrierAndNobodySwarmsTheBall()
        {
            var run = new Run(Club(5), Club(6), 8UL, -1, false);
            run.Play();
            float pressed = (float)run.PressedFrames / run.CarriedFrames;
            float crowded = (float)run.CrowdedFrames / run.CarriedFrames;
            TestContext.WriteLine($"carrier closed down {pressed:P0} of the time, crowded {crowded:P1}");
            Assert.Greater(pressed, 0.5f);
            Assert.Less(crowded, 0.03f);
        }

        [Test]
        public void UserCommandsDuringPlayAreStaged()
        {
            var run = new Run(Club(0), Club(1), 21UL, 0, false);
            bool substituted = false, talked = false;
            run.Play((session, frame) =>
            {
                if (frame == 900)
                {
                    Assert.IsTrue(session.ChangePosture(Posture.Ofensiva).Ok);
                    IReadOnlyList<PitchPlayer> on = session.Match.OnPitch(0);
                    CommandResult result = session.Substitute(on[on.Count - 1].PlayerId, session.Match.Bench(0)[1]);
                    substituted = result.Ok;
                }
                if (!talked && session.AtHalfTime)
                    talked = session.TeamTalk(TeamTalk.Praise).Ok;
            });
            Assert.IsTrue(substituted);
            Assert.IsTrue(talked);
            Assert.IsTrue(run.Session.Match.Finished);
            run.Check();
        }

        [Test]
        public void SkipToEndFinishesTheMatch()
        {
            var run = new Run(Club(0), Club(1), 33UL, -1, true);
            for (int i = 0; i < 300; i++)
                run.Session.Update(Frame);
            run.Session.SkipToEnd();
            Assert.IsTrue(run.Session.Over);
            Assert.IsTrue(run.Session.Match.Finished);
        }

        [Test]
        public void SameSeedStagesTheSameWay()
        {
            var first = new Run(Club(2), Club(3), 44UL, -1, false);
            var second = new Run(Club(2), Club(3), 44UL, -1, false);
            for (int i = 0; i < 3000; i++)
            {
                first.Session.Update(Frame);
                second.Session.Update(Frame);
            }
            for (int i = 0; i <= MatchDirector.RefereeIndex; i++)
                Assert.AreEqual(first.Session.Director.Actors[i].Pos, second.Session.Director.Actors[i].Pos);
            Assert.AreEqual(first.Session.Director.Ball.Pos, second.Session.Director.Ball.Pos);
        }

        [Test]
        public void EveryEventKindHasNarration()
        {
            // events can only be built by the engine, so they are collected from real matches
            var seen = new HashSet<MatchEventKind>();
            for (ulong seed = 100; seed < 300; seed++)
            {
                var match = new FriendlyMatch(Data, Club((int)seed), Club((int)seed + 11), seed, -1, true);
                while (!match.Finished)
                    match.Step();
                foreach (MatchEvent e in match.Events)
                {
                    string text = Narration.Text(e, id => Data.GetPlayer(id).Name, id => Data.GetClub(id).Name);
                    Assert.AreNotEqual(e.Kind.ToString(), text);
                    seen.Add(e.Kind);
                }
            }
            TestContext.WriteLine("narrated: " + string.Join(", ", seen));
        }

        [Test]
        public void SearchIgnoresAccentsAndCase()
        {
            Assert.AreEqual("sao joao", TextSearch.Fold("São João "));
            Assert.AreEqual("atletico", TextSearch.Fold("ATLÉTICO"));
        }
    }
}
