// The parity with the Rust engine: same input and seed, same events, result, performances and ratings.
// The goldens are written by tools/parity-export; never edit them by hand.
using System.Collections.Generic;
using System.Linq;
using Newtonsoft.Json.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public sealed class GoldenTests
    {
        private static readonly JArray Matches = TestFiles.Golden("matches.json");
        private static readonly JArray UserMatches = TestFiles.Golden("user.json");

        private static IEnumerable<TestCaseData> Cases(JArray goldens, string set) =>
            goldens.Select((g, i) => new TestCaseData(i).SetName($"{set}_{(int)g["id"]:000}_{((string)g["kind"]).Replace('-', '_')}"));

        private static IEnumerable<TestCaseData> MatchCases() => Cases(Matches, "match");

        private static IEnumerable<TestCaseData> UserCases() => Cases(UserMatches, "user");

        [Test]
        public void There_are_enough_goldens_of_every_kind()
        {
            Assert.That(Matches.Count, Is.GreaterThanOrEqualTo(200));
            Assert.That(UserMatches.Count, Is.GreaterThan(0));
            var kinds = new HashSet<int>(Matches.SelectMany(g => g["events"]).Select(e => (int)e[0]));
            kinds.UnionWith(UserMatches.SelectMany(g => g["events"]).Select(e => (int)e[0]));
            Assert.That(kinds, Is.EquivalentTo(Enumerable.Range(0, (int)MatchEventKind.TeamTalkHeard + 1)));
        }

        [TestCaseSource(nameof(MatchCases))]
        public void Match_equals_the_rust_one(int index)
        {
            JToken golden = Matches[index];
            ulong seed = ulong.Parse((string)golden["seed"]);
            string name = $"golden match {(int)golden["id"]} ({(string)golden["kind"]})";
            FriendlyMatch match;
            if ((string)golden["kind"] == "session")
            {
                // the public way: the facade picks lineups, referee and match id by itself
                match = new FriendlyMatch(TestFiles.Data, (int)golden["home"], (int)golden["away"], seed, -1, (bool)golden["knockout"]);
            }
            else
            {
                JToken input = golden["input"];
                FriendlyData data = DataFor(input);
                match = new FriendlyMatch(data, Input(data, input), seed, -1);
            }
            for (int steps = 0; !match.Finished; steps++)
            {
                Assert.That(steps, Is.LessThan(1000), name + " does not end");
                match.Step();
            }
            Compare(name, golden, match);
        }

        [TestCaseSource(nameof(UserCases))]
        public void User_match_equals_the_rust_one(int index)
        {
            JToken golden = UserMatches[index];
            ulong seed = ulong.Parse((string)golden["seed"]);
            string name = $"golden user match {(int)golden["id"]}";
            JToken input = golden["input"];
            FriendlyData data = DataFor(input);
            var match = new FriendlyMatch(data, Input(data, input), seed, (int)golden["side"]);
            var commands = (JArray)golden["commands"];
            int next = 0;
            for (int steps = 0; !match.Finished; steps++)
            {
                Assert.That(steps, Is.LessThan(1000), name + " does not end");
                for (; next < commands.Count && (int)commands[next][0] == steps; next++)
                {
                    JToken c = commands[next];
                    int a = (int)c[2], b = (int)c[3];
                    CommandResult result = (int)c[1] == 0 ? match.Substitute(a, b)
                        : (int)c[1] == 1 ? match.ChangePosture((Posture)a)
                        : match.TeamTalk((TeamTalk)a);
                    Assert.That(result.Ok, Is.EqualTo((bool)c[4]),
                        $"{name}: command {next} {c.ToString(Newtonsoft.Json.Formatting.None)} at step {steps}: {result.Reason}");
                }
                match.Step();
            }
            Assert.That(next, Is.EqualTo(commands.Count), name + ": commands left over");
            Compare(name, golden, match);
        }

        /// <summary>The shared data, or a private copy with what the golden changes in the world.</summary>
        private static FriendlyData DataFor(JToken input)
        {
            if (input["players"] == null && input["refereeStats"] == null && input["minOnPitch"] == null)
            {
                return TestFiles.Data;
            }
            FriendlyData data = TestFiles.NewData();
            foreach (JToken p in input["players"] ?? new JArray())
            {
                Player player = data.GetPlayer((int)p[0]);
                player.Morale = (int)p[1];
                player.Condition = (int)p[2];
                player.Streak = (int)p[4];
            }
            if (input["refereeStats"] != null)
            {
                Referee referee = data.Referees.Find(r => r.Id == (int)input["referee"]);
                referee.Precision = (int)input["refereeStats"][0];
                referee.Strictness = (int)input["refereeStats"][1];
                referee.Fitness = (int)input["refereeStats"][2];
            }
            if (input["minOnPitch"] != null)
            {
                data.Laws.MinOnPitch = (int)input["minOnPitch"];
            }
            return data;
        }

        private static MatchInput Input(FriendlyData data, JToken input)
        {
            int referee = (int)input["referee"];
            JToken aggregate = input["aggregate"], var = input["var"];
            return new MatchInput
            {
                Match = (int)input["match"],
                Days = data.Date,
                Type = (MatchType)(int)input["kind"],
                Home = FriendlyData.ParseLineup(input["home"]),
                Away = FriendlyData.ParseLineup(input["away"]),
                Chaos = (int)input["chaos"],
                Limit = (SubstitutionLimit)(int)input["limit"],
                Referee = referee < 0 ? null : data.Referees.Find(r => r.Id == referee),
                Var = var == null ? null : new VarSwitches { SemiAutomatic = (bool)var[0], Corners = (bool)var[1] },
                Tiebreak = (TiebreakMode)(int)input["tiebreak"],
                PriorAggregate = aggregate == null ? ((int, int)?)null : ((int)aggregate[0], (int)aggregate[1]),
                Neutral = (bool)input["neutral"],
            };
        }

        private static string Text(EngineEvent e)
        {
            var values = new List<int> { (int)e.Kind, e.Minute, e.Stoppage, e.Club, e.Player, e.Other, e.Detail };
            if (e.Kind == MatchEventKind.DecisionReviewed)
            {
                values.AddRange(new[] { e.A, e.B, e.C, e.D, e.E });
            }
            else if (e.Kind == MatchEventKind.ShootoutKick)
            {
                values.AddRange(new[] { e.A, e.B, e.C });
            }
            else if (e.Kind == MatchEventKind.ShootoutEnded)
            {
                values.AddRange(new[] { e.B, e.C });
            }
            return $"{e.Kind} [{string.Join(",", values)}]";
        }

        private static string Text(JToken e) => $"{(MatchEventKind)(int)e[0]} [{string.Join(",", e.Select(v => (int)v))}]";

        private static void Compare(string name, JToken golden, FriendlyMatch match)
        {
            MatchState state = match.Live.State;
            List<EngineEvent> events = match.Live.Events;
            var expected = (JArray)golden["events"];
            for (int i = 0; i < expected.Count || i < events.Count; i++)
            {
                string want = i < expected.Count ? Text(expected[i]) : "(no event)";
                string got = i < events.Count ? Text(events[i]) : "(no event)";
                if (want != got)
                {
                    Assert.Fail($"{name}: first divergence at event {i}: expected {want}, actual {got}");
                }
            }

            int[] shootout = match.ShootoutScore ?? new[] { -1, -1 };
            int[] result =
            {
                match.Score(0), match.Score(1), state.Stoppage[0], state.Stoppage[1],
                shootout[0], shootout[1], state.TiebreakWinner ?? -1,
            };
            Assert.That(result, Is.EqualTo(golden["result"].Select(v => (int)v)), name + ": result");

            if (golden["perf"] != null)
            {
                string[] performances = state.Performances.Values.Select(p => string.Join(",", new[]
                {
                    p.Player, p.Club, p.Starter ? 1 : 0, (int)p.Position, p.Strength, p.Minutes, p.Goals, p.Assists,
                    p.PenaltiesWon, p.ShotsOnTarget, p.Tackles, p.Clearances, p.KeyPasses, p.Crosses, p.FoulsWon,
                    p.Saves, p.Conceded, p.PenaltiesMissed, p.Fouls, p.Yellows, p.SentOff ? 1 : 0, p.OwnGoals,
                    p.InjuryDays,
                })).ToArray();
                Assert.That(performances, Is.EqualTo(golden["perf"].Select(p => string.Join(",", p.Select(v => (int)v)))),
                    name + ": performances");
            }

            IEnumerable<string> ratings = match.Ratings().Select(r => $"{r.PlayerId},{r.HalfStars},{(r.IsManOfTheMatch ? 1 : 0)}");
            Assert.That(ratings, Is.EqualTo(golden["ratings"].Select(r => $"{(int)r[0]},{(int)r[1]},{(int)r[2]}")), name + ": ratings");
        }
    }
}
