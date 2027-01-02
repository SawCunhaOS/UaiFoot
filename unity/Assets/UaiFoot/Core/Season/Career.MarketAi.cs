// The other clubs in the market (docs/design/market.md). T018-P2 fills the trading; until then they only fill holes.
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

        /// <summary>Below 18 or 2 goalkeepers: free agents sign at once; above 30, the weakest leave.</summary>
        internal void RescueSquads()
        {
            if (Market == null)
            {
                return;
            }
            foreach (ClubState club in State.Clubs)
            {
                while (Keepers(Squad(club.Id)) < Market.KeeperMin)
                {
                    Sign(club.Id, true);
                }
                while (Squad(club.Id).Count < Market.SquadMin)
                {
                    Sign(club.Id, false);
                }
                while (Squad(club.Id).Count > Market.SquadMax)
                {
                    int worst = -1;
                    foreach (int id in Squad(club.Id))
                    {
                        if (!IsKeeper(id) && (worst < 0 || StrengthOf(id) < StrengthOf(worst)))
                        {
                            worst = id;
                        }
                    }
                    Relocate(FindPlayer(worst), -1, DealKind.Release);
                }
            }
        }

        // the strongest free agent of the kind, else somebody from the clubs outside the divisions
        private void Sign(int clubId, bool keeper)
        {
            int best = -1;
            foreach (int id in FreeAgents)
            {
                if (IsKeeper(id) == keeper && (best < 0 || StrengthOf(id) > StrengthOf(best)))
                {
                    best = id;
                }
            }
            PlayerState player = best >= 0 ? FindPlayer(best) : FromTheReserve(keeper);
            Relocate(player, clubId, DealKind.Free);
            player.ContractYear = State.Year;
            player.Wage = WageToday(player);
        }

        private PlayerState FromTheReserve(bool keeper)
        {
            foreach (int club in State.Pool)
            {
                foreach (int id in Content.Squad(club))
                {
                    if (IsKeeper(id) == keeper && FindPlayer(id) == null)
                    {
                        var player = new PlayerState
                        {
                            Id = id, Condition = Tuning.StartCondition, Morale = Tuning.MoraleStart, Talent = Market.TalentOver[1],
                        };
                        var people = new List<PlayerState>(State.Players) { player };
                        people.Sort((a, b) => a.Id.CompareTo(b.Id));
                        State.Players = people.ToArray();
                        ForgetSquads();
                        return player;
                    }
                }
            }
            throw new InvalidOperationException("Nobody left to sign.");
        }

        /// <summary>Three rounds in the red: the best offers for the user's players.</summary>
        internal IReadOnlyList<Bid> RescueBids(int count) => Array.Empty<Bid>();
    }
}
