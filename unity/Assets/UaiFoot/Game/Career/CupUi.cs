using System;
using System.Collections.Generic;
using UaiFoot.Core;

namespace UaiFoot.Game
{
    /// <summary>The words of the cups, the same on every screen (docs/design/cups.md).</summary>
    public static class CupUi
    {
        public static string Name(Cup cup) => cup == Cup.State ? "Estadual" : "Copa do Brasil";

        /// <summary>The phase in one word where it has one: "Oitavas", "Quartas", "1ª fase".</summary>
        public static string Phase(Cup cup, int phase)
        {
            string name = UaiFoot.Core.Career.PhaseName(cup, phase);
            int of = name.IndexOf(" de final", StringComparison.Ordinal);
            return of < 0 ? name : name.Substring(0, of);
        }

        /// <summary>"Copa do Brasil · Oitavas".</summary>
        public static string Title(App app, Fixture tie) => Name(tie.Cup) + " · " + Phase(tie.Cup, tie.Round);

        /// <summary>"2 x 1", "1 x 1 (5 x 4 pên.)"; "x" while it has not been played.</summary>
        public static string Score(Fixture tie) =>
            !tie.Played ? "x"
            : tie.HomeGoals + " x " + tie.AwayGoals
                + (tie.HomePens >= 0 ? " (" + tie.HomePens + " x " + tie.AwayPens + " pên.)" : "");

        /// <summary>How far above or below mine the other club plays; null in the same division.</summary>
        public static string Steps(Career career, int clubId)
        {
            int steps = career.StepsAbove(clubId);
            if (steps == 0)
                return null;
            int count = Math.Abs(steps);
            string many = count == 1 ? "Uma divisão" : count == 2 ? "Duas divisões" : count == 3 ? "Três divisões" : count + " divisões";
            return many + (steps > 0 ? " acima" : " abaixo");
        }

        /// <summary>
        /// The bracket from a phase on, one column each, ordered so that the two ties that feed a game stand together.
        /// A column is empty while its phase has not been drawn.
        /// </summary>
        public static Fixture[][] Columns(CupState cup, int firstPhase, int lastPhase)
        {
            var columns = new Fixture[lastPhase - firstPhase + 1][];
            Fixture[] next = null;
            for (int phase = lastPhase; phase >= firstPhase; phase--)
            {
                var ties = new List<Fixture>(Array.FindAll(cup.Ties, f => f.Round == phase));
                ties.Sort((a, b) => a.Id.CompareTo(b.Id));
                if (next != null && next.Length > 0)
                {
                    var ordered = new List<Fixture>();
                    foreach (Fixture game in next)
                    {
                        foreach (int club in new[] { game.Home, game.Away })
                        {
                            Fixture from = ties.Find(f => f.Home == club || f.Away == club);
                            if (from != null && ties.Remove(from))
                                ordered.Add(from);
                        }
                    }
                    ordered.AddRange(ties);
                    ties = ordered;
                }
                next = ties.ToArray();
                columns[phase - firstPhase] = next;
            }
            return columns;
        }
    }
}
