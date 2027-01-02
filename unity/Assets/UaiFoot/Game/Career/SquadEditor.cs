using System;
using System.Collections.Generic;
using UaiFoot.Core;
using Position = UaiFoot.Core.Position;

namespace UaiFoot.Game
{
    /// <summary>What the lineup editor asks of the season. The game answers from the career; tests use a fake.</summary>
    public interface ISquadRules
    {
        IReadOnlyList<SlotChoice> Slots(string formation);
        Position SlotPosition(int row, int col);
        int StrengthAt(int playerId, Position position);
        bool IsAvailable(int playerId);
        bool IsKeeper(int playerId);
        LineupChoice AutoLineup(string formation, Posture posture);
        LineupCheck CheckLineup(LineupChoice choice);
    }

    public sealed class CareerSquadRules : ISquadRules
    {
        private readonly Career career;

        public CareerSquadRules(Career career) => this.career = career;

        public IReadOnlyList<SlotChoice> Slots(string formation) => career.Slots(formation);
        public Position SlotPosition(int row, int col) => career.SlotPosition(row, col);
        public int StrengthAt(int playerId, Position position) => career.StrengthAt(playerId, position);
        public bool IsAvailable(int playerId) => career.IsAvailable(playerId);
        public bool IsKeeper(int playerId) => career.Data.GetPlayer(playerId).NaturalPosition == Position.Gol;
        public LineupChoice AutoLineup(string formation, Posture posture) => career.AutoLineup(formation, posture);
        public LineupCheck CheckLineup(LineupChoice choice) => career.CheckLineup(choice);
    }

    /// <summary>The lineup being edited. Nothing reaches the career until the screen confirms it.</summary>
    public sealed class SquadEditor
    {
        private readonly ISquadRules rules;
        private readonly IReadOnlyList<int> squad;
        private SlotChoice[] starters;
        private readonly List<int> bench = new List<int>();

        public string Formation { get; private set; }
        public Posture Posture { get; private set; }
        public Approach Approach { get; private set; }
        public bool Changed { get; private set; }
        /// <summary>11, goalkeeper first.</summary>
        public IReadOnlyList<SlotChoice> Starters => starters;
        public IReadOnlyList<int> Bench => bench;

        /// <param name="squad">Every player of the club.</param>
        public SquadEditor(ISquadRules rules, IReadOnlyList<int> squad, LineupChoice saved)
        {
            this.rules = rules;
            this.squad = squad;
            Load(saved);
        }

        private void Load(LineupChoice choice)
        {
            Formation = choice.Formation;
            Posture = choice.Posture;
            Approach = choice.Approach;
            starters = (SlotChoice[])choice.Starters.Clone();
            bench.Clear();
            bench.AddRange(choice.Bench);
        }

        /// <summary>The starter's cell, or -1.</summary>
        public int SlotOf(int playerId) => Array.FindIndex(starters, s => s.PlayerId == playerId);

        public Position PositionOf(int slot) =>
            starters[slot].Row < 0 ? Position.Gol : rules.SlotPosition(starters[slot].Row, starters[slot].Col);

        public LineupChoice Choice() => new LineupChoice
        {
            Formation = Formation,
            Posture = Posture,
            Approach = Approach,
            Starters = (SlotChoice[])starters.Clone(),
            Bench = bench.ToArray(),
        };

        /// <summary>Exchanges the places of two players of the squad; null when done, the reason when not.</summary>
        public string Swap(int first, int second)
        {
            if (first == second)
                return null;
            int a = SlotOf(first), b = SlotOf(second);
            string refused = Refuse(a, second) ?? Refuse(b, first);
            if (refused != null)
                return refused;
            int benchA = bench.IndexOf(first), benchB = bench.IndexOf(second);
            if (a >= 0)
                starters[a].PlayerId = second;
            if (b >= 0)
                starters[b].PlayerId = first;
            if (benchA >= 0)
                bench[benchA] = second;
            if (benchB >= 0)
                bench[benchB] = first;
            // two players outside the lineup and the bench: nothing to change
            if (a < 0 && b < 0 && benchA < 0 && benchB < 0)
                return null;
            Changed = true;
            CleanBench();
            return null;
        }

