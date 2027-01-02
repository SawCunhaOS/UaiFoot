using System;
using System.Collections.Generic;
using UaiFoot.Core;

namespace UaiFoot.Game
{
    /// <summary>The words of the cups, the same on every screen (docs/design/cups.md).</summary>
    public static class CupUi
    {
        public static string Name(Cup cup) =>
            cup == Cup.State ? "Estadual" : cup == Cup.Continental ? "Taça do Condor" : "Copa Nacional";

        /// <summary>Of the tab and the buttons' names.</summary>
        public static string Key(Cup cup) => cup == Cup.State ? "state" : cup == Cup.Continental ? "continental" : "national";

        /// <summary>The one word of the tab.</summary>
        public static string Short(Cup cup) => cup == Cup.State ? "Estadual" : cup == Cup.Continental ? "Condor" : "Copa";

        public static string Icon(Cup cup) =>
            cup == Cup.State ? "cup/icon-state" : cup == Cup.Continental ? "continent/icon" : "cup/icon-cup";

        public static string Stage(Cup cup) =>
            cup == Cup.State ? "ceremony/stage-state" : cup == Cup.Continental ? "ceremony/stage-continent" : "ceremony/stage-cup";

        public static string Lift(Cup cup) =>
            cup == Cup.State ? "ceremony/lift-state" : cup == Cup.Continental ? "ceremony/lift-continent" : "ceremony/lift-cup";

        /// <summary>What the captain does with it, after the club's name.</summary>
        public static string Raises(Cup cup) =>
            cup == Cup.State ? "ergue a jarra!" : cup == Cup.Continental ? "ergue o Condor!" : "ergue a copa!";

        /// <summary>
        /// When the phase of a tie was drawn: the day the one before it was played; the groups of the continent at the
        /// start of the year, and the first phase of a knockout soon after.
        /// </summary>
        public static int DrawnOn(CupState cup, Fixture tie)
        {
            if (UaiFoot.Core.Career.IsGroupPhase(cup.Cup, tie.Round))
                return 0;
            int date = 1;
            foreach (Fixture f in cup.Ties)
            {
                if (f.Played && f.Round < tie.Round)
                    date = Math.Max(date, f.Date);
            }
            return date;
        }

        /// <summary>
        /// The tie of the draw still to be watched: the user's next one in the cup drawn last. Null when that was the
        /// state's, which comes ready, or there is none.
        /// </summary>
        public static Fixture Drawn(Career career)
        {
            Fixture last = null;
            int when = -1;
            foreach (Cup kind in new[] { Cup.National, Cup.Continental, Cup.State })
            {
                Fixture tie = career.UserTie(kind);
                if (tie == null || tie.Played)
                    continue;
                int date = DrawnOn(career.FindCup(kind), tie);
                if (date > when)
                {
                    last = tie;
                    when = date;
                }
            }
            return last == null || last.Cup == Cup.State ? null : last;
        }

        public static string GroupName(int group) => "Grupo " + (char)('A' + group);

        /// <summary>The phase in one word where it has one: "Oitavas", "Quartas", "1ª fase".</summary>
        public static string Phase(Cup cup, int phase)
        {
            if (UaiFoot.Core.Career.IsGroupPhase(cup, phase))
                return "Grupo, " + phase + "ª rodada";
            if (cup == Cup.Continental)
                return phase == ContinentalRules.Phases ? "Final" : "Semifinal";
            string name = UaiFoot.Core.Career.PhaseName(cup, phase);
            int of = name.IndexOf(" de final", StringComparison.Ordinal);
            return of < 0 ? name : name.Substring(0, of);
        }

        /// <summary>"Copa Nacional · Oitavas".</summary>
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
