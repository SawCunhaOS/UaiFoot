// The cash of the clubs (docs/design/market.md), in thousands of reais. Without market.json nothing comes in or goes out.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const int UsualCrowd = 50;

        private MarketRules Market => State.MarketOn ? Content.Market : null;

        /// <summary>The user's club.</summary>
        public int Cash => Club(State.ClubId)?.Cash ?? 0;

        /// <summary>Per round; a loan is split between the two clubs.</summary>
        public int WageBill(int clubId)
        {
            int sum = 0;
            foreach (PlayerState p in State.Players)
            {
                if (p.ClubId == clubId)
                {
                    sum = checked(sum + (p.OwnerId == clubId ? p.Wage : p.Wage - p.Wage / 2));
                }
                else if (p.OwnerId == clubId && p.ClubId >= 0)
                {
                    sum = checked(sum + p.Wage / 2);
                }
            }
            return sum;
        }

        /// <summary>What the board accepts: a share of what comes in per round.</summary>
        public int MaxWageBill(int clubId) => Market == null ? 0 : ExpectedIncome(clubId) * Market.MaxWagePercent / 100;

        /// <summary>Per round: television, a home match every other one and the usual share of wins.</summary>
        public int ExpectedIncome(int clubId)
        {
            int level = LevelOf(clubId);
            return Market == null || level == 0 ? 0
                : Market.Tv[level - 1] + Gate(clubId, level, UsualCrowd) / 2
                    + Market.WinBonus[level - 1] * Market.ExpectedWinPercent / 100;
        }

        // the crowd moves the takings between the two ends of GateCrowdPercent
        private int Gate(int clubId, int level, int crowd)
        {
            int full = Market.GateBase + Market.GatePerStrength * Math.Max(0, Strength(clubId) - Market.GateFromStrength);
            int low = Market.GateCrowdPercent[0], high = Market.GateCrowdPercent[1];
            return full * Market.GateLevelPercent[level - 1] / 100 * (low * 100 + (high - low) * crowd) / 10000;
        }

        /// <summary>Television, takings, prize for a win and wages of every club, by id.</summary>
        internal void PayRound(IReadOnlyList<Fixture> played)
        {
            if (Market == null)
            {
                return;
            }
            var today = new SortedDictionary<int, Fixture>();
            foreach (Fixture f in played)
            {
                today[f.Home] = f;
                today[f.Away] = f;
            }
            foreach (KeyValuePair<int, Fixture> pair in today)
            {
                int clubId = pair.Key, level = pair.Value.Level;
                Fixture f = pair.Value;
                bool home = f.Home == clubId;
                bool won = home ? f.HomeGoals > f.AwayGoals : f.AwayGoals > f.HomeGoals;
                var line = new MoneyLine
                {
                    Tv = Market.Tv[level - 1],
                    Gate = home ? Gate(clubId, level, clubId == State.ClubId ? State.Crowd : UsualCrowd) * GatePercent(clubId) / 100 : 0,
                    WinBonus = won ? Market.WinBonus[level - 1] : 0,
                    Wages = WageBill(clubId),
                };
                ClubState club = Club(clubId);
                club.Cash = checked(club.Cash + line.Tv + line.Gate + line.WinBonus - line.Wages);
                if (clubId != State.ClubId)
                {
                    continue;
                }
                State.LastRound = line;
                if (club.Cash >= 0)
                {
                    State.RoundsInRed = 0;
                    continue;
                }
                State.Board = Bar(State.Board - Market.RedBoard);
                State.RoundsInRed++;
                if (State.RoundsInRed % Market.RedRounds == 0)
                {
                    RescueBids(Market.RescueOffers);
                }
            }
        }

        /// <summary>By the final position, in CloseSeason.</summary>
        internal void PayYearEnd()
        {
            if (Market == null)
            {
                return;
            }
            foreach (DivisionState division in State.Divisions)
            {
                foreach (TableRow row in Table(division.Level))
                {
                    Spend(row.ClubId, -(Market.PrizePerPlace * (division.ClubIds.Length - row.Position)
                        * Market.PrizeLevelPercent[division.Level - 1] / 100));
                }
            }
        }

        /// <summary>A negative amount is money received.</summary>
        internal void Spend(int clubId, int amount)
        {
            ClubState club = Club(clubId);
            if (club != null)
            {
                club.Cash = checked(club.Cash - amount);
            }
        }

        /// <summary>The wages inherited fit the limit, and some rounds of them are in the drawer.</summary>
        private void StartMoney(int clubId)
        {
            if (Market != null)
            {
                FitWages(clubId);
                Club(clubId).Cash = checked(Market.StartCashRounds * WageBill(clubId));
            }
        }

        // Scales the whole squad, so who earned more still does: the weakest of a division starts close to the
        // limit and the strongest with room to spare.
        private void FitWages(int clubId)
        {
            int level = LevelOf(clubId), bill = WageBill(clubId);
            if (level == 0 || bill == 0)
            {
                return;
            }
            int[] clubs = State.Divisions[level - 1].ClubIds;
            int stronger = 0;
            foreach (int other in clubs)
            {
                int difference = Strength(other) - Strength(clubId);
                stronger += difference > 0 || (difference == 0 && other < clubId) ? 1 : 0;
            }
            int low = Market.StartWagePercent[0], high = Market.StartWagePercent[1];
            int percent = low + (high - low) * stronger / Math.Max(1, clubs.Length - 1);
            int budget = MaxWageBill(clubId) * percent / 100, left = budget;
            var squad = new List<(PlayerState Player, int Lost)>();
            foreach (int id in Squad(clubId))
            {
                PlayerState p = FindPlayer(id);
                int scaled = checked(p.Wage * budget);
                p.Wage = Math.Max(1, scaled / bill);
                left -= p.Wage;
                squad.Add((p, scaled % bill));
            }
            // what the rounding down left over goes to who lost most by it
            squad.Sort((a, b) => a.Lost != b.Lost ? b.Lost.CompareTo(a.Lost) : a.Player.Id.CompareTo(b.Player.Id));
            for (int i = 0; i < squad.Count && left > 0; i++, left--)
            {
                squad[i].Player.Wage++;
            }
        }

        internal void StartMoney()
        {
            foreach (ClubState club in State.Clubs)
            {
                StartMoney(club.Id);
            }
        }

        private ClubState Club(int clubId) => Array.Find(State.Clubs, c => c.Id == clubId);
    }
}
