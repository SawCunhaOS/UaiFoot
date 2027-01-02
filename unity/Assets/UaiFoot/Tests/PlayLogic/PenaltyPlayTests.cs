using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using Newtonsoft.Json.Linq;
using NUnit.Framework;
using UaiFoot.Core;
using UaiFoot.Game;
using UnityEngine;

namespace UaiFoot.Tests
{
    public class PenaltyPlayTests
    {
        private static string Root
        {
            get
            {
                var folder = new DirectoryInfo(Directory.GetCurrentDirectory());
                while (folder != null && !Directory.Exists(Path.Combine(folder.FullName, "Assets/UaiFoot")))
                    folder = folder.Parent;
                return Path.Combine(folder.FullName, "Assets/UaiFoot/Resources");
            }
        }

        private static IEnumerable<PenaltyChoreography> Plans(PenaltyOutcome outcome) =>
            Enumerable.Range(0, 500).Select(i => PenaltyChoreography.For(outcome, PenaltyChoreography.Seed(9, i, 1)));

        private static int DiveSide(KeeperMove move) =>
            move == KeeperMove.StayCentre ? 0
            : move == KeeperMove.DiveLeftLow || move == KeeperMove.DiveLeftHigh ? -1 : 1;

        [Test]
        public void On_a_save_the_keeper_goes_where_the_ball_goes()
        {
            foreach (PenaltyChoreography plan in Plans(PenaltyOutcome.Saved))
            {
                Assert.That(plan.Result, Is.EqualTo(PenaltyResult.Saved));
                Assert.That(DiveSide(plan.Keeper), Is.EqualTo(plan.Side), plan.Target);
                Assert.That(plan.Late, Is.False);
                if (plan.Side != 0)
                    Assert.That(plan.Keeper.ToString().EndsWith("High"), Is.EqualTo(plan.High), plan.Target);
            }
        }

        [Test]
        public void On_a_goal_the_keeper_goes_the_wrong_way_or_arrives_late()
        {
            List<PenaltyChoreography> plans = Plans(PenaltyOutcome.Scored).ToList();

            Assert.That(plans.All(p => p.Result == PenaltyResult.Goal), Is.True);
            Assert.That(plans.All(p => p.Late || DiveSide(p.Keeper) != p.Side), Is.True);
            Assert.That(plans.Any(p => p.Late), Is.True);
            Assert.That(plans.Select(p => p.Target).Distinct().Count(), Is.EqualTo(6));
        }

        [Test]
        public void A_miss_never_ends_inside_the_goal_and_the_post_only_hits_the_frame()
        {
            Assert.That(Plans(PenaltyOutcome.Missed).Select(p => p.Result).Distinct(), Is.EquivalentTo(
                new[] { PenaltyResult.Post, PenaltyResult.Bar, PenaltyResult.Wide, PenaltyResult.Over }));
            Assert.That(Plans(PenaltyOutcome.Woodwork).Select(p => p.Result).Distinct(),
                Is.EquivalentTo(new[] { PenaltyResult.Post, PenaltyResult.Bar }));
        }

        [Test]
        public void The_same_seed_stages_the_same_kick()
        {
            uint seed = PenaltyChoreography.Seed(12345678901UL, 77, 3);
            PenaltyChoreography a = PenaltyChoreography.For(PenaltyOutcome.Scored, seed);
            PenaltyChoreography b = PenaltyChoreography.For(PenaltyOutcome.Scored, PenaltyChoreography.Seed(12345678901UL, 77, 3));

            Assert.That((a.Target, a.Keeper, a.Late), Is.EqualTo((b.Target, b.Keeper, b.Late)));
        }

