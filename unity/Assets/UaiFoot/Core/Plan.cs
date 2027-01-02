// The game plan of a side: the five approaches, who beats whom, and the numbers of tactics.json that turn posture,
// rehearsal and fit into the chance of a minute (docs/technical/tactics.md).
using System;
using System.Collections.Generic;
using Newtonsoft.Json.Linq;

namespace UaiFoot.Core
{
    /// <summary>How a team plays. Saved: new ones go at the end.</summary>
    public enum Approach { ShortPassing, HighPress, CounterAttack, LongBall, Wings }

    public enum DuelResult { Lost = -1, Even = 0, Won = 1 }

    public enum ApproachFit { Struggles, Manages, Natural }

    /// <summary>Each approach beats two and loses to two. Code, not data: the screens' texts depend on it.</summary>
    public static class Approaches
    {
        internal const int Count = 5;

        private static readonly Approach[][] Winning =
        {
            new[] { Approach.CounterAttack, Approach.LongBall },
            new[] { Approach.ShortPassing, Approach.Wings },
            new[] { Approach.HighPress, Approach.Wings },
            new[] { Approach.HighPress, Approach.CounterAttack },
            new[] { Approach.ShortPassing, Approach.LongBall },
        };

        private static readonly Approach[][] Losing =
        {
            new[] { Approach.HighPress, Approach.Wings },
            new[] { Approach.CounterAttack, Approach.LongBall },
            new[] { Approach.ShortPassing, Approach.LongBall },
            new[] { Approach.ShortPassing, Approach.Wings },
            new[] { Approach.HighPress, Approach.CounterAttack },
        };

        public static DuelResult Duel(Approach mine, Approach theirs) =>
            Array.IndexOf(Winning[(int)mine], theirs) >= 0 ? DuelResult.Won
            : Array.IndexOf(Winning[(int)theirs], mine) >= 0 ? DuelResult.Lost
            : DuelResult.Even;

        /// <summary>The two it beats, in the order of the enum.</summary>
        public static IReadOnlyList<Approach> Beats(Approach a) => Array.AsReadOnly(Winning[(int)a]);

        /// <summary>The two that beat it, in the order of the enum.</summary>
        public static IReadOnlyList<Approach> LosesTo(Approach a) => Array.AsReadOnly(Losing[(int)a]);
    }

    /// <summary>What one side takes to a match.</summary>
    internal sealed class SidePlan
    {
        public Approach Approach;
        public int Rehearsal;
        public int FitBps;
        /// <summary>What the scout report says; the match tells when Approach differs.</summary>
        public Approach Main;
        /// <summary>By approach, for the user's changes; null for the AI.</summary>
        public int[] Rehearsals;
        /// <summary>FitBps by approach; null for the AI.</summary>
        public int[] Fits;
        public int InjuryBps = 10000;

        public SidePlan Clone() => (SidePlan)MemberwiseClone();

        public void Use(Approach approach)
        {
            Approach = approach;
            Rehearsal = Rehearsals?[(int)approach] ?? Rehearsal;
            FitBps = Fits?[(int)approach] ?? FitBps;
        }
    }

    /// <summary>tactics.json: one object, a missing or an extra key is an error.</summary>
    internal sealed class PlanRules
    {
        private const int Bps = 10000;
        private const int MaxChance = 9500;
        private const int Outfield = 10;
        private const int AverageAttributes = 12;
        private const int FitMark = 150;
        private const int Postures = 5;

        public int[] OwnBps, ConcedeBps, ShareBps;
        public int DuelBps, FitMaxBps, FitBpsPerPoint;
        /// <summary>The two attributes of each approach.</summary>
        private Attr[][] _fitAttributes;
        public int[] RehearsalStart, RehearsalAi;
        public int RehearsalFriendly, RehearsalMatch, RehearsalTraining, RehearsalIdle, RehearsalRestEveryDays,
            RehearsalMin, RehearsalMax, RehearsalYearLossPercent, RehearsalYearMin;
        public int AiMainPercent, PredictableMatches, ApproachDelayMinutes, RevealMinute;
        public int[] AiPostureGaps;
        public int AiHomeGap;
        public int FocusConditionPhysical, FocusConditionTactical, FocusConditionRest, FocusCohesionEveryDays,
            FocusMoraleEveryDays, FocusTiredDays, FocusFreshDays, PhysicalDaysForInjury, PhysicalInjuryBps, LowMorale;
        public int ParkedBusCrowd, ParkedBusGap;
        public int PromiseMax, PromiseRounds, PromiseStarts, PromiseKeptPlayer, PromiseKeptSquad, PromiseBrokenPlayer,
            PromiseBrokenSquadLeader;
        public int[] PromiseChaseDays;

        /// <summary>By approach: the mean raw fit of the clubs the others are measured against.</summary>
        private readonly int[] _fitReference = new int[Approaches.Count];

