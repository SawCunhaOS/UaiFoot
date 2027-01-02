// The Taça do Condor (docs/technical/career.md). T028-P1: neutral answers, already called where they belong; P2
// fills them.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        /// <summary>4 ids; empty before the draw.</summary>
        public IReadOnlyList<int> Group(int group) => Array.Empty<int>();

        public IReadOnlyList<TableRow> GroupTable(int group) => Array.Empty<TableRow>();

        /// <summary>0..3; -1 = not in it.</summary>
        public int ContinentalGroupOf(int clubId) => -1;

        public bool IsForeign(int clubId) => false;

        /// <summary>"argental"; null at home.</summary>
        public string ForeignLeague(int clubId) => null;

        public static int PhaseCount(Cup cup) => cup == Cup.State ? 3 : cup == Cup.National ? 6 : ContinentalRules.Phases;

        /// <summary>The first three of the continental one.</summary>
        public static bool IsGroupPhase(Cup cup, int phase) => cup == Cup.Continental && phase >= 1 && phase <= 3;

        /// <summary>In StartNextSeason, with the old year still standing: who plays it next year.</summary>
        internal int[] ContinentalPlaces() => null;

        internal void BuildContinental()
        {
        }

        internal void CloseContinentalDay(IReadOnlyList<Fixture> today, RoundReport report)
        {
        }

        /// <summary>What a club from abroad plays with; never changes the data.</summary>
        internal int[] ForeignAttributes(int clubId, int[] origin) => origin;
    }
}
