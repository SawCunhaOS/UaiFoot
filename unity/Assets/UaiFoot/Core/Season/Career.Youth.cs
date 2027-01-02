// The youth house of the user's club (docs/design/club.md): one trial a year, a house of up to six and promotion. A
// kid borrows the file of a player of a far league (docs/technical/club.md), so no new id is ever made up.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const uint TrialDraw = 3;
        private const uint HouseDraw = 4;

        // never the countries of the continental cup: the same id in two sides of a match would break it
        private static readonly string[] FarLeagues =
            { "coreal", "franconia", "germania", "iberia", "japonia", "lusitana", "marroca", "senegala", "zelandia" };

        private HashSet<int> _borrowable;

        /// <summary>Ids a kid may borrow.</summary>
        internal HashSet<int> Borrowable
        {
            get
            {
                if (_borrowable == null)
                {
                    _borrowable = new HashSet<int>();
                    foreach (Club club in Content.Base.Clubs)
                    {
                        if (!Array.Exists(FarLeagues, c => club.Slug.StartsWith("ext-" + c + "-", StringComparison.Ordinal)))
                        {
                            continue;
                        }
                        foreach (Starter s in club.DefaultLineup.Starters)
                        {
                            _borrowable.Add(s.PlayerId);
                        }
                        _borrowable.UnionWith(club.DefaultLineup.Bench);
                    }
                }
                return _borrowable;
            }
        }

        /// <summary>Who came this year; empty out of the week or once done.</summary>
        public IReadOnlyList<Youngster> Trial => State.Candidates;

        /// <summary>
        /// Ids: at most two of the trial stay, and with the house full somebody of it leaves. Who is not kept goes home.
        /// </summary>
        public void CloseTrial(IReadOnlyList<int> keep, IReadOnlyList<int> release)
        {
            if (ClubData == null || State.Candidates.Count == 0)
            {
                throw new InvalidOperationException("No trial to close.");
            }
            var kept = State.Candidates.FindAll(k => Holds(keep, k.PlayerId));
            var leaving = State.House.FindAll(k => Holds(release, k.PlayerId));
            if (kept.Count != (keep?.Count ?? 0) || leaving.Count != (release?.Count ?? 0))
            {
                throw new ArgumentException("Not a kid of the trial or of the house.");
            }
            if (kept.Count > ClubData.TrialPicks || State.House.Count - leaving.Count + kept.Count > ClubData.HouseMax)
            {
                throw new InvalidOperationException("Too many kids.");
            }
            State.House.RemoveAll(leaving.Contains);
            State.House.AddRange(kept);
            EndTrial();
        }

        private static bool Holds(IReadOnlyList<int> ids, int id)
        {
            for (int i = 0; i < (ids?.Count ?? 0); i++)
            {
                if (ids[i] == id)
                {
                    return true;
                }
            }
            return false;
        }

        private void EndTrial()
        {
            State.Candidates.Clear();
            State.TrialYear = State.Year;
        }

        /// <summary>At the close of a league round: the trial opens after one and ends with the next.</summary>
        internal void TickTrial(int round)
        {
            if (ClubData == null || LevelOf(State.ClubId) == 0)
            {
                return;
            }
            if (State.Candidates.Count > 0)
            {
                EndTrial();
            }
            else if (round == ClubData.TrialAfterRound && State.TrialYear != State.Year)
            {
                DrawTrial();
            }
        }

        /// <summary>The same for the same year, club and squad; kept in the state, so a week of deals changes nobody.</summary>
        internal void DrawTrial()
        {
            ChaCha8Rng rng = SeedTree.Stream(State.Seed, ClubTag, TrialDraw, Schedule.Day(State.Year, 1, 1), (uint)State.ClubId, null);
            int academy = UserLevel(Work.Academy), club = Strength(State.ClubId);
            var taken = new HashSet<int>();
            var names = new HashSet<string>();
            var positions = new int[Enum.GetValues(typeof(Position)).Length];
            foreach (PlayerState p in State.Players)
            {
                taken.Add(p.Id);
                names.Add(NameOf(p.Id));
                if (p.ClubId == State.ClubId)
                {
                    positions[(int)Data.GetPlayer(p.Id).NaturalPosition]++;
                }
            }
            foreach (Youngster kid in State.House)
            {
                taken.Add(kid.PlayerId);
                names.Add(kid.Name);
                positions[(int)Content.Base.GetPlayer(kid.PlayerId).NaturalPosition]++;
            }
            var free = new List<int>(Borrowable);
            free.RemoveAll(taken.Contains);
            free.Sort();

            State.Candidates.Clear();
            int count = ClubData.TrialKids + academy;
            for (int i = 0; i < count && free.Count > 0; i++)
            {
                int wanted = club - rng.RangeInclusive(ClubData.KidBelow[0], ClubData.KidBelow[1]);
                Position position = NeededPosition(rng, positions, free);
                List<int> fit = free.FindAll(id =>
                {
                    Player origin = Content.Base.GetPlayer(id);
                    return origin.NaturalPosition == position && Math.Abs(wanted - origin.Strength) <= GrowthLimit;
                });
                if (fit.Count == 0)
                {
                    fit = free;
                }
                int pick = fit[rng.RangeInclusive(0, fit.Count - 1)];
                free.Remove(pick);
                positions[(int)Content.Base.GetPlayer(pick).NaturalPosition]++;

                int growth = Math.Max(-GrowthLimit, Math.Min(GrowthLimit, wanted - Content.Base.GetPlayer(pick).Strength));
                int room = rng.RangeInclusive(ClubData.KidTalent[0], ClubData.KidTalent[1]);
                // what Tião says is the third of the range the room falls in, right most of the time
                int hint = (room - ClubData.KidTalent[0]) * 3 / (ClubData.KidTalent[1] - ClubData.KidTalent[0] + 1);
                if (rng.RangeInclusive(0, 99) >= ClubData.HintRightPercent)
                {
                    hint = (hint + rng.RangeInclusive(1, 2)) % 3;
                }
                int born = State.Year - rng.RangeInclusive(ClubData.KidAge[0], ClubData.KidAge[1]);
                string name = NewName(rng);
                for (int tries = 0; tries < NameTries && !names.Add(name); tries++)
                {
                    name = NewName(rng);
                }
                State.Candidates.Add(new Youngster
                {
                    PlayerId = pick, Growth = growth, Talent = Math.Min(GrowthLimit, growth + room + academy),
                    BornYear = born, Hint = hint, Name = name,
                });
            }
        }

        // the fewer the club has of a position, the more likely
        private Position NeededPosition(ChaCha8Rng rng, int[] have, List<int> free)
        {
            var weights = new int[have.Length];
            foreach (int id in free)
            {
                int position = (int)Content.Base.GetPlayer(id).NaturalPosition;
                weights[position] = 12 / (1 + have[position]) + 1;
            }
            int total = 0;
            foreach (int weight in weights)
            {
                total += weight;
            }
            int roll = rng.RangeInclusive(0, total - 1), at = 0;
            while (roll >= weights[at])
            {
                roll -= weights[at++];
            }
            return (Position)at;
        }

        public int StrengthOfKid(Youngster kid)
        {
            Player origin = Content.Base.GetPlayer(kid.PlayerId);
            var attributes = new int[origin.Attributes.Length];
            for (int i = 0; i < attributes.Length; i++)
            {
                attributes[i] = Math.Max(1, Math.Min(99, origin.Attributes[i] + kid.Growth));
            }
            var grown = new Player
            {
                NaturalPosition = origin.NaturalPosition, Familiarity = origin.Familiarity, Attributes = attributes,
            };
            return Math.Min(100, (Positions.Strength(grown, grown.NaturalPosition, Data.PlayerRules) + 50) / 100);
        }

        /// <summary>To the professional squad, at any time.</summary>
        public MarketResult Promote(int playerId)
        {
            Youngster kid = State.House.Find(k => k.PlayerId == playerId);
            if (ClubData == null || kid == null || LevelOf(State.ClubId) == 0)
            {
                return MarketResult.No("Ele não está na base.");
            }
            int max = Market.SquadMax;
            if (Squad(State.ClubId).Count >= max)
            {
                return MarketResult.No("O elenco já tem " + max + ". Alguém precisa sair antes.");
            }
            var player = new PlayerState
            {
                Id = kid.PlayerId, Condition = Tuning.StartCondition, Morale = Tuning.MoraleStart, Generation = 1,
                Name = kid.Name, BornYear = kid.BornYear, Growth = kid.Growth, Talent = kid.Talent, Homegrown = true,
            };
            var players = new List<PlayerState>(State.Players) { player };
            players.Sort((a, b) => a.Id.CompareTo(b.Id));
            State.Players = players.ToArray();
            State.House.Remove(kid);
            ForgetSquads();
            Move(player.Id, State.ClubId, DealKind.Newcomer, 0);
            player.Wage = ClubData.KidWage;
            player.ContractYear = State.Year + ClubData.KidYears - 1;
            SyncData();
            return MarketResult.Yes(kid.Name + " subiu para o profissional.");
        }

        /// <summary>In TurnYear, before the year changes: the kids grow, and who turns 19 without going up leaves.</summary>
        internal void GrowHouse()
        {
            if (ClubData == null)
            {
                return;
            }
            int academy = UserLevel(Work.Academy);
            State.House.RemoveAll(kid => State.Year + 1 - kid.BornYear >= ClubData.LeaveAge);
            foreach (Youngster kid in State.House)
            {
                int age = State.Year - kid.BornYear, row = 0;
                while (row < Market.GrowthAgeUpTo.Length - 1 && age > Market.GrowthAgeUpTo[row])
                {
                    row++;
                }
                int change = ClubRng(HouseDraw, (uint)kid.PlayerId)
                    .RangeInclusive(Market.GrowthMin[row], Market.GrowthMax[row]) + academy + kid.Bonus;
                int growth = kid.Growth + change;
                if (change > 0)
                {
                    growth = Math.Max(kid.Growth, Math.Min(growth, kid.Talent));
                }
                kid.Growth = Math.Max(-GrowthLimit, Math.Min(GrowthLimit, growth));
                kid.Bonus = 0;
            }
        }

        private ChaCha8Rng ClubRng(uint purpose, uint id) =>
            SeedTree.Stream(State.Seed, ClubTag, purpose, State.Date, id, null);

        /// <summary>Homegrown on the pitch for the first time, in an official match of the user; -1 = nobody.</summary>
        internal int DebutIn(FriendlyMatch match)
        {
            int first = -1;
            if (ClubData == null)
            {
                return first;
            }
            foreach (int id in Squad(State.ClubId))
            {
                PlayerState p = Player(id);
                if (p.Homegrown && !p.Debuted && match.Live.State.Performances.ContainsKey(id))
                {
                    p.Debuted = true;
                    Remember(MemoryKind.YouthDebut, playerId: id);
                    first = first < 0 ? id : first;
                }
            }
            return first;
        }
    }
}