        public static PlanRules Parse(string json)
        {
            JObject root = JObject.Parse(json);
            // each key is taken out as it is read: what is left over is a mistake in the file
            JToken Take(string name)
            {
                JToken value = root.Need(name);
                root.Remove(name);
                return value;
            }
            int Number(string name) => (int)Take(name);
            int[] Numbers(string name, int length)
            {
                int[] values = Take(name).Ints();
                if (values.Length != length)
                {
                    throw new FormatException($"tactics.json: {name} needs {length} numbers.");
                }
                return values;
            }

            if (Number("version") != 1)
            {
                throw new FormatException("Unknown tactics data version.");
            }
            var rules = new PlanRules
            {
                OwnBps = Numbers("ownBps", Postures),
                ConcedeBps = Numbers("concedeBps", Postures),
                ShareBps = Numbers("shareBps", Postures),
                DuelBps = Number("duelBps"),
                FitMaxBps = Number("fitMaxBps"),
                FitBpsPerPoint = Number("fitBpsPerPoint"),
                _fitAttributes = ParseAttributes(Take("fitAttributes")),
                RehearsalStart = Numbers("rehearsalStart", 3),
                RehearsalAi = Numbers("rehearsalAi", 2),
                RehearsalFriendly = Number("rehearsalFriendly"),
                RehearsalMatch = Number("rehearsalMatch"),
                RehearsalTraining = Number("rehearsalTraining"),
                RehearsalIdle = Number("rehearsalIdle"),
                RehearsalRestEveryDays = Number("rehearsalRestEveryDays"),
                RehearsalMin = Number("rehearsalMin"),
                RehearsalMax = Number("rehearsalMax"),
                RehearsalYearLossPercent = Number("rehearsalYearLossPercent"),
                RehearsalYearMin = Number("rehearsalYearMin"),
                AiMainPercent = Number("aiMainPercent"),
                PredictableMatches = Number("predictableMatches"),
                ApproachDelayMinutes = Number("approachDelayMinutes"),
                RevealMinute = Number("revealMinute"),
                AiPostureGaps = Numbers("aiPostureGaps", 3),
                AiHomeGap = Number("aiHomeGap"),
                FocusConditionPhysical = Number("focusConditionPhysical"),
                FocusConditionTactical = Number("focusConditionTactical"),
                FocusConditionRest = Number("focusConditionRest"),
                FocusCohesionEveryDays = Number("focusCohesionEveryDays"),
                FocusMoraleEveryDays = Number("focusMoraleEveryDays"),
                FocusTiredDays = Number("focusTiredDays"),
                FocusFreshDays = Number("focusFreshDays"),
                PhysicalDaysForInjury = Number("physicalDaysForInjury"),
                PhysicalInjuryBps = Number("physicalInjuryBps"),
                LowMorale = Number("lowMorale"),
                ParkedBusCrowd = Number("parkedBusCrowd"),
                ParkedBusGap = Number("parkedBusGap"),
                PromiseMax = Number("promiseMax"),
                PromiseRounds = Number("promiseRounds"),
                PromiseStarts = Number("promiseStarts"),
                PromiseKeptPlayer = Number("promiseKeptPlayer"),
                PromiseKeptSquad = Number("promiseKeptSquad"),
                PromiseBrokenPlayer = Number("promiseBrokenPlayer"),
                PromiseBrokenSquadLeader = Number("promiseBrokenSquadLeader"),
                PromiseChaseDays = Numbers("promiseChaseDays", 2),
            };
            if (root.Count != 0)
            {
                throw new FormatException("Unknown tactics keys: " + root.ToString());
            }
            return rules;
        }

        private static Attr[][] ParseAttributes(JToken list)
        {
            var result = new List<Attr[]>();
            foreach (JToken pair in list)
            {
                var attributes = new List<Attr>();
                foreach (JToken name in pair)
                {
                    attributes.Add(Enum.TryParse((string)name, out Attr a) ? a
                        : throw new FormatException("tactics.json: unknown attribute " + name));
                }
                if (attributes.Count != 2)
                {
                    throw new FormatException("tactics.json: each approach has two attributes.");
                }
                result.Add(attributes.ToArray());
            }
            return result.Count == Approaches.Count ? result.ToArray()
                : throw new FormatException("tactics.json: fitAttributes needs one pair per approach.");
        }

        // ---- the chance of the minute ----

        public int Chance(int chance, Team attack, Team defence) =>
            Chance(chance, attack.Tactic.Posture ?? Posture.Equilibrada, attack.Plan,
                defence.Tactic.Posture ?? Posture.Equilibrada, defence.Plan);

        /// <summary>Integer maths in this order; a side without plan has no duel and no fit.</summary>
        public int Chance(int chance, Posture attack, SidePlan attacking, Posture defence, SidePlan defending) =>
            (int)Math.Min(Scale(chance, attack, attacking, defence, defending), MaxChance);