        [TestCase(true, 5f, 7f)]
        [TestCase(false, 2f, 3f)]
        public void The_staging_lasts_what_was_asked_and_a_key_goes_to_the_result_then_out(bool full, float least, float most)
        {
            PenaltyTimeline times = PenaltyTimeline.For(full, false);

            Assert.That(times.End, Is.InRange(least, most));
            Assert.That(new[] { 0f, times.Cut, times.Placed, times.Whistle, times.RunUp, times.Strike, times.Launch,
                times.Impact, times.Word, times.End }, Is.Ordered);
            float result = times.Skip(0.1f);
            Assert.That(result, Is.GreaterThanOrEqualTo(times.Word).And.LessThan(times.End));
            Assert.That(times.Skip(result), Is.EqualTo(times.End));
            Assert.That(PenaltyTimeline.For(full, true).End, Is.LessThan(times.End));
        }

        [Test]
        public void The_ball_starts_on_the_spot_and_reaches_its_target_at_the_impact()
        {
            var layout = new PenaltyLayout();
            foreach (PenaltyOutcome outcome in (PenaltyOutcome[])Enum.GetValues(typeof(PenaltyOutcome)))
            {
                PenaltyChoreography plan = PenaltyChoreography.For(outcome, 5);
                PenaltyTimeline times = PenaltyTimeline.For(true, false);

                PenaltyBall ready = PenaltyBall.At(plan, layout, times, times.Whistle);
                PenaltyBall arriving = PenaltyBall.At(plan, layout, times, times.Impact - 0.001f);

                Assert.That(ready.Position, Is.EqualTo(layout.Spot));
                Assert.That(ready.Size, Is.EqualTo(1));
                Assert.That(Vector2.Distance(arriving.Position, layout.Target(plan.Target)), Is.LessThan(3f), plan.Target);
                Assert.That(arriving.Size, Is.GreaterThanOrEqualTo(4));
            }
        }

        [Test]
        public void A_third_of_the_matches_are_at_night_and_every_shootout_is()
        {
            List<ulong> matches = Enumerable.Range(1, 3000).Select(i => (ulong)i).ToList();

            Assert.That(matches.Count(m => PenaltyChoreography.Night(m, false)), Is.InRange(850, 1150));
            Assert.That(matches.All(m => PenaltyChoreography.Night(m, true)), Is.True);
        }

        [Test]
        public void No_second_holds_more_than_three_flashes()
        {
            var limit = new FlashLimit();

            List<float> shown = Enumerable.Range(0, 100).Select(i => i * 0.1f).Where(limit.Allow).ToList();

            Assert.That(shown.Count, Is.GreaterThanOrEqualTo(9));
            for (int i = 3; i < shown.Count; i++)
                Assert.That(shown[i] - shown[i - 3], Is.GreaterThanOrEqualTo(1f - 0.0001f));
            Assert.That(limit.Allow(0f), Is.True, "the clock starting again does not keep the flash off");
        }

        private static bool Yellow(Color32 c) => c.r > 180 && c.g > 140 && c.b < 110;

        [Test]
        public void No_keeper_wears_the_referees_yellow_and_the_two_never_match()
        {
            FriendlyData data = FriendlyData.Parse(File.ReadAllText(Path.Combine(Root, "Data/friendly.json")));
            List<Color32> shirts = data.Clubs.SelectMany(c => c.Kits).Select(k => KitPainter.Hex(k.Shirt)).ToList();

            foreach (Color32 home in shirts)
                foreach (Color32 away in shirts)
                {
                    KitColors first = KitPainter.Keeper(0, home, away);
                    KitColors second = KitPainter.Keeper(1, home, away);

                    Assert.That(Yellow(first.Shirt) || Yellow(second.Shirt), Is.False);
                    Assert.That(KitPainter.Distance(first.Shirt, second.Shirt), Is.GreaterThan(0));
                }
        }

        [Test]
        public void A_ball_held_in_the_middle_is_in_the_keepers_picture_and_not_drawn_apart()
        {
            PenaltyChoreography held = Plans(PenaltyOutcome.Saved).First(p => p.Side == 0);
            PenaltyTimeline times = PenaltyTimeline.For(true, false);

            Assert.That(PenaltyBall.At(held, new PenaltyLayout(), times, times.Impact).Visible, Is.False);
        }

