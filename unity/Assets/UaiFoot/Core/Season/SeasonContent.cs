// The season's data: friendly.json plus season.json, events.json and season-tuning.json. Read field by field, as
// FriendlyData, so IL2CPP stripping cannot break it.
using System;
using System.Collections.Generic;
using Newtonsoft.Json.Linq;

namespace UaiFoot.Core
{
    public sealed class SeasonContent
    {
        private const int DivisionCount = 3;
        private const int DivisionSize = 20;
        private const int PoolSize = 100;
        private const int SquadSize = 23;
        private const int Leaders = 2;
        private const int Hotheads = 3;

        private static readonly string[] EffectKinds = { "Board", "Crowd", "Squad", "Player", "FitAll", "Fit", "Team", "Out", "Next", "Drill", "Promise", "Cash", "Works", "Youth" };
        private static readonly string[] PromiseWords = { "starter", "place", "rest", "renew" };

        private static readonly string[] CupTriggers =
        {
            "CupDraw", "CupWeek", "GiantWeek", "CupWon", "CupLost", "CupFinal", "CupDerby", "AwayTrip", "StateWeek",
            "StateFinal", "AfterExtraTime",
        };

        private static readonly string[] MarketTriggers =
        {
            "WindowOpen", "WindowClosing", "BoughtRecently", "SoldRecently", "CashLow", "CashHigh", "FacingFormer",
        };
        private static readonly string[] MarketSubjects = { "Newcomer", "OnLoan", "Expiring" };

        private readonly Dictionary<int, int[]> _squads = new Dictionary<int, int[]>();
        private readonly Dictionary<int, int> _births = new Dictionary<int, int>();
        private readonly Dictionary<int, Trait> _traits = new Dictionary<int, Trait>();
        private readonly HashSet<(int, int)> _rivals = new HashSet<(int, int)>();
        private readonly Dictionary<string, EventDef> _eventsById = new Dictionary<string, EventDef>();

        private SeasonContent()
        {
        }

        /// <summary>Never changed.</summary>
        public FriendlyData Base { get; private set; }
        /// <summary>The first season.</summary>
        public int SeasonYear { get; private set; }
        /// <summary>Levels 1..3.</summary>
        public IReadOnlyList<DivisionInfo> Divisions { get; private set; }
        public IReadOnlyList<int> Pool { get; private set; }
        public Tuning Tuning { get; private set; }
        /// <summary>In file order.</summary>
        public IReadOnlyList<EventDef> Events { get; private set; }

        /// <summary>23 ids, ascending.</summary>
        public IReadOnlyList<int> Squad(int clubId) =>
            _squads.TryGetValue(clubId, out int[] squad) ? squad : throw new KeyNotFoundException("Not a season club: " + clubId);

        public int BirthYear(int playerId) =>
            _births.TryGetValue(playerId, out int year) ? year : throw new KeyNotFoundException("No birth year: " + playerId);

        public bool IsDerby(int clubA, int clubB) => _rivals.Contains((Math.Min(clubA, clubB), Math.Max(clubA, clubB)));

        /// <summary>One per player, for good: nothing of it is saved.</summary>
        internal Trait TraitOf(int playerId) => _traits.TryGetValue(playerId, out Trait trait) ? trait : DrawnTrait(playerId);

        // who is in no squad of the season (a kid of the house with a borrowed id): never a leader nor a hothead
        private static Trait DrawnTrait(int playerId)
        {
            uint draw = unchecked((uint)playerId * 2654435761u >> 16);
            return Trait.Vain + (int)(draw % (uint)(Trait.Quiet - Trait.Vain + 1));
        }

        /// <summary>Decision or notice; null if unknown.</summary>
        public EventDef FindEvent(string id) => id != null && _eventsById.TryGetValue(id, out EventDef e) ? e : null;

        /// <summary>market.json; null = no market: no cash, no window, the squads of the data.</summary>
        /// <summary>Null without cups.json: no cup is played and the year starts as before.</summary>
        public CupRules Cups { get; private set; }

        public MarketRules Market { get; private set; }

        /// <summary>Null without club.json: no works, sponsor or youth.</summary>
        public ClubRules ClubRules { get; private set; }

        /// <summary>Null without continental.json: no Taça do Condor.</summary>
        public ContinentalRules ContinentalRules { get; private set; }

        /// <summary>Null without career.json: nothing is recalled and no former player coaches.</summary>
        public CareerRules CareerRules { get; private set; }