        private long Scale(long chance, Posture attack, SidePlan attacking, Posture defence, SidePlan defending)
        {
            long x = chance * OwnBps[(int)attack] / Bps * ConcedeBps[(int)defence] / Bps;
            if (attacking != null && defending != null)
            {
                long share = (long)ShareBps[(int)attack] * ShareBps[(int)defence] / Bps;
                DuelResult duel = Approaches.Duel(attacking.Approach, defending.Approach);
                if (duel == DuelResult.Won)
                {
                    x = x * (Bps + (long)DuelBps * attacking.Rehearsal / 100 * share / Bps) / Bps;
                }
                else if (duel == DuelResult.Lost)
                {
                    x = x * (Bps - (long)DuelBps * defending.Rehearsal / 100 * share / Bps) / Bps;
                }
            }
            return x * (Bps + (attacking?.FitBps ?? 0)) / Bps;
        }

        /// <summary>For the screens: 100 = Equilibrada against Equilibrada with no duel.</summary>
        public (int Ours, int Theirs) Percent(Posture mine, SidePlan me, Posture theirs, SidePlan them) =>
            ((int)(Scale(Bps, mine, me, theirs, them) / 100), (int)(Scale(Bps, theirs, them, mine, me) / 100));

        // ---- the AI ----

        /// <param name="gap">Strength difference, already with home and away.</param>
        public Posture AiPosture(int gap) =>
            gap <= AiPostureGaps[0] ? Posture.Retranca
            : gap <= AiPostureGaps[1] ? Posture.Defensiva
            : gap <= AiPostureGaps[2] ? Posture.Equilibrada
            : Posture.Ofensiva;

        // ---- fit ----

        /// <summary>The two approaches that fit best; a tie keeps the order of the enum.</summary>
        public static (Approach Main, Approach Second) Preferred(int[] fits)
        {
            int main = 0;
            for (int i = 1; i < fits.Length; i++)
            {
                main = fits[i] > fits[main] ? i : main;
            }
            int second = main == 0 ? 1 : 0;
            for (int i = second + 1; i < fits.Length; i++)
            {
                second = i != main && fits[i] > fits[second] ? i : second;
            }
            return ((Approach)main, (Approach)second);
        }

        public ApproachFit FitOf(int fitBps) =>
            fitBps <= -FitMark ? ApproachFit.Struggles : fitBps > FitMark ? ApproachFit.Natural : ApproachFit.Manages;

        /// <summary>FitBps by approach of these outfield players.</summary>
        public int[] Fits(FriendlyData data, IEnumerable<int> outfield)
        {
            int[] raw = Raw(data, outfield);
            var fits = new int[Approaches.Count];
            for (int a = 0; a < fits.Length; a++)
            {
                long bps = (long)(raw[a] - _fitReference[a]) * FitBpsPerPoint / Outfield;
                fits[a] = (int)Math.Max(-FitMaxBps, Math.Min(FitMaxBps, bps));
            }
            return fits;
        }

        /// <summary>The outfield players of a lineup: all but who keeps goal.</summary>
        public static List<int> OutfieldOf(Lineup lineup)
        {
            var ids = new List<int>(lineup.Starters.Count);
            foreach (Starter s in lineup.Starters)
            {
                if (s.Position != Position.Gol)
                {
                    ids.Add(s.PlayerId);
                }
            }
            return ids;
        }

        /// <summary>The reference of the fit: the mean of these clubs with their default lineups.</summary>
        public void MeasureFit(FriendlyData data, IEnumerable<int> clubIds)
        {
            var sum = new long[Approaches.Count];
            int clubs = 0;
            foreach (int id in clubIds)
            {
                int[] raw = Raw(data, OutfieldOf(data.GetClub(id).DefaultLineup));
                for (int a = 0; a < sum.Length; a++)
                {
                    sum[a] += raw[a];
                }
                clubs++;
            }
            for (int a = 0; a < sum.Length; a++)
            {
                _fitReference[a] = (int)(sum[a] / Math.Max(1, clubs));
            }
        }

        /// <summary>By approach, in tenths: the mean of its two attributes less the mean of the first twelve.</summary>
        private int[] Raw(FriendlyData data, IEnumerable<int> outfield)
        {
            var raw = new int[Approaches.Count];
            var pairs = new long[Approaches.Count];
            long all = 0;
            int players = 0;
            foreach (int id in outfield)
            {
                int[] attributes = data.GetPlayer(id).Attributes;
                for (int i = 0; i < AverageAttributes; i++)
                {
                    all += attributes[i];
                }
                for (int a = 0; a < pairs.Length; a++)
                {
                    pairs[a] += attributes[(int)_fitAttributes[a][0]] + attributes[(int)_fitAttributes[a][1]];
                }
                players++;
            }
            for (int a = 0; players > 0 && a < raw.Length; a++)
            {
                // pairs / 2n - all / 12n, as one fraction
                raw[a] = (int)((pairs[a] * (AverageAttributes / 2) - all) * 10 / (AverageAttributes * players));
            }
            return raw;
        }
    }
}