        [Test]
        public void The_layout_of_the_art_has_every_target_the_choreography_asks_for()
        {
            JObject root = JObject.Parse(File.ReadAllText(Path.Combine(Root, "UI16/extra/extra16.json")));
            JToken goal = root["pieces"].First(p => (string)p["name"] == "penalty/goal-day");
            JToken night = root["pieces"].First(p => (string)p["name"] == "penalty/goal");
            PenaltyLayout layout = PenaltyLayout.Parse((JObject)goal["layout"]);

            Assert.That(JToken.DeepEquals(night["layout"], goal["layout"]), Is.True);
            Assert.That(layout.KickerReact, Is.EqualTo(new Vector2(190, 252)));
            foreach (PenaltyOutcome outcome in (PenaltyOutcome[])Enum.GetValues(typeof(PenaltyOutcome)))
                foreach (PenaltyChoreography plan in Plans(outcome))
                {
                    Assert.IsTrue(((JObject)goal["layout"]["targets"]).ContainsKey(plan.Target), plan.Target);
                    Assert.DoesNotThrow(() => layout.Target(plan.Target));
                }
        }

        [Test]
        public void Every_penalty_of_the_engine_is_found_with_its_outcome_and_the_board_adds_up()
        {
            FriendlyData data = FriendlyData.Parse(File.ReadAllText(Path.Combine(Root, "Data/friendly.json")));
            int home = data.Clubs[3].Id, away = data.Clubs[4].Id;
            int inPlay = 0, shootouts = 0;
            for (ulong seed = 1; seed <= 400 && (inPlay < 5 || shootouts < 5); seed++)
            {
                var match = new FriendlyMatch(data, home, away, seed, -1, true);
                var calls = new List<PenaltyCall>();
                int seen = 0;
                while (!match.Finished)
                {
                    match.Step();
                    PenaltyCall call = PenaltyCall.Find(match.Events, seen, home,
                        side => match.OnPitch(side).First(p => p.Position == UaiFoot.Core.Position.Gol).PlayerId);
                    seen = match.Events.Count;
                    if (call != null)
                        calls.Add(call);
                }
                Assert.That(calls.Count(c => !c.Shootout),
                    Is.EqualTo(match.Events.Count(e => e.Kind == MatchEventKind.PenaltyAwarded)), $"seed {seed}");
                Assert.That(calls.All(c => c.KeeperId >= 0 && c.TakerId >= 0), Is.True);
                inPlay += calls.Count(c => !c.Shootout);
                foreach (PenaltyCall call in calls.Where(c => !c.Shootout && c.Outcome == PenaltyOutcome.Scored))
                    Assert.That(match.Events.Any(e => e.Kind == MatchEventKind.Goal && e.PlayerId == call.TakerId), Is.True);

                List<PenaltyCall> kicks = calls.Where(c => c.Shootout).ToList();
                if (kicks.Count == 0)
                    continue;
                shootouts++;
                Assert.That(kicks.Select(c => c.Kick), Is.EqualTo(Enumerable.Range(1, kicks.Count)));
                Assert.That(kicks.Take(kicks.Count - 1).All(c => c.Winner < 0), Is.True);
                Assert.That(kicks[kicks.Count - 1].Winner, Is.GreaterThanOrEqualTo(0));
                ShootoutBoard board = ShootoutBoard.After(match.Events, home, kicks.Count);
                Assert.That(board.Score, Is.EqualTo(match.ShootoutScore));
                Assert.That(board.SuddenDeath, Is.EqualTo(kicks.Count > 10));
                Assert.That(ShootoutBoard.After(match.Events, home, 0).Marks.SelectMany(m => m),
                    Is.All.EqualTo(ShootoutBoard.Pending));
            }
            Assert.That(inPlay, Is.GreaterThanOrEqualTo(5));
            Assert.That(shootouts, Is.GreaterThanOrEqualTo(5));
        }
    }
}