        /// <param name="tacticsJson">tactics.json; null = no approaches, no focus, no promises.</param>
        public static SeasonContent Parse(string friendlyJson, string seasonJson, string eventsJson, string tuningJson,
            string tacticsJson = null, string marketJson = null, string cupsJson = null, string clubJson = null,
            string continentalJson = null, string careerJson = null)
        {
            if (seasonJson == null)
            {
                throw new ArgumentNullException(nameof(seasonJson));
            }
            if (eventsJson == null)
            {
                throw new ArgumentNullException(nameof(eventsJson));
            }
            if (tuningJson == null)
            {
                throw new ArgumentNullException(nameof(tuningJson));
            }
            var content = new SeasonContent { Base = FriendlyData.Parse(friendlyJson), Tuning = Tuning.Parse(tuningJson) };
            content.ParseSeason(JObject.Parse(seasonJson));
            content.ParseEvents(JArray.Parse(eventsJson));
            content.Market = marketJson == null ? null : MarketRules.Parse(marketJson);
            content.Cups = cupsJson == null ? null : CupRules.Parse(cupsJson);
            content.ClubRules = clubJson == null ? null : ClubRules.Parse(clubJson);
            content.ContinentalRules = continentalJson == null ? null : ContinentalRules.Parse(continentalJson);
            content.CareerRules = careerJson == null ? null : CareerRules.Parse(careerJson);
            if (tacticsJson != null)
            {
                content.Base.UsePlan(tacticsJson);
                var divisions = new List<int>();
                foreach (DivisionInfo d in content.Divisions)
                {
                    divisions.AddRange(d.ClubIds);
                }
                content.Base.Plan.MeasureFit(content.Base, divisions);
            }
            return content;
        }

        private void ParseSeason(JObject root)
        {
            if (root.Int("version") != 1)
            {
                throw new FormatException("Unknown season data version.");
            }
            SeasonYear = root.Int("seasonYear");
            foreach (JToken b in root.Need("births"))
            {
                _births.Add((int)b[0], (int)b[1]);
            }

            var seen = new HashSet<int>();
            int[] Clubs(JToken list, int count)
            {
                int[] ids = list.Ints();
                if (ids.Length != count)
                {
                    throw new FormatException($"Expected {count} clubs, found {ids.Length}.");
                }
                Array.Sort(ids);
                foreach (int id in ids)
                {
                    if (!seen.Add(id))
                    {
                        throw new FormatException("Repeated club: " + id);
                    }
                    AddSquad(id);
                }
                return ids;
            }

            var divisions = new List<DivisionInfo>();
            foreach (JToken d in root.Need("divisions"))
            {
                int level = d.Int("level");
                if (level != divisions.Count + 1)
                {
                    throw new FormatException("Divisions out of order.");
                }
                divisions.Add(new DivisionInfo { Level = level, Name = (string)d.Need("name"), ClubIds = Clubs(d.Need("clubs"), DivisionSize) });
            }
            if (divisions.Count != DivisionCount)
            {
                throw new FormatException("Expected three divisions.");
            }
            Divisions = divisions;
            Pool = Clubs(root.Need("pool"), PoolSize);
            foreach (JToken r in root.Need("rivals"))
            {
                _rivals.Add(((int)r[0], (int)r[1]));
            }
        }

        private void AddSquad(int clubId)
        {
            Lineup lineup = Base.GetClub(clubId).DefaultLineup;
            var squad = new List<int>(SquadSize);
            foreach (Starter s in lineup.Starters)
            {
                squad.Add(s.PlayerId);
            }
            squad.AddRange(lineup.Bench);
            squad.Sort();
            if (squad.Count != SquadSize)
            {
                throw new FormatException($"Club {clubId} has {squad.Count} players.");
            }
            foreach (int id in squad)
            {
                if (!_births.ContainsKey(id))
                {
                    throw new FormatException("No birth year: " + id);
                }
            }
            _squads.Add(clubId, squad.ToArray());
            AddTraits(squad);
        }

        // the two who lead most, the three with the worst temper among the others, the rest by a draw of the id
        private void AddTraits(List<int> squad)
        {
            var players = new List<Player>(squad.Count);
            foreach (int id in squad)
            {
                players.Add(Base.GetPlayer(id));
            }
            void Take(int count, Comparison<Player> order, Trait trait)
            {
                players.Sort(order);
                for (int i = 0; i < count; i++)
                {
                    _traits[players[i].Id] = trait;
                }
                players.RemoveRange(0, count);
            }
            int ById(int first, Player a, Player b) => first != 0 ? first : a.Id.CompareTo(b.Id);
            Take(Leaders, (a, b) => ById(b.Attributes[(int)Attr.Lideranca].CompareTo(a.Attributes[(int)Attr.Lideranca]), a, b),
                Trait.Leader);
            Take(Hotheads, (a, b) => ById(a.Attributes[(int)Attr.Temperamento].CompareTo(b.Attributes[(int)Attr.Temperamento]), a, b),
                Trait.Hothead);
            foreach (Player p in players)
            {
                _traits[p.Id] = DrawnTrait(p.Id);
            }
        }

