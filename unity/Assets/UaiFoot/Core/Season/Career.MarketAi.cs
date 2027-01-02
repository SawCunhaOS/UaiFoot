// The other clubs in the market (docs/design/market.md): they buy what is missing and never for what they cannot pay.
// The user's players are only reached by an offer (Career.Market.cs).
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        /// <summary>AdvanceDay, after the training and before the inbox.</summary>
        internal void RunMarketDay()
        {
            UserMarketDay();
            if (!Dealing || !Window.Open)
            {
                return;
            }
            var clubs = new List<int>();
            foreach (ClubState club in State.Clubs)
            {
                if (club.Id != State.ClubId && LevelOf(club.Id) != 0)
                {
                    clubs.Add(club.Id);
                }
            }
            clubs.Sort();
            foreach (int clubId in clubs)
            {
                MarketDayOf(clubId);
            }
        }

        private const uint ClubDraw = 6;
        private const int SearchAgainDays = 3;

        // goalkeeper, defence, midfield, attack: the order of PositionNeeds
        private int GroupOf(int playerId)
        {
            switch (Data.GetPlayer(playerId).NaturalPosition)
            {
                case Core.Position.Gol: return 0;
                case Core.Position.Zag:
                case Core.Position.Ld:
                case Core.Position.Le:
                case Core.Position.Ala: return 1;
                case Core.Position.Vol:
                case Core.Position.Mc:
                case Core.Position.Mei: return 2;
                default: return 3;
            }
        }

        private int[] CountByGroup(IReadOnlyList<int> squad)
        {
            var count = new int[Market.PositionNeeds.Length];
            foreach (int id in squad)
            {
                count[GroupOf(id)]++;
            }
            return count;
        }

        // one step a day: what is missing, else now and then somebody of their standard; too many, one leaves
        private void MarketDayOf(int clubId)
        {
            ClubState club = Club(clubId);
            IReadOnlyList<int> squad = Squad(clubId);
            if (squad.Count > Market.AiSellAbove)
            {
                LetOneGo(clubId);
                return;
            }
            int[] count = CountByGroup(squad);
            int missing = -1;
            for (int g = 0; g < count.Length && missing < 0; g++)
            {
                missing = count[g] < Market.PositionNeeds[g] ? g : -1;
            }
            bool needs = missing >= 0 || squad.Count < Market.AiBuyBelow;
            ChaCha8Rng rng = MarketRng(ClubDraw, (uint)clubId);
            if (needs ? club.NextSearch > State.Date : (int)rng.Below(100) >= Market.AiSearchPercent)
            {
                return;
            }
            if (!Buy(clubId, missing, needs, rng) && needs)
            {
                club.NextSearch = State.Date + SearchAgainDays;
            }
        }

        private bool Buy(int clubId, int group, bool needs, ChaCha8Rng rng)
        {
            ClubState club = Club(clubId);
            int level = LevelOf(clubId), standard = Strength(clubId), bill = WageBill(clubId);
            int most = standard + Market.AiStrengthSpread;
            // a hole takes anybody; a reinforcement has to be of their standard
            int least = needs ? 0 : standard - Market.AiStrengthSpread;
            // a hole may stretch the wages to what the board accepts, a whim only to what comes in
            int room = (needs ? MaxWageBill(clubId) : ExpectedIncome(clubId) * Market.AiWagePercent / 100) - bill;
            var wanted = new List<(int Id, int Strength, int Value)>();
            foreach (PlayerState p in State.Players)
            {
                bool free = p.ClubId < 0;
                if (p.ClubId == clubId || p.ClubId == State.ClubId || (!free && (p.OwnerId != p.ClubId || LevelOf(p.ClubId) == 0))
                    || p.Joined >= YearStart || (group >= 0 && GroupOf(p.Id) != group))
                {
                    continue;
                }
                int strength = StrengthOf(p.Id);
                if (strength >= least && strength <= most)
                {
                    wanted.Add((p.Id, strength, free ? 0 : ValueOf(p)));
                }
            }
            wanted.Sort((a, b) =>
                a.Strength != b.Strength ? b.Strength.CompareTo(a.Strength)
                : a.Value != b.Value ? a.Value.CompareTo(b.Value)
                : a.Id.CompareTo(b.Id));
            foreach ((int Id, int Strength, int Value) target in wanted)
            {
                PlayerState p = FindPlayer(target.Id);
                int wage = MarketMath.Wage(Market, target.Strength, level);
                if (wage > room || !CanMove(p.Id, clubId).Ok)
                {
                    continue;
                }
                int price = AskingFor(p, false);
                PlayerView view = ViewOf(p.Id, clubId);
                if (!MarketMath.Answer(Market, view, WageOffer.Fair).Yes)
                {
                    if (!MarketMath.Answer(Market, view, WageOffer.Raise).Yes)
                    {
                        continue;
                    }
                    wage = (wage * (100 + Market.RaisePercent) + 50) / 100;
                    if (wage > room)
                    {
                        continue;
                    }
                }
                // three rounds of the new wage bill stay in the drawer; who is free costs nothing to fill a hole
                if ((price > 0 || !needs) && club.Cash - price < Market.AiCashRounds * (bill + wage))
                {
                    continue;
                }
                int from = p.ClubId;
                Spend(clubId, price);
                if (from >= 0)
                {
                    Spend(from, -price);
                }
                Move(p.Id, clubId, from < 0 ? DealKind.Free : DealKind.Transfer, price);
                p.Wage = wage;
                p.ContractYear = State.Year + 1 + (int)rng.Below((uint)Market.RaiseYears);
                return true;
            }
            return false;
        }

        // the weakest whose leaving opens no hole
        private void LetOneGo(int clubId)
        {
            int[] count = CountByGroup(Squad(clubId));
            int worst = -1;
            foreach (int id in Squad(clubId))
            {
                PlayerState p = FindPlayer(id);
                if (p.OwnerId == clubId && count[GroupOf(id)] > Market.PositionNeeds[GroupOf(id)]
                    && (worst < 0 || StrengthOf(id) < StrengthOf(worst)) && CanMove(id, -1).Ok)
                {
                    worst = id;
                }
            }
            if (worst >= 0)
            {
                Move(worst, -1, DealKind.Release, 0);
            }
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
    }
}
