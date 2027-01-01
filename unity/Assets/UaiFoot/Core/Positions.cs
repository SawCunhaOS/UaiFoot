// From crates/core/src/tactics/posicoes.rs (loss, class, best substitute, substitution locks)
// and crates/core/src/entities/player.rs (forca_efetiva_posicao).
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    // from the best to the worst fit
    internal enum Fit { Natural, Boa, Aceitavel, Ruim, Emergencia }

    internal static class Positions
    {
        private const int GoodCap = 1000;
        private const int AcceptableCap = 2500;

        public static int FamiliarityOf(Player p, Position pos)
        {
            int f = p.Familiarity[(int)pos];
            return f < 0 ? 2 : f;
        }

        /// <summary>The first natural position in enum order, or null.</summary>
        public static Position? FirstNatural(Player p)
        {
            for (int i = 0; i < 12; i++)
            {
                if (p.Familiarity[i] == 0)
                {
                    return (Position)i;
                }
            }
            return null;
        }

        public static bool IsGoalkeeper(Player p) => FirstNatural(p) == Position.Gol;

        private static bool Crosses(Player p, Position pos) =>
            FirstNatural(p).HasValue && FamiliarityOf(p, pos) != 0 && IsGoalkeeper(p) != (pos == Position.Gol);

        /// <summary>Strength lost by `p` at `pos`, in basis points.</summary>
        public static int LossBps(Player p, Position pos, PlayerRules rules)
        {
            int familiarity = FamiliarityOf(p, pos);
            int legacy = familiarity == 0 ? rules.NaturalLoss : familiarity == 1 ? rules.AdaptedLoss : rules.ImprovisedLoss;
            if (familiarity == 0 || !rules.HasCompatibility)
            {
                return legacy;
            }
            if (Crosses(p, pos))
            {
                return rules.EmergencyLoss;
            }
            bool hasNatural = false;
            int? best = familiarity == 1 ? legacy : (int?)null;
            for (int natural = 0; natural < 12; natural++)
            {
                if (p.Familiarity[natural] != 0)
                {
                    continue;
                }
                hasNatural = true;
                int loss = rules.Compatibility[natural, (int)pos];
                if (loss >= 0 && (best == null || loss < best))
                {
                    best = loss;
                }
            }
            return best ?? (hasNatural ? rules.EmergencyLoss : legacy);
        }

        /// <summary>Strength at the position, 0..10_000.</summary>
        public static int Strength(Player p, Position pos, PlayerRules rules)
        {
            long sum = 0;
            int[] weights = rules.Weights[(int)pos];
            if (weights != null)
            {
                for (int a = 0; a < 16; a++)
                {
                    sum += (long)p.Attributes[a] * weights[a];
                }
            }
            long baseBps = Math.Min((sum + 50) / 100, 10000);
            long factor = Math.Max(0, 10000 - LossBps(p, pos, rules));
            return (int)((baseBps * factor + 5000) / 10000);
        }

        public static Fit FitOf(Player p, Position pos, PlayerRules rules)
        {
            if (FamiliarityOf(p, pos) == 0)
            {
                return Fit.Natural;
            }
            if (Crosses(p, pos))
            {
                return Fit.Emergencia;
            }
            int loss = LossBps(p, pos, rules);
            if (loss == 0)
            {
                return Fit.Natural;
            }
            if (loss <= GoodCap)
            {
                return Fit.Boa;
            }
            if (loss <= AcceptableCap)
            {
                return Fit.Aceitavel;
            }
            return rules.HasCompatibility && loss >= rules.EmergencyLoss ? Fit.Emergencia : Fit.Ruim;
        }

        /// <summary>The order of a candidate: fit, then strength by condition, then the lowest id.</summary>
        public readonly struct Key : IComparable<Key>
        {
            public Key(Fit fit, uint score, int id)
            {
                Fit = fit;
                Score = score;
                Id = id;
            }

            public readonly Fit Fit;
            public readonly uint Score;
            public readonly int Id;

            public int CompareTo(Key other)
            {
                if (Fit != other.Fit)
                {
                    return Fit.CompareTo(other.Fit);
                }
                return Score != other.Score ? other.Score.CompareTo(Score) : Id.CompareTo(other.Id);
            }
        }

        /// <summary>The best candidate for `pos` with a fit no worse than `cap`.</summary>
        public static Key? Best(PlayerRules rules, IReadOnlyList<Player> candidates, Position pos, Fit cap, Func<int, int> condition)
        {
            Key? best = null;
            for (int i = 0; i < candidates.Count; i++)
            {
                Player p = candidates[i];
                uint score = (uint)Strength(p, pos, rules) * MatchState.ConditionFactor(condition(p.Id));
                var key = new Key(FitOf(p, pos, rules), score, p.Id);
                if (key.Fit <= cap && (best == null || key.CompareTo(best.Value) < 0))
                {
                    best = key;
                }
            }
            return best;
        }

        /// <summary>
        /// Why the user's substitution breaks a position rule (an outfield player in goal with a goalkeeper on the
        /// bench, or the reverse); null when it does not.
        /// </summary>
        public static string SubstitutionLock(MatchState state, int side, int playerOut, int playerIn)
        {
            Team team = state.Teams[side];
            FieldPlayer leaving = team.Find(playerOut);
            if (leaving == null || !state.Data.TryPlayer(playerIn, out Player p))
            {
                return null;
            }
            bool noKeeper = !team.Players.Exists(j => j.Position == Position.Gol);
            Position slot = noKeeper && IsGoalkeeper(p) ? Position.Gol : leaving.Position;
            bool keeperFree = false, outfieldFree = false;
            foreach (Reserve r in team.Bench)
            {
                if (r.Id == playerIn || !state.Data.TryPlayer(r.Id, out Player other))
                {
                    continue;
                }
                if (IsGoalkeeper(other))
                {
                    keeperFree = true;
                }
                else
                {
                    outfieldFree = true;
                }
            }
            Fit fit = FitOf(p, slot, state.Data.PlayerRules);
            if (fit == Fit.Natural || fit == Fit.Boa)
            {
                return null;
            }
            if (slot == Position.Gol && !IsGoalkeeper(p))
            {
                return keeperFree ? "Há goleiro no banco: jogador de linha não vai para o gol." : null;
            }
            if (slot != Position.Gol && IsGoalkeeper(p))
            {
                return outfieldFree ? "Goleiro não joga na linha havendo jogador de linha no banco." : null;
            }
            return null;
        }
    }
}