        private void ParseEvents(JArray list)
        {
            var events = new List<EventDef>(list.Count);
            foreach (JToken e in list)
            {
                var def = new EventDef
                {
                    Id = (string)e.Need("id"),
                    Sender = (string)e.Need("sender"),
                    SenderName = (string)e["senderName"] ?? (string)e.Need("sender"),
                    Title = (string)e["title"] ?? "",
                    Body = (string)e.Need("body"),
                    When = (string)e["when"] ?? "",
                    Subject = (string)e["subject"] ?? "None",
                    Weight = (int?)e["weight"] ?? 0,
                    Notice = (bool?)e["notice"] ?? false,
                    NeedsClub = (bool?)e["club"] ?? false,
                };
                var options = new List<EventOption>();
                if (e["options"] != null)
                {
                    foreach (JToken o in e["options"])
                    {
                        options.Add(ParseOption(def.Id, o));
                    }
                }
                def.Options = options.ToArray();
                def.NeedsTactics = def.When.StartsWith("Focus", StringComparison.Ordinal)
                    || def.When.StartsWith("Style", StringComparison.Ordinal) || def.When == "SameStyle"
                    || Enum.TryParse(def.Subject, out Trait _);
                def.NeedsMarket = Array.IndexOf(MarketTriggers, def.When) >= 0
                    || Array.IndexOf(MarketSubjects, def.Subject) >= 0;
                def.AboutCups = Array.IndexOf(CupTriggers, def.When) >= 0;
                foreach (EventOption option in def.Options)
                {
                    foreach (EventOutcome outcome in option.Outcomes)
                    {
                        foreach (EventEffect effect in outcome.Effects)
                        {
                            def.NeedsTactics |= effect.Kind == "Drill" || effect.Kind == "Promise";
                            def.NeedsMarket |= effect.Kind == "Cash" || effect.Event == "renew";
                            if (effect.Kind == "Promise"
                                && (def.Subject == "None" || Array.IndexOf(PromiseWords, effect.Event) < 0))
                            {
                                throw new FormatException("A promise needs a player and a kind: " + def.Id);
                            }
                        }
                    }
                }
                bool oneDefault = options.FindAll(o => o.IsDefault).Count == 1;
                if (def.Notice ? options.Count != 0 : !oneDefault)
                {
                    throw new FormatException("A decision needs one default option, a notice none: " + def.Id);
                }
                _eventsById.Add(def.Id, def);
                events.Add(def);
            }
            foreach (EventDef def in events)
            {
                foreach (EventOption option in def.Options)
                {
                    foreach (EventOutcome outcome in option.Outcomes)
                    {
                        foreach (EventEffect effect in outcome.Effects)
                        {
                            if (effect.Kind == "Next" && FindEvent(effect.Event) == null)
                            {
                                throw new FormatException("Unknown event after " + def.Id + ": " + effect.Event);
                            }
                        }
                    }
                }
            }
            Events = events;
        }

        private static EventOption ParseOption(string eventId, JToken o)
        {
            var outcomes = new List<EventOutcome>();
            int total = 0;
            foreach (JToken r in o.Need("outcomes"))
            {
                var effects = new List<EventEffect>();
                foreach (JToken f in r.Need("effects"))
                {
                    var effect = new EventEffect { Kind = (string)f.Need("kind"), Amount = f.Int("amount"), Event = (string)f["event"] };
                    if (Array.IndexOf(EffectKinds, effect.Kind) < 0)
                    {
                        throw new FormatException("Unknown effect in " + eventId + ": " + effect.Kind);
                    }
                    effects.Add(effect);
                }
                var outcome = new EventOutcome { Chance = r.Int("chance"), Reply = (string)r.Need("reply"), Effects = effects.ToArray() };
                total += outcome.Chance;
                outcomes.Add(outcome);
            }
            if (total != 100)
            {
                throw new FormatException("Chances must add up to 100: " + eventId);
            }
            return new EventOption { Label = (string)o.Need("label"), IsDefault = (bool?)o["default"] ?? false, Outcomes = outcomes.ToArray() };
        }
    }

