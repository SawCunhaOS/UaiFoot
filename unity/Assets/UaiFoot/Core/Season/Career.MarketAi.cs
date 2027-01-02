// The other clubs in the market (docs/design/market.md). T018-P2 fills it; until then they do not trade.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        /// <summary>AdvanceDay, after the training and before the inbox.</summary>
        internal void RunMarketDay()
        {
        }

        /// <summary>Below 18 or 2 goalkeepers: free agents sign at once.</summary>
        internal void RescueSquads()
        {
        }

        /// <summary>Three rounds in the red: the best offers for the user's players.</summary>
        internal IReadOnlyList<Bid> RescueBids(int count) => Array.Empty<Bid>();
    }
}