        /// <summary>
        /// Nobody who cannot play stays on the bench: the lineup would be refused. The strongest of the rest takes the
        /// place, where there is one.
        /// </summary>
        public void CleanBench()
        {
            for (int i = bench.Count - 1; i >= 0; i--)
            {
                if (rules.IsAvailable(bench[i]))
                    continue;
                bool keeper = rules.IsKeeper(bench[i]);
                int best = -1;
                foreach (int id in squad)
                {
                    if (SlotOf(id) < 0 && !bench.Contains(id) && rules.IsAvailable(id) && (best < 0 || rules.IsKeeper(id) == keeper))
                        best = id;
                }
                if (best < 0)
                    bench.RemoveAt(i);
                else
                    bench[i] = best;
                Changed = true;
            }
        }

        // the goal is for goalkeepers while there is one who can play
        private string Refuse(int slot, int incoming)
        {
            if (slot < 0)
                return null;
            bool goal = starters[slot].Row < 0, keeper = rules.IsKeeper(incoming);
            if (goal == keeper)
                return null;
            if (!goal)
                return "Goleiro só joga no gol.";
            foreach (int id in squad)
            {
                if (rules.IsKeeper(id) && rules.IsAvailable(id))
                    return "Só goleiro joga no gol.";
            }
            return null;
        }

        /// <summary>Who should take the place of that starter: the strongest available one outside, or -1.</summary>
        public int Suggest(int playerId)
        {
            int slot = SlotOf(playerId);
            if (slot < 0)
                return -1;
            Position position = PositionOf(slot);
            bool goal = starters[slot].Row < 0;
            int best = -1, strength = -1;
            // a keeper in goal and out of it only there, whenever the squad allows
            for (int pass = 0; pass < 2 && best < 0; pass++)
            {
                foreach (int id in squad)
                {
                    if (SlotOf(id) >= 0 || !rules.IsAvailable(id) || (pass == 0 && rules.IsKeeper(id) != goal))
                        continue;
                    int here = rules.StrengthAt(id, position);
                    if (here > strength)
                    {
                        best = id;
                        strength = here;
                    }
                }
            }
            return best;
        }

        /// <summary>The same eleven in another shape, each where they are strongest.</summary>
        public void SetFormation(string formation)
        {
            if (formation == Formation)
                return;
            var cells = new List<SlotChoice>(rules.Slots(formation)).ToArray();
            var waiting = new List<int>(11);
            int keeper = starters[0].PlayerId;
            foreach (SlotChoice slot in starters)
            {
                if (slot.Row >= 0)
                    waiting.Add(slot.PlayerId);
            }
            cells[0].PlayerId = keeper;
            var filled = new bool[cells.Length];
            filled[0] = true;
            while (waiting.Count > 0)
            {
                int bestPlayer = -1, bestCell = -1, best = -1;
                foreach (int id in waiting)
                {
                    for (int c = 1; c < cells.Length; c++)
                    {
                        if (filled[c])
                            continue;
                        int here = rules.StrengthAt(id, rules.SlotPosition(cells[c].Row, cells[c].Col));
                        if (here > best)
                        {
                            best = here;
                            bestPlayer = id;
                            bestCell = c;
                        }
                    }
                }
                cells[bestCell].PlayerId = bestPlayer;
                filled[bestCell] = true;
                waiting.Remove(bestPlayer);
            }
            starters = cells;
            Formation = formation;
            Changed = true;
        }

        public void SetPosture(Posture posture)
        {
            Changed |= posture != Posture;
            Posture = posture;
        }

        public void SetApproach(Approach approach)
        {
            Changed |= approach != Approach;
            Approach = approach;
        }

        /// <summary>The assistant's eleven and bench; how they play stays as chosen.</summary>
        public void Best()
        {
            Approach approach = Approach;
            Load(rules.AutoLineup(Formation, Posture));
            Approach = approach;
            Changed = true;
        }

        public LineupCheck Check() => rules.CheckLineup(Choice());

        public void Saved() => Changed = false;
    }
}
