// The years on the players (docs/design/market.md): contracts, growth, retirement and the youngster who takes over
// the file of who left (docs/technical/market.md). Without market.json nobody changes.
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
        private const int MarketTag = 43;
        private const uint ContractDraw = 1;
        private const uint YearDraw = 2;
        private const uint NewcomerDraw = 3;
        private const int GrowthLimit = 40;
        private const int AiKeepsAtLeast = 20;
        private const int NameTries = 50;

        // what the private copy of the data already has applied
        private readonly Dictionary<int, (int Growth, int Generation)> _grown = new Dictionary<int, (int, int)>();

        /// <summary>The user's club, after StartNextSeason, until the first match; not saved.</summary>
        public IReadOnlyList<YearChange> YearChanges { get; private set; } = Array.Empty<YearChange>();

        public GrowthHint HintOf(int playerId)
        {
            PlayerState p = FindPlayer(playerId);
            int age = Age(playerId) - (Market != null && IsKeeper(playerId) ? Market.KeeperAgeShift : 0);
            return age >= 32 ? GrowthHint.Falling
                : age <= 23 && p != null && p.Growth < p.Talent ? GrowthHint.Growing
                : GrowthHint.Peak;
        }

        /// <summary>Contract, wage and talent for who has none yet: a new career and a club that comes up.</summary>
        internal void StartContracts()
        {
            if (Market == null)
            {
                return;
            }
            foreach (PlayerState p in State.Players)
            {
                if (p.ContractYear != 0 || p.ClubId < 0)
                {
                    continue;
                }
                ChaCha8Rng rng = MarketRng(ContractDraw, (uint)p.Id);
                int roll = (int)rng.Below(100), years = 0;
                while (years < Market.ContractYearsChance.Length - 1 && roll >= Market.ContractYearsChance[years])
                {
                    roll -= Market.ContractYearsChance[years++];
                }
                p.ContractYear = State.Year + years;
                p.Talent = p.Growth + rng.RangeInclusive(Market.TalentOver[0], Market.TalentOver[1]);
                p.Wage = WageToday(p);
            }
        }

        private ChaCha8Rng MarketRng(uint purpose, uint id) =>
            SeedTree.Stream(State.Seed, MarketTag, purpose, State.Date, id, null);

        private int WageToday(PlayerState p) => MarketMath.Wage(Market, StrengthOf(p.Id), Math.Max(1, LevelOf(p.ClubId)));

        /// <summary>Loans back, contracts over, a year on everybody, retirement and newcomers; before the divisions change.</summary>
        internal void TurnYear()
        {
            var changes = new List<YearChange>();
            YearChanges = changes;
            if (Market == null)
            {
                return;
            }
            var before = new SortedDictionary<int, int>();
            foreach (PlayerState p in State.Players)
            {
                if (p.ClubId == State.ClubId)
                {
                    before.Add(p.Id, StrengthOf(p.Id));
                }
            }
            CompleteAgreedSales();
            State.Bids.Clear();
            State.Doors.Clear();
            State.Listings.Clear();
            State.Deals.Clear();
            EndLoans();
            EndContracts(changes);
            foreach (PlayerState p in State.Players)
            {
                Grow(p);
            }
            GrowHouse();
            SyncData();
            foreach (PlayerState p in State.Players)
            {
                Retire(p, before.ContainsKey(p.Id) && p.ClubId == State.ClubId, changes);
            }
            SyncData();
            ForgetSquads();
            foreach (KeyValuePair<int, int> mine in before)
            {
                PlayerState p = FindPlayer(mine.Key);
                int after = StrengthOf(mine.Key);
                if (p.ClubId == State.ClubId && !changes.Exists(c => c.PlayerId == mine.Key) && after != mine.Value)
                {
                    changes.Add(new YearChange
                    {
                        PlayerId = mine.Key,
                        Before = mine.Value,
                        After = after,
                        Name = NameOf(mine.Key),
                        Kind = after > mine.Value ? YearChangeKind.Grew : YearChangeKind.Fell,
                    });
                }
            }
        }

        private void EndLoans()
        {
            foreach (PlayerState p in State.Players)
            {
                if (p.ClubId < 0 || p.OwnerId == p.ClubId)
                {
                    continue;
                }
                // an owner that left the divisions leaves him free
                Relocate(p, LevelOf(p.OwnerId) == 0 ? -1 : p.OwnerId, DealKind.LoanEnd);
            }
        }

        // the user loses who was not renewed; the others let their weakest go and renew the rest
        private void EndContracts(List<YearChange> changes)
        {
            var clubIds = new List<int>();
            foreach (ClubState club in State.Clubs)
            {
                clubIds.Add(club.Id);
            }
            foreach (int clubId in clubIds)
            {
                var over = new List<PlayerState>();
                foreach (int id in Squad(clubId))
                {
                    PlayerState p = FindPlayer(id);
                    if (p.ContractYear <= State.Year)
                    {
                        over.Add(p);
                    }
                }
                // weakest first: the strongest are the ones the safety net keeps
                over.Sort((a, b) =>
                {
                    int difference = StrengthOf(a.Id).CompareTo(StrengthOf(b.Id));
                    return difference != 0 ? difference : a.Id.CompareTo(b.Id);
                });
                bool mine = clubId == State.ClubId;
                int released = 0;
                foreach (PlayerState p in over)
                {
                    bool goes = (mine || (released == 0 && Squad(clubId).Count > AiKeepsAtLeast)) && CanMove(p.Id, -1).Ok;
                    if (goes)
                    {
                        released++;
                        if (mine)
                        {
                            changes.Add(new YearChange
                            {
                                PlayerId = p.Id, Before = StrengthOf(p.Id), Name = NameOf(p.Id), Kind = YearChangeKind.Left,
                            });
                        }
                        Relocate(p, -1, DealKind.ContractEnd);
                    }
                    else
                    {
                        // one year for the user's safety net, one to three for the others
                        p.ContractYear = State.Year + 1 + (mine ? 0 : (int)MarketRng(ContractDraw, (uint)p.Id).Below(3));
                        p.Wage = WageToday(p);
                    }
                }
            }
        }

        private void Grow(PlayerState p)
        {
            int age = Age(p.Id), row = 0;
            int counted = IsKeeper(p.Id) && age >= 30 ? age - Market.KeeperAgeShift : age;
            while (row < Market.GrowthAgeUpTo.Length - 1 && counted > Market.GrowthAgeUpTo[row])
            {
                row++;
            }
            int change = MarketRng(YearDraw, (uint)p.Id).RangeInclusive(Market.GrowthMin[row], Market.GrowthMax[row]);
            if (p.Apps >= Market.GamesForBonus)
            {
                change++;
                // ratings are kept in half stars, so the mean in points of 10 is the mean of them
                change += p.RatingSum >= Market.RatingForBonus * p.RatingCount ? 1 : 0;
            }
            else if (age <= Market.YoungUpTo && p.Apps < Market.YoungFewGames)
            {
                change--;
            }
            int growth = p.Growth + change;
            if (change > 0)
            {
                growth = Math.Max(p.Growth, Math.Min(growth, p.Talent));
            }
            p.Growth = Math.Max(-GrowthLimit, Math.Min(GrowthLimit, growth));
        }

        private void Retire(PlayerState p, bool mine, List<YearChange> changes)
        {
            int age = Age(p.Id) - (IsKeeper(p.Id) ? Market.KeeperRetireShift : 0);
            if (age < Market.RetireFromAge)
            {
                return;
            }
            int row = Math.Min(age - Market.RetireFromAge, Market.RetirePercent.Length - 1);
            if ((int)MarketRng(YearDraw, (uint)p.Id ^ 0x80000000u).Below(100) >= Market.RetirePercent[row])
            {
                return;
            }
            NoteRetired(p);
            int last = StrengthOf(p.Id);
            if (mine)
            {
                changes.Add(new YearChange { PlayerId = p.Id, Before = last, Name = NameOf(p.Id), Kind = YearChangeKind.Retired });
            }
            State.Deals.Add(new Deal { Date = State.Date, PlayerId = p.Id, From = p.ClubId, To = -1, Kind = DealKind.Retired });

            // the file goes on with a youngster
            ChaCha8Rng rng = MarketRng(NewcomerDraw, (uint)p.Id);
            int target = last - rng.RangeInclusive(Market.NewcomerBelow[0], Market.NewcomerBelow[1]);
            p.BornYear = State.Year + 1 - rng.RangeInclusive(Market.NewcomerAge[0], Market.NewcomerAge[1]);
            p.Generation++;
            p.Growth = Math.Max(-GrowthLimit, Math.Min(GrowthLimit, target - Content.Base.GetPlayer(p.Id).Strength));
            p.Talent = Math.Min(GrowthLimit, p.Growth + rng.RangeInclusive(Market.NewcomerTalent[0], Market.NewcomerTalent[1]));
            p.Name = NewName(rng);
            p.Homegrown = p.Debuted = false;
            p.Apps = p.RatingSum = p.RatingCount = 0;
            p.InjuredUntil = p.Suspended = p.Yellows = 0;
            if (p.ClubId >= 0)
            {
                Grown(p);
                p.ContractYear = State.Year + Market.RaiseYears;
                p.Wage = WageToday(p);
                if (mine)
                {
                    changes.Add(new YearChange { PlayerId = p.Id, After = StrengthOf(p.Id), Name = p.Name, Kind = YearChangeKind.Arrived });
                }
            }
        }

        // the first name of one player of the data and the surname of another: the same invented style, no new list
        private string NewName(ChaCha8Rng rng)
        {
            var used = new HashSet<string>();
            // a borrowed file has a foreign name: not a part of a new one
            var local = new List<int>(State.Players.Length);
            foreach (PlayerState p in State.Players)
            {
                used.Add(NameOf(p.Id));
                if (!Borrowable.Contains(p.Id))
                {
                    local.Add(p.Id);
                }
            }
            string name = null;
            for (int i = 0; i < NameTries && (name == null || used.Contains(name)); i++)
            {
                string first = Content.Base.GetPlayer(local[(int)rng.Below((uint)local.Count)]).Name;
                string last = Content.Base.GetPlayer(local[(int)rng.Below((uint)local.Count)]).Name;
                name = first.Split(' ')[0] + " " + last.Substring(last.LastIndexOf(' ') + 1);
            }
            return name;
        }

        /// <summary>Writes growth and new name in the private copy; the data of the content never changes.</summary>
        private void Grown(PlayerState state)
        {
            _grown.TryGetValue(state.Id, out (int Growth, int Generation) applied);
            if (applied == (state.Growth, state.Generation))
            {
                return;
            }
            Player origin = Content.Base.GetPlayer(state.Id), player = Data.GetPlayer(state.Id);
            var attributes = new int[origin.Attributes.Length];
            for (int i = 0; i < attributes.Length; i++)
            {
                attributes[i] = Math.Max(1, Math.Min(99, origin.Attributes[i] + state.Growth));
            }
            player.Attributes = attributes;
            player.Strength = Math.Min(100, (Positions.Strength(player, player.NaturalPosition, Data.PlayerRules) + 50) / 100);
            player.Name = state.Name ?? origin.Name;
            _grown[state.Id] = (state.Growth, state.Generation);
        }
    }
}
