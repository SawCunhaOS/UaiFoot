// club.json (docs/design/club.md): works, sponsor, monthly talk and youth. A missing or an extra key is an error.
using System;
using Newtonsoft.Json.Linq;

namespace UaiFoot.Core
{
    public sealed class WorkSpec
    {
        /// <summary>By level bought: 1, 2, 3. Cost in thousands, for Série C.</summary>
        public int[] Cost, Rounds;
    }

    public sealed class ClubRules
    {
        public const int MaxLevel = 3;

        /// <summary>By division, A first.</summary>
        public int[] CostLevelPercent, SponsorLevelPercent;
        /// <summary>By Work.</summary>
        public WorkSpec[] Works;
        /// <summary>By division, A first: least and most of the sum of the five levels.</summary>
        public int[][] StartLevels;
        public int AiYearsPerLevel, IdleWeekRounds, GatePerStands, GateWhileBuilding, InjuryPerPitch, MoralePerLockers,
            TrainingConditionLevel;
        /// <summary>By level of the training ground, 0..3; 0 = never.</summary>
        public int[] DrillEveryDays;
        /// <summary>By SponsorKind, per round, for Série C.</summary>
        public int[] SponsorPay;
        public int SponsorReputationFrom, SponsorOfferRounds, MissedPayPercent, BoldBoard, CidaSquad, TalkEveryRounds;
        public int TrialAfterRound, TrialKids, TrialPicks, HouseMax, HintRightPercent, KidWage, KidYears, LeaveAge,
            SellHomegrownCrowd;
        /// <summary>Least and most.</summary>
        public int[] KidAge, KidBelow, KidTalent;

        internal static ClubRules Parse(string json)
        {
            JObject root = JObject.Parse(json);
            if (Take(root, "version") != 1)
            {
                throw new FormatException("Unknown club data version.");
            }
            var rules = new ClubRules
            {
                CostLevelPercent = List(root, "costLevelPercent", 3),
                SponsorLevelPercent = List(root, "sponsorLevelPercent", 3),
                AiYearsPerLevel = Take(root, "aiYearsPerLevel"),
                IdleWeekRounds = Take(root, "idleWeekRounds"),
                GatePerStands = Take(root, "gatePerStands"),
                GateWhileBuilding = Take(root, "gateWhileBuilding"),
                InjuryPerPitch = Take(root, "injuryPerPitch"),
                MoralePerLockers = Take(root, "moralePerLockers"),
                TrainingConditionLevel = Take(root, "trainingConditionLevel"),
                DrillEveryDays = List(root, "drillEveryDays", MaxLevel + 1),
                SponsorPay = List(root, "sponsorPay", 3),
                SponsorReputationFrom = Take(root, "sponsorReputationFrom"),
                SponsorOfferRounds = Take(root, "sponsorOfferRounds"),
                MissedPayPercent = Take(root, "missedPayPercent"),
                BoldBoard = Take(root, "boldBoard"),
                CidaSquad = Take(root, "cidaSquad"),
                TalkEveryRounds = Take(root, "talkEveryRounds"),
                TrialAfterRound = Take(root, "trialAfterRound"),
                TrialKids = Take(root, "trialKids"),
                TrialPicks = Take(root, "trialPicks"),
                HouseMax = Take(root, "houseMax"),
                HintRightPercent = Take(root, "hintRightPercent"),
                KidWage = Take(root, "kidWage"),
                KidYears = Take(root, "kidYears"),
                LeaveAge = Take(root, "leaveAge"),
                SellHomegrownCrowd = Take(root, "sellHomegrownCrowd"),
                KidAge = List(root, "kidAge", 2),
                KidBelow = List(root, "kidBelow", 2),
                KidTalent = List(root, "kidTalent", 2),
            };

            var works = (JObject)root.Need("works");
            root.Remove("works");
            rules.Works = new WorkSpec[Enum.GetValues(typeof(Work)).Length];
            foreach (Work work in Enum.GetValues(typeof(Work)))
            {
                var source = (JObject)works.Need(work.ToString());
                works.Remove(work.ToString());
                rules.Works[(int)work] = new WorkSpec
                {
                    Cost = List(source, "cost", MaxLevel),
                    Rounds = List(source, "rounds", MaxLevel),
                };
                Nothing(source);
            }
            Nothing(works);

            var levels = (JArray)root.Need("startLevels");
            root.Remove("startLevels");
            if (levels.Count != 3)
            {
                throw new FormatException("startLevels needs one range per division.");
            }
            rules.StartLevels = new int[levels.Count][];
            for (int i = 0; i < levels.Count; i++)
            {
                rules.StartLevels[i] = levels[i].Ints();
            }
            Nothing(root);
            return rules;
        }

        private static int Take(JObject source, string name)
        {
            int value = source.Int(name);
            source.Remove(name);
            return value;
        }

        private static int[] List(JObject source, string name, int count)
        {
            int[] values = source.Need(name).Ints();
            source.Remove(name);
            if (values.Length != count)
            {
                throw new FormatException($"{name} needs {count} numbers.");
            }
            return values;
        }

        private static void Nothing(JObject left)
        {
            if (left.Count != 0)
            {
                throw new FormatException("Unknown club keys: " + left.ToString());
            }
        }
    }
}
