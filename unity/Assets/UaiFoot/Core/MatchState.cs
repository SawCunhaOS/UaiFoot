// From crates/core/src/match_sim/state.rs and mod.rs: input, state, kick-off factors and the clock.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    // same order as the Rust enums
    internal enum MatchType { Amistoso, Liga, Copa, Classico, AmistosoSelecao, AmistosoSelecaoComAcordo }

    internal enum SubstitutionLimit { Oficial, AmistosoSelecao, AmistosoSelecaoComAcordo }

    internal enum TiebreakMode { None, ExtraTimeThenPenalties, PenaltiesOnly }

    internal sealed class VarSwitches
    {
        public bool SemiAutomatic;
        public bool Corners;
    }

    internal sealed class MatchInput
    {
        public int Match;
        public int Days;
        public MatchType Type;
        public Lineup Home;
        public Lineup Away;
        public int Chaos;
        public SubstitutionLimit Limit;
        /// <summary>Null: the whistle is always the truth.</summary>
        public Referee Referee;
        /// <summary>Null: no VAR.</summary>
        public VarSwitches Var;
        public TiebreakMode Tiebreak;
        /// <summary>Goals of home and away in the earlier legs.</summary>
        public (int Home, int Away)? PriorAggregate;
        public bool Neutral;
        /// <summary>Null = no approach.</summary>
        public SidePlan HomePlan, AwayPlan;
    }

    /// <summary>A player on the pitch; the ratings already carry the factors of the match.</summary>
    internal sealed class FieldPlayer
    {
        public int Id;
        public Position Position;
        public uint Strength;
        public uint Finishing;
        public uint Crossing;
        public bool Sacrificed;
        /// <summary>Morale, condition, home, day and underdog, in basis points.</summary>
        public uint[] Factors;

        public const uint SacrificeFactor = 10000 - 4000;

        public FieldPlayer Clone() => (FieldPlayer)MemberwiseClone();

        /// <summary>Another rating with the same factors and the sacrifice.</summary>
        public uint Adjust(uint rating)
        {
            foreach (uint f in Factors)
            {
                rating = Sectors.Scale(rating, f);
            }
            return Sectors.Scale(rating, Sacrificed ? SacrificeFactor : Sectors.Neutral);
        }

        /// <summary>The team talk changes the morale weight and the ratings in the same proportion.</summary>
        public void Encourage(uint bps)
        {
            Factors = (uint[])Factors.Clone();
            Factors[0] = Sectors.Scale(Factors[0], bps);
            Strength = Sectors.Scale(Strength, bps);
            Finishing = Sectors.Scale(Finishing, bps);
            Crossing = Sectors.Scale(Crossing, bps);
        }

        public void Sacrifice()
        {
            Sacrificed = true;
            Strength = Sectors.Scale(Strength, SacrificeFactor);
            Finishing = Sectors.Scale(Finishing, SacrificeFactor);
            Crossing = Sectors.Scale(Crossing, SacrificeFactor);
        }
    }

    internal readonly struct Reserve
    {
        public Reserve(int id, uint[] factors)
        {
            Id = id;
            Factors = factors;
        }

        public readonly int Id;
        public readonly uint[] Factors;
    }

    internal sealed class Team
    {
        public int Club;
        public int Coach;
        public List<FieldPlayer> Players = new List<FieldPlayer>();
        public List<Reserve> Bench = new List<Reserve>();
        /// <summary>Waiting outside to (re)enter, with the minutes left.</summary>
        public List<(FieldPlayer Player, int Minutes)> Outside = new List<(FieldPlayer, int)>();
        public int Substitutions;
        public int Windows;
        public bool WindowOpen;
        public int CoachYellows;
        public bool AssistantInCharge;
        public uint KeeperDay = Sectors.Neutral;
        public MatchTactic Tactic = new MatchTactic();
        /// <summary>The approach being played; null without one.</summary>
        public SidePlan Plan;
        /// <summary>The change waiting to take effect, and in how many minutes.</summary>
        public Approach? NextApproach;
        public int ChangeIn;
        /// <summary>A bit per half already used for a change.</summary>
        public int ChangedHalves;
        public uint Midfield, Attack, Defence, Goalkeeper;
        public int Goals;

        public int Total => Players.Count + Outside.Count;

        public FieldPlayer Find(int id) => Players.Find(j => j.Id == id);

        /// <summary>The sector ratings with the tactic; playing short lowers the outfield ones.</summary>
        public void Recalculate(int maxOnPitch)
        {
            ulong present = (ulong)Players.Count;
            uint Line(uint rating) => (uint)(rating * Math.Min(present, (ulong)maxOnPitch) / (ulong)Math.Max(maxOnPitch, 1));
            Sectors team = Tactic.ForTeam(Players);
            ulong mid = 0, att = 0, def = 0, gk = 0, midW = 0, attW = 0, defW = 0, gkW = 0;
            foreach (FieldPlayer j in Players)
            {
                Sectors own = Tactic.ForPlayer(j.Id, j.Position);
                uint wm = Weights.Midfield(j.Position), wa = Weights.Attack(j.Position), wd = Weights.Defence(j.Position);
                mid += (ulong)Sectors.Scale(j.Strength, own.Midfield) * wm;
                att += (ulong)Sectors.Scale(j.Strength, own.Attack) * wa;
                def += (ulong)Sectors.Scale(j.Strength, own.Defence) * wd;
                midW += wm;
                attW += wa;
                defW += wd;
                if (j.Position == Position.Gol)
                {
                    gk += j.Strength;
                    gkW++;
                }
            }
            uint Mean(ulong sum, ulong weight) => weight == 0 ? 0 : (uint)(sum / weight);
            Midfield = Line(Sectors.Scale(Mean(mid, midW), team.Midfield));
            Attack = Line(Sectors.Scale(Mean(att, attW), team.Attack));
            Defence = Line(Sectors.Scale(Mean(def, defW), team.Defence));
            Goalkeeper = Mean(gk, gkW);
        }

        public Team Clone()
        {
            var team = (Team)MemberwiseClone();
            team.Players = new List<FieldPlayer>(Players.Count);
            foreach (FieldPlayer j in Players)
            {
                team.Players.Add(j.Clone());
            }
            return team;
        }
    }

    /// <summary>How much each position takes part in each sector.</summary>
    internal static class Weights
    {
        // indexed by Position: Gol Zag Ld Le Ala Vol Mc Mei Pd Pe Sa Ca
        private static readonly uint[] Mid = { 0, 1, 2, 2, 2, 4, 5, 4, 2, 2, 1, 1 };
        private static readonly uint[] Att = { 0, 1, 1, 1, 1, 1, 2, 4, 5, 5, 5, 6 };
        private static readonly uint[] Def = { 0, 6, 5, 5, 4, 4, 2, 1, 1, 1, 1, 1 };

        public static uint Midfield(Position p) => Mid[(int)p];
        public static uint Attack(Position p) => Att[(int)p];
        public static uint Defence(Position p) => Def[(int)p];
    }

    /// <summary>What a player did in a match.</summary>
    internal sealed class Performance
    {
        public int Player, Club, Strength;
        public bool Starter, SentOff;
        public Position Position;
        public int Minutes, Goals, Assists, PenaltiesWon, ShotsOnTarget, Tackles, Clearances, KeyPasses, Crosses;
        public int FoulsWon, Saves, Conceded, PenaltiesMissed, Fouls, Yellows, OwnGoals, InjuryDays;

        public bool HasPlay =>
            Goals > 0 || Assists > 0 || PenaltiesWon > 0 || ShotsOnTarget > 0 || Tackles > 0 || Clearances > 0 ||
            KeyPasses > 0 || Crosses > 0 || FoulsWon > 0 || Saves > 0 || PenaltiesMissed > 0 || Fouls > 0 ||
            Yellows > 0 || SentOff || OwnGoals > 0;
    }

    internal sealed partial class MatchState
    {
        /// <summary>Cap of stoppage time in a half, VAR included.</summary>
        private const int MaxStoppage = 54;
        private const uint HomeFactor = 10500;
        private const int KeeperDayChance = 800;
        private const uint KeeperDayBonus = 2000;
        private const uint UnderdogGap = 600;

        // `proposito`s of SystemTag::Partida, id = match. Changing a number changes every result.
        private const uint PreMatch = 3;
        private const uint StoppageStream = 4;
        private const uint PossessionStream = 5;
        private const uint PlayStream = 6;
        private const uint ConclusionStream = 7;
        private const uint BenchStream = 8;
        private const uint DisciplineStream = 9;
        private const uint InjuryStream = 10;
        private const uint CountdownStream = 11;
        private const uint ExitStream = 12;
        private const uint WhistleStream = 13;
        private const uint ReviewStream = 14;
        private const uint ShootoutStream = 15;
        private const uint TalkStream = 16;

        public readonly FriendlyData Data;
        public readonly MatchInput Input;
        public readonly ulong Seed;

        public MatchPhase Phase = MatchPhase.FirstHalf;
        /// <summary>Minutes played in the current half, stoppage included.</summary>
        public int MinuteOfHalf;
        /// <summary>Minutes with the ball.</summary>
        public readonly int[] Possession = new int[2];
        /// <summary>Extra time was started, whoever ended up deciding.</summary>
        public bool WentToExtra;
        /// <summary>Who had the ball in the last step; -1 if nobody played it.</summary>
        public int PossessionSide = -1;
        public readonly int[] Stoppage = new int[4];
        private readonly int[] _varSeconds = new int[4];
        public readonly Team[] Teams = new Team[2];
        public readonly SortedDictionary<int, Performance> Performances = new SortedDictionary<int, Performance>();
        public Shootout Shootout;
        public int? TiebreakWinner;

        /// <summary>The side the user commands; -1 = the default policy on both.</summary>
        public int UserSide = -1;
        /// <summary>The user already changed players or tactic: no more automatic decisions on that side.</summary>
        public bool UserTookOver;

        private Laws Laws => Data.Laws;

        private ChaCha8Rng Stream(uint purpose, int? tick) =>
            SeedTree.Stream(Seed, SeedTree.MatchTag, purpose, Input.Days, (uint)Input.Match, tick);

        /// <summary>The tick of the current minute; independent of the earlier stoppage.</summary>
        private int Tick
        {
            get
            {
                int half = Phase == MatchPhase.SecondHalf ? 1 : Phase == MatchPhase.ExtraFirstHalf ? 2 : Phase == MatchPhase.ExtraSecondHalf ? 3 : 0;
                return half * 100 + MinuteOfHalf;
            }
        }

        /// <summary>Checks the lineups and draws the stoppage and the day factors.</summary>
        public MatchState(FriendlyData data, MatchInput input, ulong seed)
        {
            Data = data;
            Input = input;
            Seed = seed;
            Lineup[] lineups = { input.Home, input.Away };
            if (input.Home.ClubId == input.Away.ClubId)
            {
                throw new ArgumentException("O clube não joga contra si mesmo.");
            }
            uint[] means = { BaseMean(input.Home), BaseMean(input.Away) };
            if (input.Home.Starters.Count < Laws.MinOnPitch && input.Away.Starters.Count < Laws.MinOnPitch)
            {
                throw new ArgumentException("Nenhum dos times tem o mínimo de jogadores.");
            }
            for (int side = 0; side < 2; side++)
            {
                int club = lineups[side].ClubId;
                Teams[side] = new Team { Club = club, Coach = data.GetClub(club).CoachId };
            }
            ChaCha8Rng rng = Stream(StoppageStream, null);
            for (int i = 0; i < 4; i++)
            {
                Stoppage[i] = 1 + (int)rng.Below(6);
            }
            rng = Stream(PreMatch, null);
            // the bench has its own stream: it does not move the starters' draws
            ChaCha8Rng benchRng = Stream(BenchStream, null);
            int amplitude = DayAmplitude(input.Chaos);
            for (int side = 0; side < 2; side++)
            {
                Lineup lineup = lineups[side];
                uint cohesion = CohesionFactor(data.GetClub(lineup.ClubId).Cohesion);
                // no fixture: the crowd and the weather are neutral
                uint home = (side == 0 && !input.Neutral ? HomeFactor : Sectors.Neutral);
                uint advantage = Sectors.Scale(home, cohesion);
                uint gap = means[1 - side] > means[side] ? means[1 - side] - means[side] : 0;
                uint underdog = gap >= UnderdogGap ? Sectors.Neutral + UnderdogBonus(input.Chaos, input.Type) : Sectors.Neutral;
                uint keeperDay = rng.Chance(KeeperDayChance) ? Sectors.Neutral + KeeperDayBonus : Sectors.Neutral;
                uint[] Factors(Player p, ChaCha8Rng draw)
                {
                    int day = 10000 + draw.RangeInclusive(-amplitude, amplitude);
                    return new[] { MoraleFactor(p.Morale), ConditionFactor(p.Condition), advantage, (uint)Math.Abs(day), underdog };
                }

                Team team = Teams[side];
                foreach (Starter s in lineup.Starters)
                {
                    Player p = data.GetPlayer(s.PlayerId);
                    uint[] factors = Factors(p, rng);
                    team.Players.Add(OnPitch(p, s.Position, factors, keeperDay, false));
                    Enter(s.PlayerId, lineup.ClubId, s.Position, RoundedStrength(p, s.Position), true);
                }
                foreach (int id in lineup.Bench)
                {
                    team.Bench.Add(new Reserve(id, Factors(data.GetPlayer(id), benchRng)));
                }
                team.KeeperDay = keeperDay;
                team.Tactic = MatchTactic.Create(data, lineup, lineups[1 - side]);
                // a copy: the match changes it, the input stays as given
                team.Plan = data.Plan == null ? null : (side == 0 ? input.HomePlan : input.AwayPlan)?.Clone();
                team.Recalculate(Laws.PlayersOnPitch);
            }
        }

        private int RoundedStrength(Player p, Position position) =>
            Math.Min(100, (Positions.Strength(p, position, Data.PlayerRules) + 50) / 100);

        /// <summary>A player at the position, with the strength adjusted by the factors.</summary>
        private FieldPlayer OnPitch(Player p, Position position, uint[] factors, uint keeperDay, bool sacrificed)
        {
            uint keeper = position == Position.Gol ? keeperDay : Sectors.Neutral;
            uint Adjust(uint value)
            {
                foreach (uint f in factors)
                {
                    value = Sectors.Scale(value, f);
                }
                return Sectors.Scale(value, keeper);
            }

            // the same position loss the strength already takes
            uint fit = (uint)Math.Max(0, 10000 - Positions.LossBps(p, position, Data.PlayerRules));
            uint Attribute(Attr a) => (uint)p.Attributes[(int)a] * fit / 100;
            var player = new FieldPlayer
            {
                Id = p.Id,
                Position = position,
                Strength = Adjust((uint)Positions.Strength(p, position, Data.PlayerRules)),
                Finishing = Adjust(Attribute(Attr.Finalizacao)),
                Crossing = Adjust(Attribute(Attr.Cruzamento)),
                Factors = factors,
            };
            if (sacrificed)
            {
                player.Sacrifice();
            }
            return player;
        }

        /// <summary>Validates the lineup and returns the mean strength of the starters, without the day factors.</summary>
        private uint BaseMean(Lineup lineup)
        {
            Exception Fail(string reason) => new ArgumentException($"Escalação inválida do clube {lineup.ClubId}: {reason}.");
            if (lineup.Starters.Count > Laws.PlayersOnPitch)
            {
                throw Fail("titulares demais");
            }
            int keepers = 0;
            uint sum = 0;
            var seen = new HashSet<int>();
            foreach (Starter s in lineup.Starters)
            {
                keepers += s.Position == Position.Gol ? 1 : 0;
                if (!seen.Add(s.PlayerId))
                {
                    throw Fail("jogador repetido");
                }
                sum += (uint)Positions.Strength(Data.GetPlayer(s.PlayerId), s.Position, Data.PlayerRules);
            }
            foreach (int id in lineup.Bench)
            {
                if (!seen.Add(id))
                {
                    throw Fail("jogador repetido");
                }
            }
            if (keepers != (lineup.Starters.Count > 0 ? 1 : 0))
            {
                throw Fail("é exatamente um goleiro");
            }
            return sum / (uint)Math.Max(lineup.Starters.Count, 1);
        }

        /// <summary>Opens the player's record of the match.</summary>
        private void Enter(int player, int club, Position position, int strength, bool starter)
        {
            if (!Performances.TryGetValue(player, out Performance p))
            {
                p = new Performance { Player = player, Club = club, Position = position, Strength = strength };
                Performances.Add(player, p);
            }
            if (starter)
            {
                p.Starter = true;
            }
        }

        public static uint MoraleFactor(int morale) => 9000 + (uint)morale * 20;

        public static uint ConditionFactor(int condition) => 7000 + (uint)condition * 30;

        private static uint CohesionFactor(int value) => 10000 - 300 + (uint)Math.Min(value, 100) * 600 / 100;

        /// <summary>The range of the day factor: 5% with chaos 0, 10% with 50, 18% with 100.</summary>
        private static int DayAmplitude(int chaos)
        {
            chaos = Math.Min(chaos, 100);
            return chaos <= 50 ? 500 + chaos * 10 : 1000 + (chaos - 50) * 16;
        }

        /// <summary>The underdog's bonus: 2% to 6% by chaos, half more in cups and derbies.</summary>
        private static uint UnderdogBonus(int chaos, MatchType type)
        {
            uint bonus = 200 + (uint)Math.Min(chaos, 100) * 4;
            return type == MatchType.Copa || type == MatchType.Classico ? bonus + bonus / 2 : bonus;
        }

        /// <summary>The VAR check time goes to the stoppage: each started minute is one more.</summary>
        private void AddCheckTime(int half, int seconds)
        {
            int before = _varSeconds[half];
            int after = Math.Min(before + seconds, ushort.MaxValue);
            _varSeconds[half] = after;
            int extra = (after + 59) / 60 - (before + 59) / 60;
            Stoppage[half] = Math.Min(Stoppage[half] + extra, MaxStoppage);
        }

        private bool InExtraTime =>
            Phase == MatchPhase.ExtraFirstHalf || Phase == MatchPhase.ExtraHalfTime || Phase == MatchPhase.ExtraSecondHalf;

        /// <summary>Regulation minutes of the current half.</summary>
        public int HalfLength => InExtraTime ? Laws.ExtraTimeMinutes : 45;

        /// <summary>Regulation minutes played before the current half.</summary>
        public int MinutesBefore
        {
            get
            {
                switch (Phase)
                {
                    case MatchPhase.FirstHalf: return 0;
                    case MatchPhase.ExtraFirstHalf: return 90;
                    case MatchPhase.ExtraHalfTime:
                    case MatchPhase.ExtraSecondHalf: return 90 + Laws.ExtraTimeMinutes;
                    case MatchPhase.PenaltyShootout: return 90;
                    default: return 45;
                }
            }
        }

        /// <summary>The clock (minute, stoppage); in a break, the minute after the half that ended.</summary>
        public (int Minute, int Stoppage) Clock
        {
            get
            {
                if (Phase == MatchPhase.HalfTime)
                {
                    return (46, 0);
                }
                if (Phase == MatchPhase.ExtraHalfTime)
                {
                    return (MinutesBefore + 1, 0);
                }
                int length = HalfLength;
                return (Math.Max(1, Math.Min(MinuteOfHalf, length)) + MinutesBefore, Math.Max(0, MinuteOfHalf - length));
            }
        }

        private EngineEvent Play(MatchEventKind kind, int side, int player)
        {
            (int minute, int stoppage) = Clock;
            return new EngineEvent(kind, minute, stoppage, Teams[side].Club, player);
        }

        /// <summary>The player's condition now, less the minutes of this match.</summary>
        public int ConditionNow(int id)
        {
            if (!Data.TryPlayer(id, out Player p))
            {
                return 0;
            }
            int minutes = Performances.TryGetValue(id, out Performance perf) ? perf.Minutes : 0;
            return Math.Max(0, p.Condition - Data.ConditionDrop(minutes, p.Attributes[(int)Attr.Resistencia]));
        }
    }

    /// <summary>What the engine emits; -1 where the Rust event carries nothing.</summary>
    internal struct EngineEvent
    {
        public EngineEvent(MatchEventKind kind, int minute = -1, int stoppage = -1, int club = -1, int player = -1)
        {
            this = default;
            Kind = kind;
            Minute = minute;
            Stoppage = stoppage;
            Club = club;
            Player = player;
            Other = -1;
        }

        public MatchEventKind Kind;
        public int Minute;
        public int Stoppage;
        public int Club;
        public int Player;
        public int Other;
        public int Detail;
        // DecisionReviewed: play, mode, seconds, field call and its player. ShootoutKick/Ended: order and score.
        // Shot, Goal, OwnGoal: origin, outcome, deflected (staging only, not part of the parity).
        public int A, B, C, D, E;
    }
}
