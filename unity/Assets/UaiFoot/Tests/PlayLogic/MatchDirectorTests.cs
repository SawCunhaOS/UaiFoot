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
            private int scored;

            public Run(int home, int away, ulong seed, int userSide, bool knockout)
            {
                var match = new FriendlyMatch(Data, home, away, seed, userSide, knockout);
                Session = new MatchSession(Data, home, away, match, userSide, (int)seed);
                Session.Director.Cue += OnCue;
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

            public void Play(System.Action<MatchSession, int> everyFrame = null)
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
