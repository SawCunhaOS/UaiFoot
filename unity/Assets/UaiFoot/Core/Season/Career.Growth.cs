// The years on the players (docs/design/market.md). T017-P3 fills it; until then nobody changes.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public enum GrowthHint { Growing, Peak, Falling }

    public enum YearChangeKind { Grew, Fell, Retired, Arrived, Left }

    public sealed class YearChange
    {
        public int PlayerId, Before, After;
        public string Name;
        public YearChangeKind Kind;
    }

    public sealed partial class Career
    {
        /// <summary>The user's club, after StartNextSeason, until the first match; not saved.</summary>
        public IReadOnlyList<YearChange> YearChanges { get; private set; } = Array.Empty<YearChange>();

        public GrowthHint HintOf(int playerId) => GrowthHint.Peak;

        internal void StartContracts()
        {
        }

        internal void TurnYear()
        {
        }
    }
}