    /// <summary>One int per key of season-tuning.json; initial values in docs/design/season.md.</summary>
    public sealed class Tuning
    {
        // inbox
        public int DecisionsPerWeek, ExtraDecisionChance, MaxOpenDecisions, DecisionDays, RepeatMinDays,
            InjuryNoticeDays;
        // event triggers and subjects
        public int RecentResultDays, BigLossGoals, StreakFrom, TableTriggerRound, LowBoard, LowCrowd, HighCrowd,
            TiredCondition, LowMorale, BenchedMatches, VeteranAge, YoungsterAge, HomeLowMorale;
        // condition, injury, cards
        public int StartCondition, RecoveryBase, RecoveryStaminaDivisor, VeteranRecoveryPenalty, ReturnCondition,
            YellowsToSuspend, RedBan, ShortRestDays, MinAvailable, EmergencyCondition, BenchSize;
        // morale
        public int MoraleStart, MoraleWin, MoraleDraw, MoraleLoss, MoraleBigLoss, MoraleStarter, MoraleUnused,
            MoraleGoal, MoraleTarget, MoraleDivisor, MoraleMin, MoraleMax;
        // cohesion: by how many starters are repeated
        public int CohesionStart, CohesionKeep9, CohesionKeep7, CohesionKeep5, CohesionKeepFew, CohesionMin,
            CohesionMax;
        // confidence
        public int BoardStart, CrowdStart, FavourPerStrength, FavourHome, FavourAway, FavourLimit, BoardWin, CrowdWin,
            BoardDrawDivisor, CrowdDrawDivisor, BoardLoss, CrowdLoss, BoardBigLoss, CrowdBigLoss, StreakBonus,
            DerbyMultiplier, BoardPatientPercent, BoardBalancedPercent, BoardDemandingPercent, ProtestCrowd,
            ProtestBoard, AlertBoard, UltimatumBoard, UltimatumMinGames, UltimatumPoints, UltimatumGames,
            UltimatumRecovery;
        // goals and reputation on arrival
        public int GoalTopRank, GoalTopPosition, GoalMidRank, GoalMidPosition, GoalLowPosition, ReputationC,
            ReputationB, ReputationA, OfferStrongFrom, OfferStrongTo, OfferMidTo, OfferWeakTo;
        // year end and offers
        public int PromotedCount, PoolTop, ReputationChampion, ReputationPromoted, ReputationGoal, ReputationMissed,
            ReputationRelegated, ReputationSacked, BoardChampion, BoardPromoted, BoardGoal, BoardMissed,
            BoardRelegated, SackRelegatedGoal, SackPositionsBelow, OfferReputationB, OfferReputationA,
            OffersWhenSacked, MaxYearEndOffers, BestPlayerMinApps;

