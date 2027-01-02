// Who plays where (docs/technical/market.md). Career.Move is the only way to change clubs.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        // both rebuilt after a Move; Resume builds a new Career, so nothing stale is ever loaded
        private Dictionary<int, List<int>> _squadIndex;
        private readonly Dictionary<int, int> _strengths = new Dictionary<int, int>();
        private readonly Dictionary<int, HashSet<int>> _elevens = new Dictionary<int, HashSet<int>>();

        private Dictionary<int, List<int>> SquadIndex
        {
            get
            {
                if (_squadIndex == null)
                {
                    _squadIndex = new Dictionary<int, List<int>>();
                    // State.Players is by id, so every list comes out ascending
                    foreach (PlayerState p in State.Players)
                    {
                        if (!_squadIndex.TryGetValue(p.ClubId, out List<int> list))
                        {
                            _squadIndex.Add(p.ClubId, list = new List<int>());
                        }
                        list.Add(p.Id);
                    }
                }
                return _squadIndex;
            }
        }

        /// <summary>Ascending. A club out of the three divisions keeps the squad of the data.</summary>
        public IReadOnlyList<int> Squad(int clubId) =>
            SquadIndex.TryGetValue(clubId, out List<int> squad) && clubId >= 0 ? squad
            : Enrolled(clubId) ? (IReadOnlyList<int>)Array.Empty<int>() : Content.Squad(clubId);

        // a club of the divisions may have nobody left: its players of the data are somewhere else
        private bool Enrolled(int clubId) => State.Players != null && State.Clubs != null && Club(clubId) != null;

        public IReadOnlyList<int> FreeAgents =>
            SquadIndex.TryGetValue(-1, out List<int> free) ? free : (IReadOnlyList<int>)Array.Empty<int>();

        /// <summary>-1 for a free agent and for who is out of the career.</summary>
        public int ClubOf(int playerId) => FindPlayer(playerId)?.ClubId ?? -1;

        /// <summary>
        /// Of the squad of today. While it is the one of the data, the club's own number; else the mean of the best
        /// eleven of the usual formation, without condition.
        /// </summary>
        public int Strength(int clubId)
        {
            // a club outside the divisions has only what the data says
            if (LevelOf(clubId) == 0)
            {
                return Data.GetClub(clubId).Strength;
            }
            if (!_strengths.TryGetValue(clubId, out int strength))
            {
                _strengths.Add(clubId, strength = Measure(clubId));
            }
            return strength;
        }

        private int Measure(int clubId)
        {
            Club club = Data.GetClub(clubId);
            IReadOnlyList<int> squad = Squad(clubId);
            if (IsOrigin(clubId, squad))
            {
                return club.Strength;
            }
            LineupChoice best = BestLineup(clubId);
            int sum = 0;
            foreach (SlotChoice s in best.Starters)
            {
                sum += StrengthAt(s.PlayerId, SlotPosition(s.Row, s.Col));
            }
            return best.Starters.Length == 0 ? 0 : sum / best.Starters.Length;
        }

        private LineupChoice BestLineup(int clubId)
        {
            var players = new List<Player>();
            foreach (int id in Squad(clubId))
            {
                players.Add(Data.GetPlayer(id));
            }
            Formation formation = FindFormation(Data.GetClub(clubId).DefaultLineup.Formation) ?? Data.Tactics.Formations[0];
            return LineupBuilder.Build(Data, formation, Posture.Equilibrada, players, _ => 100, 0);
        }

        /// <summary>The ids of who the club would start with everybody fit.</summary>
        private HashSet<int> BestEleven(int clubId)
        {
            if (!_elevens.TryGetValue(clubId, out HashSet<int> eleven))
            {
                eleven = new HashSet<int>();
                foreach (SlotChoice s in BestLineup(clubId).Starters)
                {
                    eleven.Add(s.PlayerId);
                }
                _elevens.Add(clubId, eleven);
            }
            return eleven;
        }

        private bool IsOrigin(int clubId, IReadOnlyList<int> squad)
        {
            IReadOnlyList<int> origin = Content.Squad(clubId);
            if (origin.Count != squad.Count)
            {
                return false;
            }
            for (int i = 0; i < squad.Count; i++)
            {
                PlayerState p = FindPlayer(squad[i]);
                if (squad[i] != origin[i] || (p != null && (p.Growth != 0 || p.Generation != 0)))
                {
                    return false;
                }
            }
            return true;
        }

        /// <summary>In the natural position, 0..100.</summary>
        public int StrengthOf(int playerId) => Data.GetPlayer(playerId).Strength;

        public string NameOf(int playerId) => FindPlayer(playerId)?.Name ?? Data.GetPlayer(playerId).Name;

        /// <summary>The seed of his looks: a youngster who took a file over does not look like its former owner.</summary>
        public int LookOf(int playerId) => playerId * 31 + (FindPlayer(playerId)?.Generation ?? 0);

        public int Age(int playerId)
        {
            PlayerState p = FindPlayer(playerId);
            return State.Year - (p != null && p.Generation > 0 ? p.BornYear : Content.BirthYear(playerId));
        }

        /// <summary>The limits of both squads.</summary>
        internal MoveCheck CanMove(int playerId, int toClub)
        {
            PlayerState player = FindPlayer(playerId);
            if (player == null)
            {
                return MoveCheck.No("Esse jogador não está no mercado.");
            }
            if (player.ClubId == toClub)
            {
                return MoveCheck.No("Ele já está lá.");
            }
            MarketRules rules = Content.Market;
            int min = rules?.SquadMin ?? 18, max = rules?.SquadMax ?? 30, keepers = rules?.KeeperMin ?? 2;
            if (player.ClubId >= 0)
            {
                IReadOnlyList<int> from = Squad(player.ClubId);
                if (from.Count <= min)
                {
                    return MoveCheck.No("Se ele sair, falta gente para treinar.");
                }
                if (IsKeeper(playerId) && Keepers(from) <= keepers)
                {
                    return MoveCheck.No(Keepers(from) == 1 ? "É o único goleiro deles." : "Ficariam sem goleiro reserva.");
                }
            }
            if (toClub >= 0 && Squad(toClub).Count >= max)
            {
                return MoveCheck.No("O elenco já tem " + max + ". Alguém precisa sair antes.");
            }
            return MoveCheck.Yes;
        }

        private bool IsKeeper(int playerId) => Data.GetPlayer(playerId).NaturalPosition == Core.Position.Gol;

        private int Keepers(IReadOnlyList<int> squad)
        {
            int count = 0;
            foreach (int id in squad)
            {
                count += IsKeeper(id) ? 1 : 0;
            }
            return count;
        }

        /// <summary>Throws if <see cref="CanMove"/> refuses.</summary>
        internal void Move(int playerId, int toClub, DealKind kind, int price)
        {
            MoveCheck check = CanMove(playerId, toClub);
            if (!check.Ok)
            {
                throw new InvalidOperationException(check.Message);
            }
            int from = FindPlayer(playerId).ClubId;
            Relocate(FindPlayer(playerId), toClub, kind);
            FindPlayer(playerId).PaidPrice = price;
            if (State.ClubId >= 0 && from == State.ClubId && kind == DealKind.Transfer)
            {
                Remember(MemoryKind.Sold, toClub, playerId, price);
                // the stands do not like to see one of the house go
                if (ClubData != null && FindPlayer(playerId).Homegrown)
                {
                    State.Crowd = Bar(State.Crowd + ClubData.SellHomegrownCrowd);
                }
            }
            else if (State.ClubId >= 0 && toClub == State.ClubId
                && (kind == DealKind.Transfer || kind == DealKind.Loan || kind == DealKind.Free))
            {
                Remember(MemoryKind.Signed, from, playerId, price);
            }
            if (price != 0 && State.Deals.Count > 0)
            {
                State.Deals[State.Deals.Count - 1].Price = price;
            }
        }

        // without the limits: the turn of the year must get everybody home, and mends the squads afterwards
        private void Relocate(PlayerState player, int toClub, DealKind kind)
        {
            int from = player.ClubId, playerId = player.Id;
            // his place in the lineup stays empty, and CheckLineup says so
            if (from == State.ClubId && State.Lineup != null)
            {
                for (int i = 0; i < State.Lineup.Starters.Length; i++)
                {
                    if (State.Lineup.Starters[i].PlayerId == playerId)
                    {
                        State.Lineup.Starters[i].PlayerId = -1;
                    }
                }
                State.Lineup.Bench = Array.FindAll(State.Lineup.Bench, id => id != playerId);
            }
            if (State.ClubId >= 0 && from == State.ClubId && toClub != from)
            {
                CountForLegend(player);
            }
            else if (State.ClubId >= 0 && toClub == State.ClubId && from != toClub)
            {
                SkipForLegend(player);
            }
            player.ClubId = toClub;
            if (kind != DealKind.Loan)
            {
                player.OwnerId = toClub;
            }
            player.Joined = State.Date;
            player.PaidPrice = 0;
            if (toClub < 0)
            {
                player.Wage = 0;
            }
            _squadIndex = null;
            _strengths.Remove(from);
            _strengths.Remove(toClub);
            _elevens.Remove(from);
            _elevens.Remove(toClub);
            Record(new Deal { Date = State.Date, PlayerId = playerId, From = from, To = toClub, Kind = kind });
        }

        private void Record(Deal deal)
        {
            State.Deals.Add(deal);
            if (State.Deals.Count > MaxDeals)
            {
                State.Deals.RemoveAt(0);
            }
        }

        private const int MaxDeals = 200;

        /// <summary>After the people of the state changed by other means: a new season.</summary>
        private void ForgetSquads()
        {
            _squadIndex = null;
            _strengths.Clear();
            _elevens.Clear();
        }
    }

    internal sealed class MoveCheck
    {
        public bool Ok;
        public string Message;

        public static readonly MoveCheck Yes = new MoveCheck { Ok = true, Message = "" };

        public static MoveCheck No(string message) => new MoveCheck { Message = message };
    }
}
