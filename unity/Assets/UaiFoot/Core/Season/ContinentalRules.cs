// continental.json (docs/design/career.md): the Taça do Condor. A missing or an extra key is an error.
using System;
using Newtonsoft.Json.Linq;

namespace UaiFoot.Core
{
    public sealed class ContinentalRules
    {
        public const int Groups = 4, Phases = 5;

        /// <summary>The second part of the Slug of the clubs from abroad.</summary>
        public string[] Leagues;
        public int PerLeague, FromStrongest, StrengthTop, StrengthStep, LeaguePlaces, WeekDecisions, OutCrowd, ThroughBoard,
            ThroughCrowd, Reputation, ThroughPrize;
        /// <summary>One number per phase.</summary>
        public int[] AfterSunday, Board, Crowd, Prize;

        internal static ContinentalRules Parse(string json)
        {
            var root = new RuleFile(json, "continental");
            var rules = new ContinentalRules
            {
                PerLeague = root.Number("perLeague"),
                FromStrongest = root.Number("fromStrongest"),
                StrengthTop = root.Number("strengthTop"),
                StrengthStep = root.Number("strengthStep"),
                LeaguePlaces = root.Number("leaguePlaces"),
                WeekDecisions = root.Number("weekDecisions"),
                OutCrowd = root.Number("outCrowd"),
                ThroughBoard = root.Number("throughBoard"),
                ThroughCrowd = root.Number("throughCrowd"),
                Reputation = root.Number("reputation"),
                ThroughPrize = root.Number("throughPrize"),
                AfterSunday = root.Numbers("afterSunday", Phases),
                Board = root.Numbers("board", Phases),
                Crowd = root.Numbers("crowd", Phases),
                Prize = root.Numbers("prize", Phases),
                Leagues = root.Names("leagues"),
            };
            root.Done();
            // each group takes one club of each league and one from home
            if (rules.PerLeague != Groups || rules.FromStrongest < rules.PerLeague || rules.Leagues.Length != Groups - 1
                || rules.LeaguePlaces != Groups - 1)
            {
                throw new FormatException("continental.json does not fill four groups of four.");
            }
            return rules;
        }
    }

    /// <summary>A version 1 file of numbers, read key by key: what is left over is a mistake in the file.</summary>
    internal sealed class RuleFile
    {
        private readonly JObject _left;
        private readonly string _name;

        public RuleFile(string json, string name)
        {
            _left = JObject.Parse(json);
            _name = name;
            if (Number("version") != 1)
            {
                throw new FormatException($"Unknown {name} data version.");
            }
        }

        public int Number(string key)
        {
            int value = _left.Int(key);
            _left.Remove(key);
            return value;
        }

        public int[] Numbers(string key, int count)
        {
            int[] values = _left.Need(key).Ints();
            _left.Remove(key);
            if (values.Length != count)
            {
                throw new FormatException($"{key} needs {count} numbers.");
            }
            return values;
        }

        public string[] Names(string key)
        {
            var values = _left.Need(key).ToObject<string[]>();
            _left.Remove(key);
            return values;
        }

        public void Done()
        {
            if (_left.Count != 0)
            {
                throw new FormatException($"Unknown {_name} keys: " + _left.ToString());
            }
        }
    }
}