        internal static Tuning Parse(string json)
        {
            JObject root = JObject.Parse(json);
            // each key is taken out as it is read: what is left over is a mistake in the file
            int Take(string name)
            {
                int value = root.Int(name);
                root.Remove(name);
                return value;
            }

            var tuning = new Tuning
            {
                DecisionsPerWeek = Take("DecisionsPerWeek"),
                ExtraDecisionChance = Take("ExtraDecisionChance"),
                MaxOpenDecisions = Take("MaxOpenDecisions"),
                DecisionDays = Take("DecisionDays"),
                RepeatMinDays = Take("RepeatMinDays"),
                InjuryNoticeDays = Take("InjuryNoticeDays"),
                RecentResultDays = Take("RecentResultDays"),
                BigLossGoals = Take("BigLossGoals"),
                StreakFrom = Take("StreakFrom"),
                TableTriggerRound = Take("TableTriggerRound"),
                LowBoard = Take("LowBoard"),
                LowCrowd = Take("LowCrowd"),
                HighCrowd = Take("HighCrowd"),
                TiredCondition = Take("TiredCondition"),
                LowMorale = Take("LowMorale"),
                BenchedMatches = Take("BenchedMatches"),
                VeteranAge = Take("VeteranAge"),
                YoungsterAge = Take("YoungsterAge"),
                HomeLowMorale = Take("HomeLowMorale"),
                StartCondition = Take("StartCondition"),
                RecoveryBase = Take("RecoveryBase"),
                RecoveryStaminaDivisor = Take("RecoveryStaminaDivisor"),
                VeteranRecoveryPenalty = Take("VeteranRecoveryPenalty"),
                ReturnCondition = Take("ReturnCondition"),
                YellowsToSuspend = Take("YellowsToSuspend"),
                RedBan = Take("RedBan"),
                ShortRestDays = Take("ShortRestDays"),
                MinAvailable = Take("MinAvailable"),
                EmergencyCondition = Take("EmergencyCondition"),
                BenchSize = Take("BenchSize"),
                MoraleStart = Take("MoraleStart"),
                MoraleWin = Take("MoraleWin"),
                MoraleDraw = Take("MoraleDraw"),
                MoraleLoss = Take("MoraleLoss"),
                MoraleBigLoss = Take("MoraleBigLoss"),
                MoraleStarter = Take("MoraleStarter"),
                MoraleUnused = Take("MoraleUnused"),
                MoraleGoal = Take("MoraleGoal"),
                MoraleTarget = Take("MoraleTarget"),
                MoraleDivisor = Take("MoraleDivisor"),
                MoraleMin = Take("MoraleMin"),
                MoraleMax = Take("MoraleMax"),
                CohesionStart = Take("CohesionStart"),
                CohesionKeep9 = Take("CohesionKeep9"),
                CohesionKeep7 = Take("CohesionKeep7"),
                CohesionKeep5 = Take("CohesionKeep5"),
                CohesionKeepFew = Take("CohesionKeepFew"),
                CohesionMin = Take("CohesionMin"),
                CohesionMax = Take("CohesionMax"),
                BoardStart = Take("BoardStart"),
                CrowdStart = Take("CrowdStart"),
                FavourPerStrength = Take("FavourPerStrength"),
                FavourHome = Take("FavourHome"),
                FavourAway = Take("FavourAway"),
                FavourLimit = Take("FavourLimit"),
                BoardWin = Take("BoardWin"),
                CrowdWin = Take("CrowdWin"),
                BoardDrawDivisor = Take("BoardDrawDivisor"),
                CrowdDrawDivisor = Take("CrowdDrawDivisor"),
                BoardLoss = Take("BoardLoss"),
                CrowdLoss = Take("CrowdLoss"),
                BoardBigLoss = Take("BoardBigLoss"),
                CrowdBigLoss = Take("CrowdBigLoss"),
                StreakBonus = Take("StreakBonus"),
                DerbyMultiplier = Take("DerbyMultiplier"),
                BoardPatientPercent = Take("BoardPatientPercent"),
                BoardBalancedPercent = Take("BoardBalancedPercent"),
                BoardDemandingPercent = Take("BoardDemandingPercent"),
                ProtestCrowd = Take("ProtestCrowd"),
                ProtestBoard = Take("ProtestBoard"),
                AlertBoard = Take("AlertBoard"),
                UltimatumBoard = Take("UltimatumBoard"),
                UltimatumMinGames = Take("UltimatumMinGames"),
                UltimatumPoints = Take("UltimatumPoints"),
                UltimatumGames = Take("UltimatumGames"),
                UltimatumRecovery = Take("UltimatumRecovery"),
                GoalTopRank = Take("GoalTopRank"),
                GoalTopPosition = Take("GoalTopPosition"),
                GoalMidRank = Take("GoalMidRank"),
                GoalMidPosition = Take("GoalMidPosition"),
                GoalLowPosition = Take("GoalLowPosition"),
                ReputationC = Take("ReputationC"),
                ReputationB = Take("ReputationB"),
                ReputationA = Take("ReputationA"),
                OfferStrongFrom = Take("OfferStrongFrom"),
                OfferStrongTo = Take("OfferStrongTo"),
                OfferMidTo = Take("OfferMidTo"),
                OfferWeakTo = Take("OfferWeakTo"),
                PromotedCount = Take("PromotedCount"),
                PoolTop = Take("PoolTop"),
                ReputationChampion = Take("ReputationChampion"),
                ReputationPromoted = Take("ReputationPromoted"),
                ReputationGoal = Take("ReputationGoal"),
                ReputationMissed = Take("ReputationMissed"),
                ReputationRelegated = Take("ReputationRelegated"),
                ReputationSacked = Take("ReputationSacked"),
                BoardChampion = Take("BoardChampion"),
                BoardPromoted = Take("BoardPromoted"),
                BoardGoal = Take("BoardGoal"),
                BoardMissed = Take("BoardMissed"),
                BoardRelegated = Take("BoardRelegated"),
                SackRelegatedGoal = Take("SackRelegatedGoal"),
                SackPositionsBelow = Take("SackPositionsBelow"),
                OfferReputationB = Take("OfferReputationB"),
                OfferReputationA = Take("OfferReputationA"),
                OffersWhenSacked = Take("OffersWhenSacked"),
                MaxYearEndOffers = Take("MaxYearEndOffers"),
                BestPlayerMinApps = Take("BestPlayerMinApps"),
            };
            if (root.Count != 0)
            {
                throw new FormatException("Unknown tuning keys: " + root.ToString());
            }
            return tuning;
        }
    }
}
