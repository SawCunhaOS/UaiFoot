// From crates/core/src/inbox.rs (politica_padrao, postura_da_ia): what the assistant and the AI decide in a match.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    internal enum ResponseKind { Keep, Substitute, PlayShort, Sacrifice }

    internal readonly struct Response
    {
        private Response(ResponseKind kind, int playerOut = -1, int playerIn = -1, Position? position = null)
        {
            Kind = kind;
            Out = playerOut;
            In = playerIn;
            Position = position;
        }

        public readonly ResponseKind Kind;
        public readonly int Out;
        public readonly int In;
        /// <summary>Where who comes in plays, when it is not the position of who left.</summary>
        public readonly Position? Position;

        public static Response Keep => new Response(ResponseKind.Keep);
        public static Response PlayShort => new Response(ResponseKind.PlayShort);
        public static Response Sacrifice => new Response(ResponseKind.Sacrifice);
        public static Response Substitute(int playerOut, int playerIn, Position? position = null) =>
            new Response(ResponseKind.Substitute, playerOut, playerIn, position);
    }

    internal sealed partial class MatchState
    {
        private const int DaysToLeave = 21;
        private const int LastWindowMinute = 30;
        private const int BookedMinute = 60;

        private static bool IsDefender(Position p) =>
            p == Position.Zag || p == Position.Vol || p == Position.Ld || p == Position.Le || p == Position.Ala;

        private static bool IsAttacker(Position p) =>
            p == Position.Pd || p == Position.Pe || p == Position.Sa || p == Position.Ca;

        private static bool IsMidfielder(Position p) => p == Position.Vol || p == Position.Mc || p == Position.Mei;

        private static readonly Position[] Attacking = { Position.Ca, Position.Sa, Position.Mei, Position.Pd, Position.Pe };
        private static readonly Position[] Holding = { Position.Vol, Position.Zag };

        private List<Player> BenchPlayers(Team team)
        {
            var bench = new List<Player>(team.Bench.Count);
            foreach (Reserve r in team.Bench)
            {
                if (Data.TryPlayer(r.Id, out Player p))
                {
                    bench.Add(p);
                }
            }
            return bench;
        }

        /// <summary>The substitute that fits the position, by this match's condition.</summary>
        private Positions.Key? BestReserve(Team team, Position position, Fit cap) =>
            Positions.Best(Data.PlayerRules, BenchPlayers(team), position, cap, ConditionNow);

        private Response InjuryResponse(int side, int id, int days)
        {
            Team team = Teams[side];
            FieldPlayer leaving = team.Find(id);
            if (leaving != null && CanSubstitute(team))
            {
                // mandatory: anything but an emergency
                Positions.Key? entering = BestReserve(team, leaving.Position, Fit.Ruim);
                if (entering.HasValue)
                {
                    return Response.Substitute(id, entering.Value.Id);
                }
            }
            return days > DaysToLeave ? Response.PlayShort : Response.Sacrifice;
        }

        private static FieldPlayer Weakest(Team team, Predicate<Position> positions, int minimum)
        {
            FieldPlayer weakest = null;
            int count = 0;
            foreach (FieldPlayer j in team.Players)
            {
                if (!positions(j.Position))
                {
                    continue;
                }
                count++;
                if (weakest == null || j.Strength < weakest.Strength || (j.Strength == weakest.Strength && j.Id < weakest.Id))
                {
                    weakest = j;
                }
            }
            return count >= minimum ? weakest : null;
        }

        private Response NoKeeperResponse(int side)
        {
            Team team = Teams[side];
            Positions.Key? entering = BestReserve(team, Position.Gol, Fit.Aceitavel);
            // the weakest attacker if there are two or more, otherwise the weakest outfield player
            FieldPlayer leaving = Weakest(team, IsAttacker, 2) ?? Weakest(team, p => p != Position.Gol, 1);
            return CanSubstitute(team) && leaving != null && entering.HasValue
                ? Response.Substitute(leaving.Id, entering.Value.Id)
                : Response.Keep;
        }

        /// <summary>An optional substitution: keeps one for injuries and, before the last window, a stoppage.</summary>
        private bool Optional(Team team)
        {
            bool last = Phase == MatchPhase.SecondHalf ? MinuteOfHalf >= LastWindowMinute : Phase == MatchPhase.ExtraSecondHalf;
            bool spareSubstitution = team.Substitutions + 1 < MaxSubstitutions;
            bool spareWindow = last || FreeWindow || team.WindowOpen || team.Windows + 1 < MaxWindows;
            return CanSubstitute(team) && spareSubstitution && spareWindow;
        }

        private int GoalDifference(int side) => Teams[side].Goals - Teams[1 - side].Goals;

        /// <summary>0 to 45 in the first half, 45 to 90 in the second, and so on.</summary>
        private int ClockMinute
        {
            get
            {
                switch (Phase)
                {
                    case MatchPhase.FirstHalf: return MinuteOfHalf;
                    case MatchPhase.HalfTime: return 45;
                    case MatchPhase.SecondHalf: return 45 + MinuteOfHalf;
                    case MatchPhase.ExtraFirstHalf: return 90 + MinuteOfHalf;
                    case MatchPhase.ExtraHalfTime: return 105;
                    case MatchPhase.ExtraSecondHalf: return 105 + MinuteOfHalf;
                    default: return 120;
                }
            }
        }

        private Response TiredResponse(int side)
        {
            Team team = Teams[side];
            if (!Optional(team))
            {
                return Response.Keep;
            }
            int limit = Data.Tactics.RotationCondition;
            FieldPlayer leaving = null;
            int lowest = 0;
            foreach (FieldPlayer j in team.Players)
            {
                if (j.Position == Position.Gol || j.Sacrificed)
                {
                    continue;
                }
                int condition = ConditionNow(j.Id);
                if (condition < limit && (leaving == null || condition < lowest || (condition == lowest && j.Id < leaving.Id)))
                {
                    leaving = j;
                    lowest = condition;
                }
            }
            if (leaving == null)
            {
                return Response.Keep;
            }
            Positions.Key? entering = BestReserve(team, leaving.Position, Fit.Aceitavel);
            return entering.HasValue && ConditionNow(entering.Value.Id) > lowest
                ? Response.Substitute(leaving.Id, entering.Value.Id)
                : Response.Keep;
        }

        private Response BookedResponse(int side)
        {
            Team team = Teams[side];
            if (!Optional(team) || ClockMinute < BookedMinute || GoalDifference(side) < 0)
            {
                return Response.Keep;
            }
            foreach (FieldPlayer j in team.Players)
            {
                if (IsDefender(j.Position) && !j.Sacrificed && Booked(j.Id))
                {
                    Positions.Key? entering = BestReserve(team, j.Position, Fit.Aceitavel);
                    if (entering.HasValue)
                    {
                        return Response.Substitute(j.Id, entering.Value.Id);
                    }
                }
            }
            return Response.Keep;
        }

        /// <summary>How many minutes earlier the coach reacts to the score.</summary>
        private int Anticipation(Team team) => Data.CoachTactics(team.Coach) / 4;

        /// <summary>
        /// Losing, the most tired spare defender leaves and an attacker comes in; winning by one near the end, the
        /// most tired attacker leaves for a midfielder or defender.
        /// </summary>
        private Response ScoreResponse(int side)
        {
            Team team = Teams[side];
            if (!Optional(team))
            {
                return Response.Keep;
            }
            int diff = GoalDifference(side);
            int minute = Math.Min(255, ClockMinute + Anticipation(team));
            bool chasing = (diff == -1 && minute >= 60) || (diff <= -2 && minute >= 70);
            if (!chasing && !(diff == 1 && minute >= 75))
            {
                return Response.Keep;
            }
            int Count(Position p) => team.Players.FindAll(j => j.Position == p).Count;
            bool defendersToSpare = Count(Position.Zag) > 2, holdersToSpare = Count(Position.Vol) > 1;
            FieldPlayer leaving = null;
            int lowest = 0;
            foreach (FieldPlayer j in team.Players)
            {
                bool candidate = chasing
                    ? (j.Position == Position.Zag && defendersToSpare) || (j.Position == Position.Vol && holdersToSpare)
                    : IsAttacker(j.Position);
                if (!candidate)
                {
                    continue;
                }
                int condition = ConditionNow(j.Id);
                if (leaving == null || condition < lowest || (condition == lowest && j.Id < leaving.Id))
                {
                    leaving = j;
                    lowest = condition;
                }
            }
            if (leaving == null || leaving.Sacrificed)
            {
                return Response.Keep;
            }
            return Entering(team, leaving.Id, chasing ? Attacking : Holding);
        }

        /// <summary>The best pair (substitute, position) among `positions`, only natural or good fits.</summary>
        private Response Entering(Team team, int playerOut, Position[] positions)
        {
            List<Player> bench = BenchPlayers(team);
            Positions.Key? best = null;
            Position at = Position.Gol;
            foreach (Position position in positions)
            {
                Positions.Key? found = Positions.Best(Data.PlayerRules, bench, position, Fit.Boa, ConditionNow);
                if (!found.HasValue)
                {
                    continue;
                }
                Player p = Data.GetPlayer(found.Value.Id);
                // between positions the strength does not carry the condition
                var key = new Positions.Key(
                    Positions.FitOf(p, position, Data.PlayerRules),
                    (uint)Positions.Strength(p, position, Data.PlayerRules),
                    p.Id);
                int order = best.HasValue ? key.CompareTo(best.Value) : -1;
                if (order < 0 || (order == 0 && position < at))
                {
                    best = key;
                    at = position;
                }
            }
            return best.HasValue ? Response.Substitute(playerOut, best.Value.Id, at) : Response.Keep;
        }

        /// <summary>After an expulsion `moved` already fills the slot: swap for the natural substitute.</summary>
        private Response ExpulsionResponse(int side, int moved, Position position)
        {
            Team team = Teams[side];
            if (!(CanSubstitute(team) && GoalDifference(side) >= 0 && Optional(team)))
            {
                return Response.Keep;
            }
            Positions.Key? entering = BestReserve(team, position, Fit.Boa);
            return entering.HasValue ? Response.Substitute(moved, entering.Value.Id) : Response.Keep;
        }

        /// <summary>Who drops to the slot left by a sent off outfield player; null: nobody.</summary>
        private int? WhoDrops(int side, Position vacated)
        {
            if (vacated == Position.Gol || IsAttacker(vacated))
            {
                return null;
            }
            Team team = Teams[side];
            FieldPlayer moved = Weakest(team, IsAttacker, 2) ?? (IsMidfielder(vacated) ? null : Weakest(team, IsMidfielder, 2));
            return moved?.Id;
        }

        private int MeanStrength(Team team)
        {
            uint sum = 0;
            foreach (FieldPlayer j in team.Players)
            {
                if (Data.TryPlayer(j.Id, out Player p))
                {
                    sum += (uint)Positions.Strength(p, j.Position, Data.PlayerRules);
                }
            }
            return (int)(team.Players.Count == 0 ? 0 : sum / (uint)team.Players.Count / 100);
        }

        /// <summary>The posture the AI wants now, from the kick-off one; null on a team without tactic.</summary>
        private Posture? AiPosture(int side)
        {
            Team team = Teams[side], other = Teams[1 - side];
            if (!team.Tactic.BasePosture.HasValue)
            {
                return null;
            }
            Posture posture = team.Tactic.BasePosture.Value;
            int diff = GoalDifference(side);
            if (team.Total < other.Total)
            {
                if (diff >= 1)
                {
                    posture = posture < Posture.Defensiva ? posture : Posture.Defensiva;
                }
                else if (diff == 0)
                {
                    posture = Posture.Equilibrada;
                }
            }
            else if (other.Total < team.Total && diff <= 0)
            {
                posture = Shift(posture, 1);
            }
            int minute = Math.Min(255, ClockMinute + Anticipation(team));
            int gap = MeanStrength(team) - MeanStrength(other) + (side == 0 ? 3 : -3);
            if (diff <= -2 && minute >= 70)
            {
                return Posture.TudoAoAtaque;
            }
            if (diff == -1 && minute >= 60)
            {
                return Shift(posture, 1);
            }
            if (diff == 0 && minute >= 70 && side == 0 && gap >= 4)
            {
                return Shift(posture, 1);
            }
            if (diff == 1 && minute >= 85)
            {
                return Posture.Retranca;
            }
            if (diff == 1 && minute >= 75)
            {
                return Shift(posture, -1);
            }
            if (diff >= 2 && minute >= 70)
            {
                return Posture.Defensiva;
            }
            return posture;
        }

        private static Posture Shift(Posture posture, int steps) =>
            (Posture)Math.Max(0, Math.Min((int)posture + steps, (int)Posture.TudoAoAtaque));
    }
}
