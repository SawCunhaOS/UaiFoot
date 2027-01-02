// From crates/core/src/tactics.rs: the coach's tactic and TaticaEmJogo.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    internal sealed class TacticSlot
    {
        public int Player;
        /// <summary>Null: the goalkeeper.</summary>
        public Cell? Cell;
        public Role Role;
        /// <summary>-1 go forward, -2 stay back, otherwise the id of the marked opponent.</summary>
        public int[] Instructions = Array.Empty<int>();
    }

    internal sealed class Tactic
    {
        public const int GoForward = -1;
        public const int StayBack = -2;

        public string Formation;
        public Posture Posture;
        public List<PlayStyle> Styles = new List<PlayStyle>();
        public List<TacticSlot> Slots = new List<TacticSlot>();
        public int Captain = -1;
        public List<int> Penalties = new List<int>();
        public int FreeKick = -1;
        public int Corner = -1;

        public Tactic Clone()
        {
            var slots = new List<TacticSlot>(Slots.Count);
            foreach (TacticSlot s in Slots)
            {
                slots.Add(new TacticSlot { Player = s.Player, Cell = s.Cell, Role = s.Role, Instructions = s.Instructions });
            }
            return new Tactic
            {
                Formation = Formation,
                Posture = Posture,
                Styles = new List<PlayStyle>(Styles),
                Slots = slots,
                Captain = Captain,
                Penalties = new List<int>(Penalties),
                FreeKick = FreeKick,
                Corner = Corner,
            };
        }

        /// <summary>Who came in takes the slot and the set pieces of who left.</summary>
        public void Inherit(int playerOut, int playerIn)
        {
            TacticSlot slot = Slots.Find(s => s.Player == playerOut);
            if (slot != null)
            {
                slot.Player = playerIn;
            }
            for (int i = 0; i < Penalties.Count; i++)
            {
                if (Penalties[i] == playerOut)
                {
                    Penalties[i] = playerIn;
                }
            }
            if (FreeKick == playerOut)
            {
                FreeKick = playerIn;
            }
            if (Corner == playerOut)
            {
                Corner = playerIn;
            }
        }
    }

    /// <summary>One side's tactic in a match, resolved at kick-off. The default is neutral.</summary>
    internal sealed class MatchTactic
    {
        private Sectors _team = Sectors.One;
        private readonly Dictionary<int, Sectors> _individual = new Dictionary<int, Sectors>();
        private int _captain = -1;
        private uint _captainBonus;
        private bool _concentrates;
        private bool _onFlanks;
        private uint _concentrationBps;
        private readonly List<(int Marker, int Target)> _markings = new List<(int, int)>();
        private uint _matchup;
        private readonly List<Sectors> _styles = new List<Sectors>();
        private TacticRules _rules;
        // with tactics.json the posture acts on the chance of the minute, not on the sectors
        private bool _postureOnChance;

        public uint MarkingBps;
        public List<int> Penalties = new List<int>();
        public int FreeKick = -1;
        public int Corner = -1;
        public Posture? Posture;
        public Posture? BasePosture;

        public static uint Matchup(TacticRules rules, string formation, string opponent, int coachTactics)
        {
            long matchup = rules.Matchups.TryGetValue(formation, out Dictionary<string, int> against) && against.TryGetValue(opponent, out int v) ? v : 0;
            long amplified = matchup > 0 ? 10000L + (long)coachTactics * rules.BpsPerTacticsPoint : 10000L;
            return (uint)Math.Max(0, 10000L + matchup * amplified / 10000L);
        }

        private static Sectors Combine(uint matchup, Sectors? posture, List<Sectors> styles)
        {
            var team = new Sectors(matchup, matchup, matchup);
            if (posture.HasValue)
            {
                team = team.Times(posture.Value);
            }
            foreach (Sectors weights in styles)
            {
                team = team.Times(weights);
            }
            return team;
        }

        public static MatchTactic Create(FriendlyData data, Lineup lineup, Lineup opponent)
        {
            var t = new MatchTactic();
            Tactic e = lineup.Tactic;
            if (e == null)
            {
                return t;
            }
            TacticRules rules = data.Tactics;
            int coachTactics = data.CoachTactics(data.GetClub(lineup.ClubId).CoachId);
            uint matchup = opponent.Tactic == null ? Sectors.Neutral : Matchup(rules, e.Formation, opponent.Tactic.Formation, coachTactics);
            foreach (PlayStyle style in e.Styles)
            {
                if (rules.Styles[(int)style] is Sectors weights)
                {
                    t._styles.Add(weights);
                }
            }
            t._rules = rules;
            t._matchup = matchup;
            t._postureOnChance = data.Plan != null;
            t._team = Combine(matchup, t.PostureWeights(e.Posture), t._styles);
            foreach (PlayStyle style in e.Styles)
            {
                if (style == PlayStyle.AtacarPeloMeio || style == PlayStyle.AtacarPelasLaterais)
                {
                    t._concentrates = true;
                    t._onFlanks = style == PlayStyle.AtacarPelasLaterais;
                    t._concentrationBps = (uint)rules.ConcentrationBps;
                    break;
                }
            }
            foreach (TacticSlot slot in e.Slots)
            {
                Sectors sectors = Sectors.One;
                if (rules.Roles[(int)slot.Role] is Sectors role)
                {
                    sectors = sectors.Times(role);
                }
                foreach (int instruction in slot.Instructions)
                {
                    if (instruction == Tactic.GoForward)
                    {
                        sectors = sectors.Times(rules.GoForward);
                    }
                    else if (instruction == Tactic.StayBack)
                    {
                        sectors = sectors.Times(rules.StayBack);
                    }
                    else
                    {
                        t._markings.Add((slot.Player, instruction));
                        sectors = sectors.Times(rules.Marker);
                    }
                }
                t._individual[slot.Player] = sectors;
            }
            if (data.TryPlayer(e.Captain, out Player captain))
            {
                t._captain = e.Captain;
                t._captainBonus = (uint)rules.CaptainBps * (uint)captain.Attributes[(int)Attr.Lideranca] / 99;
            }
            t.MarkingBps = (uint)rules.MarkingBps;
            t.Penalties = new List<int>(e.Penalties);
            t.FreeKick = e.FreeKick;
            t.Corner = e.Corner;
            t.Posture = e.Posture;
            t.BasePosture = e.Posture;
            return t;
        }

        /// <summary>The AI reacting to the score; nothing on a neutral side.</summary>
        public void ChangePosture(Posture posture)
        {
            if (Posture == null)
            {
                return;
            }
            _team = Combine(_matchup, PostureWeights(posture), _styles);
            Posture = posture;
        }

        private Sectors? PostureWeights(Posture posture) => _postureOnChance ? (Sectors?)null : _rules.Postures[(int)posture];

        public Sectors ForTeam(List<FieldPlayer> onPitch)
        {
            uint bonus = _captain >= 0 && onPitch.Exists(j => j.Id == _captain) ? _captainBonus : 0;
            uint With(uint v) => (uint)((ulong)v * (10000 + bonus) / 10000);
            return new Sectors(With(_team.Midfield), With(_team.Attack), With(_team.Defence));
        }

        public Sectors ForPlayer(int id, Position position)
        {
            Sectors s = _individual.TryGetValue(id, out Sectors own) ? own : Sectors.One;
            if (_concentrates)
            {
                bool flank = position == Position.Ld || position == Position.Le || position == Position.Ala ||
                             position == Position.Pd || position == Position.Pe;
                uint factor = flank == _onFlanks ? 10000 + _concentrationBps : 10000 - Math.Min(10000, _concentrationBps);
                s = new Sectors(s.Midfield, Sectors.Scale(s.Attack, factor), s.Defence);
            }
            return s;
        }

        /// <summary>Opponents with a marker among who is on the pitch.</summary>
        public HashSet<int> Marked(List<FieldPlayer> onPitch)
        {
            var marked = new HashSet<int>();
            foreach ((int marker, int target) in _markings)
            {
                if (onPitch.Exists(j => j.Id == marker))
                {
                    marked.Add(target);
                }
            }
            return marked;
        }
    }
}
