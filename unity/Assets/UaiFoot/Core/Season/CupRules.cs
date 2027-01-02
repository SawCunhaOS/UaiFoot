// cups.json (docs/design/cups.md): a key missing or too many is an error.
using System;
using Newtonsoft.Json.Linq;

namespace UaiFoot.Core
{
    /// <summary>The numbers of one knockout competition; the arrays go by phase, from the first.</summary>
    public sealed class CupSpec
    {
        public int Clubs, Reputation, OutBoardToLower, GiantCrowdPercent;
        /// <summary>State: days before the first league Sunday. National: the league Sunday each phase follows.</summary>
        public int[] Days;
        public int[] Board, Crowd, OutCrowd, Prize;
    }

    public sealed class CupRules
    {
        public int StartDaysBefore, WeekDecisions, StepBps;
        /// <summary>The chance of injury in every career match of a year with cups, as a percent.</summary>
        public int InjuryPercent;
        public bool CountYellows;
        public CupSpec State, National;

        public static CupRules Parse(string json)
        {
            JObject root = JObject.Parse(json ?? throw new ArgumentNullException(nameof(json)));
            if (root.Int("version") != 1)
            {
                throw new FormatException("Unknown cup data version.");
            }
            root.Remove("version");
            var rules = new CupRules
            {
                StartDaysBefore = Take(root, "startDaysBefore"),
                WeekDecisions = Take(root, "weekDecisions"),
                StepBps = Take(root, "stepBps"),
                CountYellows = (bool)root.Need("countYellows"),
                InjuryPercent = Take(root, "injuryPercent"),
            };
            root.Remove("countYellows");
            rules.State = Spec((JObject)root.Need("state"), "daysBefore", false);
            rules.National = Spec((JObject)root.Need("national"), "afterSunday", true);
            root.Remove("state");
            root.Remove("national");
            Nothing(root);
            return rules;
        }

        private static CupSpec Spec(JObject source, string days, bool national)
        {
            var spec = new CupSpec
            {
                Clubs = Take(source, "clubs"),
                Days = List(source, days),
                Board = List(source, "board"),
                Crowd = List(source, "crowd"),
                OutCrowd = List(source, "outCrowd"),
                Reputation = Take(source, "reputation"),
                Prize = List(source, "prize"),
            };
            if (national)
            {
                spec.OutBoardToLower = Take(source, "outBoardToLower");
                spec.GiantCrowdPercent = Take(source, "giantCrowdPercent");
            }
            Nothing(source);
            // a knockout: as many phases as halvings
            int phases = spec.Days.Length;
            if (spec.Clubs != 1 << phases || spec.Board.Length != phases || spec.Crowd.Length != phases
                || spec.OutCrowd.Length != phases || spec.Prize.Length != phases)
            {
                throw new FormatException("A cup needs one number per phase.");
            }
            return spec;
        }

        private static int Take(JObject source, string name)
        {
            int value = source.Int(name);
            source.Remove(name);
            return value;
        }

        private static int[] List(JObject source, string name)
        {
            int[] values = source.Need(name).Ints();
            source.Remove(name);
            return values;
        }

        private static void Nothing(JObject left)
        {
            if (left.Count != 0)
            {
                throw new FormatException("Unknown cup keys: " + left.ToString());
            }
        }
    }
}
