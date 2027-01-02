// The automatic lineup: the assistant's eleven and bench.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    internal static class LineupBuilder
    {
        /// <summary>
        /// The goalkeeper first, then the cells with fewest natural candidates left, each with the best fit and
        /// strength by today's condition; the lowest id on a tie.
        /// </summary>
        /// <param name="available">Who can play; not changed.</param>
        public static LineupChoice Build(FriendlyData data, Formation formation, Posture posture,
            IReadOnlyList<Player> available, Func<int, int> condition, int benchSize)
        {
            var left = new List<Player>(available);
            var starters = new SlotChoice[formation.Cells.Length + 1];
            var filled = new bool[starters.Length];
            starters[0] = new SlotChoice { PlayerId = -1, Row = -1, Col = -1 };
            for (int i = 0; i < formation.Cells.Length; i++)
            {
                starters[i + 1] = new SlotChoice { PlayerId = -1, Row = formation.Cells[i].Row, Col = formation.Cells[i].Col };
            }
            Position At(int slot) =>
                slot == 0 ? Position.Gol : data.Tactics.PositionAt(formation.Cells[slot - 1]).Value;

            void Fill(int slot)
            {
                Positions.Key? best = Positions.Best(data.PlayerRules, left, At(slot), Fit.Emergencia, condition);
                filled[slot] = true;
                if (best.HasValue)
                {
                    starters[slot].PlayerId = best.Value.Id;
                    left.RemoveAll(p => p.Id == best.Value.Id);
                }
            }

            Fill(0);
            for (int pick = 1; pick < starters.Length; pick++)
            {
                int scarcest = -1, fewest = int.MaxValue;
                for (int slot = 1; slot < starters.Length; slot++)
                {
                    if (filled[slot])
                    {
                        continue;
                    }
                    Position position = At(slot);
                    int naturals = 0;
                    foreach (Player p in left)
                    {
                        naturals += Positions.FamiliarityOf(p, position) == 0 ? 1 : 0;
                    }
                    if (naturals < fewest)
                    {
                        scarcest = slot;
                        fewest = naturals;
                    }
                }
                Fill(scarcest);
            }
            var bench = new List<int>();
            foreach (Player p in left)
            {
                if (bench.Count < benchSize)
                {
                    bench.Add(p.Id);
                }
            }
            bench.Sort();
            // fewer than eleven leaves no hole in the lineup, only a shorter one
            return new LineupChoice
            {
                Formation = formation.Id,
                Posture = posture,
                Starters = Array.FindAll(starters, s => s.PlayerId >= 0),
                Bench = bench.ToArray(),
            };
        }
    }
}
