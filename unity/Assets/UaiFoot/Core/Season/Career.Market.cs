// The user's deals (docs/design/market.md): search, the table, offers for their players, renewal and release.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public enum BidAnswer { Accept, Refuse, AskMore }

    public sealed class MarketResult
    {
        public bool Ok;
        /// <summary>In Portuguese, always filled; the reason when not Ok.</summary>
        public string Message;

        internal static MarketResult Yes(string message) => new MarketResult { Ok = true, Message = message };

        internal static MarketResult No(string message) => new MarketResult { Message = message };
    }

    public sealed class WindowInfo
    {
        public bool Open;
        /// <summary>Days left counting today; the date it opens again when closed.</summary>
        public int DaysLeft, NextOpens;
    }

    public enum MarketSort { Strength, Price, Age, Name }

    /// <summary>0 in MaxPrice, MinAge or MaxAge means no limit.</summary>
    public sealed class MarketFilter
    {
        public Position? Position;
        public int MaxPrice, MinAge, MaxAge;
        public bool Affordable, FreeOnly, LoanOnly;
        public MarketSort Sort;
    }

    public sealed class MarketRow
    {
        public int PlayerId, ClubId, Strength, Age, Asking, Wage;
        public GrowthHint Hint;
        public bool DoorClosed;
    }

    public sealed class MarketCost
    {
        public int CashAfter, WageBillAfter, WageLimit;
        public bool Fits;
    }

    public sealed partial class Career
    {
        private const string MarketClosed = "A janela está fechada. Só dá para assinar com quem está livre.";

        private const uint PriceDraw = 4;
        private const uint BidDraw = 5;
        private const uint AskMoreDraw = 7;
        private const int SearchLimit = 200;
        private const int MostListedOffers = 3;

        private int YearStart => Schedule.Dates(State.Year, 1)[0] - PreseasonDays;

        private bool Dealing => Market != null && LevelOf(State.ClubId) != 0
            && (State.Phase == CareerPhase.Preseason || State.Phase == CareerPhase.InSeason);

        /// <summary>By the rounds of the user's division.</summary>
        public WindowInfo Window
        {
            get
            {
                var window = new WindowInfo();
                if (!Dealing)
                {
                    return window;
                }
                Fixture[] fixtures = State.Divisions[LevelOf(State.ClubId) - 1].Fixtures;
                int DateOf(int round) => Array.Find(fixtures, f => f.Round == round)?.Date ?? int.MaxValue;
                int today = State.Date;
                int firstEnd = DateOf(Market.FirstWindowClosesRound);
                int secondStart = DateOf(Market.SecondWindowOpensAfterRound) + 1;
                int secondEnd = DateOf(Market.SecondWindowClosesRound);
                int end = today < firstEnd ? firstEnd : today >= secondStart && today < secondEnd ? secondEnd : 0;
                if (end != 0)
                {
                    window.Open = true;
                    window.DaysLeft = end - today;
                }
                else
                {
                    window.NextOpens = today < secondStart ? secondStart
                        : Schedule.Dates(State.Year + 1, 1)[0] - PreseasonDays;
                }
                return window;
            }
        }

        /// <summary>Why a player cannot be talked to; null when he can. Who is free can sign any day.</summary>
        private string Unavailable(int playerId, bool loan)
        {
            if (!Dealing)
            {
                return MarketClosed;
            }
            PlayerState p = FindPlayer(playerId);
            if (p == null || p.ClubId == State.ClubId || (p.ClubId >= 0 && LevelOf(p.ClubId) == 0))
            {
                return "Esse jogador não está no mercado.";
            }
            if (p.ClubId >= 0 && p.OwnerId != p.ClubId)
            {
                return "Está emprestado. Volta ao dono no fim do ano.";
            }
            if (p.ClubId >= 0 && !Window.Open)
            {
                return MarketClosed;
            }
            ClosedDoor door = State.Doors.Find(d => d.PlayerId == playerId && d.Until > State.Date);
            if (door != null)
            {
                int days = door.Until - State.Date;
                return "O clube volta a conversar sobre ele em " + days + (days == 1 ? " dia." : " dias.");
            }
            MoveCheck check = CanMove(playerId, State.ClubId);
            if (!check.Ok)
            {
                return check.Message;
            }
            if (!loan)
            {
                return null;
            }
            if (p.ClubId < 0)
            {
                return "Está livre: dá para contratar sem empréstimo.";
            }
            if (!Loanable(p))
            {
                return "Eles não emprestam quem joga lá.";
            }
            return LoansIn() >= Market.LoanMax ? "Já são " + Market.LoanMax + " emprestados, e o limite é esse." : null;
        }

        // outside their eleven, and young or short of their standard
        private bool Loanable(PlayerState p) =>
            p.ClubId >= 0 && !BestEleven(p.ClubId).Contains(p.Id)
            && (Age(p.Id) <= Market.LoanMaxAge || StrengthOf(p.Id) <= Strength(p.ClubId) - Market.LoanStrengthBelow);

        private int LoansIn()
        {
            int count = 0;
            foreach (PlayerState p in State.Players)
            {
                count += p.ClubId == State.ClubId && p.OwnerId != p.ClubId ? 1 : 0;
            }
            return count;
        }

        private int ValueOf(PlayerState p) =>
            MarketMath.Value(Market, StrengthOf(p.Id), Age(p.Id), p.ContractYear <= State.Year);

        /// <summary>What it costs: nothing for a free agent, the fee for a loan.</summary>
        private int AskingFor(PlayerState p, bool loan)
        {
            if (p.ClubId < 0)
            {
                return 0;
            }
            int value = ValueOf(p);
            if (loan)
            {
                return Math.Max(Market.ValueStep, RoundToStep(value * Market.LoanFeePercent / 100));
            }
            bool starter = BestEleven(p.ClubId).Contains(p.Id);
            // on the bench for the last games, once the club has played that many
            bool benched = !starter && p.UnusedInRow >= Market.BenchedGames;
            return MarketMath.Asking(Market, value, starter, benched);
        }

        private int RoundToStep(int value) => (value + Market.ValueStep / 2) / Market.ValueStep * Market.ValueStep;

        private int UserWage(PlayerState p) => MarketMath.Wage(Market, StrengthOf(p.Id), LevelOf(State.ClubId));

        // the owner of a loan keeps paying half
        private static int LoanShare(PlayerState p) => p.Wage - p.Wage / 2;

        /// <summary>By the chosen order, then id; at most 200.</summary>
        public IReadOnlyList<MarketRow> Search(MarketFilter filter)
        {
            var rows = new List<MarketRow>();
            if (!Dealing)
            {
                return rows;
            }
            filter = filter ?? new MarketFilter();
            bool open = Window.Open;
            int cash = Cash, room = MaxWageBill(State.ClubId) - WageBill(State.ClubId);
            foreach (PlayerState p in State.Players)
            {
                bool free = p.ClubId < 0;
                if (p.ClubId == State.ClubId || (!free && (p.OwnerId != p.ClubId || !open || LevelOf(p.ClubId) == 0))
                    || (filter.FreeOnly && !free) || (filter.LoanOnly && !Loanable(p))
                    || (filter.Position != null && Data.GetPlayer(p.Id).NaturalPosition != filter.Position.Value))
                {
                    continue;
                }
                int age = Age(p.Id);
                if ((filter.MinAge > 0 && age < filter.MinAge) || (filter.MaxAge > 0 && age > filter.MaxAge))
                {
                    continue;
                }
                int asking = AskingFor(p, filter.LoanOnly), wage = filter.LoanOnly ? LoanShare(p) : UserWage(p);
                if ((filter.MaxPrice > 0 && asking > filter.MaxPrice)
                    || (filter.Affordable && ((asking > 0 && asking > cash) || wage > room)))
                {
                    continue;
                }
                rows.Add(new MarketRow
                {
                    PlayerId = p.Id,
                    ClubId = p.ClubId,
                    Strength = StrengthOf(p.Id),
                    Age = age,
                    Asking = asking,
                    Wage = wage,
                    Hint = HintOf(p.Id),
                    DoorClosed = State.Doors.Exists(d => d.PlayerId == p.Id && d.Until > State.Date),
                });
            }
            rows.Sort((a, b) =>
            {
                int order = filter.Sort == MarketSort.Price ? a.Asking.CompareTo(b.Asking)
                    : filter.Sort == MarketSort.Age ? a.Age.CompareTo(b.Age)
                    : filter.Sort == MarketSort.Name ? string.CompareOrdinal(NameOf(a.PlayerId), NameOf(b.PlayerId))
                    : b.Strength.CompareTo(a.Strength);
                return order != 0 ? order : a.PlayerId.CompareTo(b.PlayerId);
            });
            if (rows.Count > SearchLimit)
            {
                rows.RemoveRange(SearchLimit, rows.Count - SearchLimit);
            }
            return rows;
        }

        /// <summary>Why the last <see cref="Open"/> gave nothing; null when it did.</summary>
        public string Refusal { get; private set; }

        /// <summary>Null, with <see cref="Refusal"/> filled, when there is no talk to be had.</summary>
        public Negotiation Open(int playerId, bool loan)
        {
            Refusal = Unavailable(playerId, loan);
            if (Refusal != null)
            {
                return null;
            }
            PlayerState p = FindPlayer(playerId);
            var talk = new Negotiation(this)
            {
                PlayerId = playerId,
                FromClub = p.ClubId,
                Loan = loan,
                Free = p.ClubId < 0,
                Asking = AskingFor(p, loan),
            };
            if (loan)
            {
                // fixed terms: the fee, his contract shared, until the year ends
                talk.Price = talk.Asking;
                talk.Wage = LoanShare(p);
                talk.Years = 1;
                talk.PriceAgreed = talk.WageAgreed = true;
            }
            return talk;
        }

        internal int PercentOf(Negotiation talk, PriceOffer offer)
        {
            if (talk.Free || talk.Loan)
            {
                return 100;
            }
            PlayerState p = FindPlayer(talk.PlayerId);
            int best = 0;
            Position position = Data.GetPlayer(p.Id).NaturalPosition;
            foreach (int id in Squad(talk.FromClub))
            {
                if (id != p.Id && Data.GetPlayer(id).NaturalPosition == position)
                {
                    best = Math.Max(best, StrengthOf(id));
                }
            }
            return MarketMath.AcceptPercent(Market, offer, Math.Max(0, best - StrengthOf(p.Id)));
        }

        internal int PriceFor(Negotiation talk, PriceOffer offer) =>
            talk.Free ? 0 : talk.Loan ? talk.Asking : (talk.Asking * Market.PricePercent[(int)offer] + 50) / 100;

        private void CloseDoor(int playerId)
        {
            State.Doors.RemoveAll(d => d.PlayerId == playerId || d.Until <= State.Date);
            State.Doors.Add(new ClosedDoor { PlayerId = playerId, Until = State.Date + Market.DoorDays });
        }

        internal MarketResult Propose(Negotiation talk, PriceOffer offer)
        {
            if (talk.Free || talk.PriceAgreed)
            {
                return MarketResult.No("O preço já está acertado.");
            }
            string why = Unavailable(talk.PlayerId, talk.Loan);
            if (why != null)
            {
                return MarketResult.No(why);
            }
            int price = PriceFor(talk, offer);
            if (price > Cash)
            {
                // not an offer yet: nothing was said to them, and no door closes
                return MarketResult.No("Faltam " + MarketMath.Money(price - Cash) + " no caixa.");
            }
            var rng = SeedTree.Stream(State.Seed, MarketTag, PriceDraw, State.Date, (uint)talk.PlayerId, (int)offer);
            if ((int)rng.Below(100) >= PercentOf(talk, offer))
            {
                CloseDoor(talk.PlayerId);
                return MarketResult.No(BestEleven(talk.FromClub).Contains(talk.PlayerId)
                    ? "É titular lá. Por esse preço, não liberam."
                    : "O pedido é " + MarketMath.Money(talk.Asking) + ". Acharam pouco.");
            }
            talk.Price = price;
            talk.PriceAgreed = true;
            return MarketResult.Yes("O clube aceitou " + MarketMath.Money(price) + ".");
        }

        // how the player sees a move to that club; only the user has a name to weigh
        private PlayerView ViewOf(int playerId, int toClub)
        {
            PlayerState p = FindPlayer(playerId);
            Position position = Data.GetPlayer(playerId).NaturalPosition;
            int strength = StrengthOf(playerId), better = 0, level = LevelOf(toClub);
            foreach (int id in Squad(toClub))
            {
                better += Data.GetPlayer(id).NaturalPosition == position && StrengthOf(id) > strength ? 1 : 0;
            }
            return new PlayerView
            {
                LevelNow = p.ClubId < 0 ? level : LevelOf(p.ClubId),
                LevelNew = level,
                Reputation = toClub == State.ClubId ? State.Reputation : Tuning.ReputationB,
                Morale = p.Morale,
                BetterAtPosition = better,
                ClearStarter = better == 0,
            };
        }

        internal PlayerAnswer AnswerOf(Negotiation talk, WageOffer offer) =>
            MarketMath.Answer(Market, ViewOf(talk.PlayerId, State.ClubId), offer);

        private int WageOffered(PlayerState p, WageOffer offer)
        {
            int fair = UserWage(p);
            return offer == WageOffer.Raise ? (fair * (100 + Market.RaisePercent) + 50) / 100
                : offer == WageOffer.Promise ? Math.Max(1, (fair * Market.PromiseWagePercent + 50) / 100)
                : fair;
        }

        private bool RoomForAPromise => Data.Plan != null && State.Promises.Count < Data.Plan.PromiseMax;

        private string OverTheLimit(int more)
        {
            int over = WageBill(State.ClubId) + more - MaxWageBill(State.ClubId);
            return over > 0 ? "A folha passaria do limite em " + MarketMath.Money(over) + " por rodada." : null;
        }

        internal MarketResult Propose(Negotiation talk, WageOffer offer)
        {
            if (!talk.PriceAgreed && !talk.Free)
            {
                return MarketResult.No("Primeiro o preço.");
            }
            if (talk.WageAgreed)
            {
                return MarketResult.No("O contrato já está acertado.");
            }
            string why = Unavailable(talk.PlayerId, talk.Loan);
            if (why != null)
            {
                return MarketResult.No(why);
            }
            if (offer == WageOffer.Promise && !RoomForAPromise)
            {
                return MarketResult.No("Já há promessas demais abertas.");
            }
            int wage = WageOffered(FindPlayer(talk.PlayerId), offer);
            string over = OverTheLimit(wage);
            if (over != null)
            {
                return MarketResult.No(over);
            }
            PlayerAnswer answer = AnswerOf(talk, offer);
            if (!answer.Yes)
            {
                CloseDoor(talk.PlayerId);
                // the heaviest of what counted against; without any, what was missing
                foreach ((string Reason, int Points) reason in answer.Reasons)
                {
                    if (reason.Points < 0)
                    {
                        return MarketResult.No(reason.Reason);
                    }
                }
                return MarketResult.No(answer.Reasons[answer.Reasons.Count - 1].Reason);
            }
            talk.Offer = offer;
            talk.Wage = wage;
            talk.Years = offer == WageOffer.Raise ? Market.RaiseYears : Market.FairYears;
            talk.WageAgreed = true;
            return MarketResult.Yes(NameOf(talk.PlayerId) + " aceitou.");
        }

        internal MarketCost CostOf(Negotiation talk)
        {
            int wage = talk.WageAgreed ? talk.Wage : WageOffered(FindPlayer(talk.PlayerId), WageOffer.Fair);
            var cost = new MarketCost
            {
                CashAfter = Cash - (talk.PriceAgreed ? talk.Price : talk.Asking),
                WageBillAfter = WageBill(State.ClubId) + wage,
                WageLimit = MaxWageBill(State.ClubId),
            };
            // a free agent costs no cash, so an empty drawer does not stop him
            cost.Fits = (talk.Free || cost.CashAfter >= 0) && cost.WageBillAfter <= cost.WageLimit;
            return cost;
        }

        internal MarketResult Close(Negotiation talk)
        {
            if (talk.Signed || !talk.WageAgreed)
            {
                return MarketResult.No("Ainda não há o que assinar.");
            }
            // everything again: days and money may have gone by since the talk began
            string why = Unavailable(talk.PlayerId, talk.Loan);
            PlayerState p = FindPlayer(talk.PlayerId);
            if (why == null && p.ClubId != talk.FromClub)
            {
                why = "Ele já mudou de clube.";
            }
            if (why == null && talk.Price > 0 && talk.Price > Cash)
            {
                why = "Faltam " + MarketMath.Money(talk.Price - Cash) + " no caixa.";
            }
            why = why ?? OverTheLimit(talk.Wage);
            if (why == null && talk.Offer == WageOffer.Promise && !RoomForAPromise)
            {
                why = "Já há promessas demais abertas.";
            }
            if (why != null)
            {
                return MarketResult.No(why);
            }
            Spend(State.ClubId, talk.Price);
            if (talk.FromClub >= 0)
            {
                Spend(talk.FromClub, -talk.Price);
            }
            Move(talk.PlayerId, State.ClubId,
                talk.Loan ? DealKind.Loan : talk.Free ? DealKind.Free : DealKind.Transfer, talk.Price);
            if (!talk.Loan)
            {
                p.Wage = talk.Wage;
                p.ContractYear = State.Year + talk.Years - 1;
            }
            p.UnusedInRow = 0;
            if (talk.Offer == WageOffer.Promise && CanPromise(p.Id, PromiseKind.Starter))
            {
                AddPromise(p.Id, PromiseKind.Starter);
            }
            talk.Signed = true;
            return MarketResult.Yes("Negócio fechado: " + NameOf(p.Id) + (talk.Loan ? " vem emprestado." : " é nosso."));
        }

        // ---- the user's players

        /// <summary>Offers that wait for an answer.</summary>
        public IReadOnlyList<Bid> OpenBids => State.Bids.FindAll(b => !b.Agreed);

        private string NotOurs(PlayerState p) =>
            !Dealing ? "Sem mercado agora."
            : p == null || p.ClubId != State.ClubId ? "Ele não joga aqui."
            : p.OwnerId != p.ClubId ? "Está emprestado: volta no fim do ano."
            : null;

        /// <summary>Puts a player for sale, or takes him off the list.</summary>
        public MarketResult List(int playerId, bool on)
        {
            PlayerState p = FindPlayer(playerId);
            string why = NotOurs(p);
            if (why != null)
            {
                return MarketResult.No(why);
            }
            if (!on)
            {
                State.Listings.RemoveAll(l => l.PlayerId == playerId);
                return MarketResult.Yes(NameOf(playerId) + " saiu da lista.");
            }
            if (!Window.Open)
            {
                return MarketResult.No("A janela está fechada. Não há quem compre agora.");
            }
            MoveCheck check = CanMove(playerId, -1);
            if (!check.Ok)
            {
                return MarketResult.No(check.Message);
            }
            if (!State.Listings.Exists(l => l.PlayerId == playerId))
            {
                State.Listings.Add(new Listing { PlayerId = playerId, Since = State.Date });
            }
            return MarketResult.Yes(NameOf(playerId) + " está à venda.");
        }

        /// <summary>The most anyone pays: who came this year never makes a profit (0 for who came free).</summary>
        private int BidCeiling(PlayerState p) => p.Joined >= YearStart ? p.PaidPrice : int.MaxValue;

        private List<int> Buyers(PlayerState p, int price)
        {
            var buyers = new List<int>();
            int strength = StrengthOf(p.Id);
            foreach (ClubState club in State.Clubs)
            {
                // somebody who would have a use for him and can pay
                if (club.Id != State.ClubId && LevelOf(club.Id) != 0 && club.Cash >= price
                    && strength >= Strength(club.Id) - 2 * Market.LoanStrengthBelow && CanMove(p.Id, club.Id).Ok
                    && !State.Bids.Exists(b => b.PlayerId == p.Id && b.ClubId == club.Id))
                {
                    buyers.Add(club.Id);
                }
            }
            return buyers;
        }

        private Bid AddBid(PlayerState p, int percent, ChaCha8Rng rng)
        {
            int price = Math.Min(RoundToStep(ValueOf(p) * percent / 100), BidCeiling(p));
            if (price <= 0)
            {
                return null;
            }
            List<int> buyers = Buyers(p, price);
            if (buyers.Count == 0)
            {
                return null;
            }
            var bid = new Bid
            {
                Id = State.NextBidId++,
                PlayerId = p.Id,
                ClubId = buyers[(int)rng.Below((uint)buyers.Count)],
                Price = price,
                Created = State.Date,
                Deadline = State.Date + Market.BidDays,
            };
            State.Bids.Add(bid);
            return bid;
        }

        /// <summary>Of the market day: offers that ran out, sales waiting for the window and new offers.</summary>
        private void UserMarketDay()
        {
            if (!Dealing)
            {
                return;
            }
            State.Doors.RemoveAll(d => d.Until <= State.Date);
            foreach (Bid bid in State.Bids.FindAll(b => !b.Agreed && b.Deadline < State.Date))
            {
                int playerId = bid.PlayerId;
                TurnDown(bid);
                PostNotice("proposta-venceu", playerId);
            }
            if (!Window.Open)
            {
                return;
            }
            CompleteAgreedSales();
            foreach (Listing listing in State.Listings.ToArray())
            {
                ListedOffers(listing);
            }
            ChaCha8Rng rng = MarketRng(BidDraw, (uint)State.ClubId);
            if (rng.Below((uint)Market.BidEveryDays) != 0)
            {
                return;
            }
            var wanted = new List<PlayerState>();
            foreach (int id in Squad(State.ClubId))
            {
                PlayerState p = FindPlayer(id);
                if (p.OwnerId == p.ClubId && CanMove(id, -1).Ok && !State.Bids.Exists(b => b.PlayerId == id)
                    && !State.Listings.Exists(l => l.PlayerId == id))
                {
                    wanted.Add(p);
                }
            }
            if (wanted.Count > 0)
            {
                PlayerState p = wanted[(int)rng.Below((uint)wanted.Count)];
                AddBid(p, rng.RangeInclusive(Market.BidPercent[0], Market.BidPercent[1]), rng);
            }
        }

        // none to three offers in the first days of a listing, all drawn from the day it was made
        private void ListedOffers(Listing listing)
        {
            PlayerState p = FindPlayer(listing.PlayerId);
            if (p == null || p.ClubId != State.ClubId)
            {
                State.Listings.Remove(listing);
                return;
            }
            int day = State.Date - listing.Since;
            ChaCha8Rng rng = SeedTree.Stream(State.Seed, MarketTag, BidDraw, listing.Since, (uint)p.Id, null);
            int count = (int)rng.Below(MostListedOffers + 1);
            for (int i = 0; i < count; i++)
            {
                int when = rng.RangeInclusive(Market.ListedDays[0], Market.ListedDays[1]);
                int percent = rng.RangeInclusive(Market.ListedPercent[0], Market.ListedPercent[1]);
                if (when == day && CanMove(p.Id, -1).Ok)
                {
                    AddBid(p, percent, rng);
                }
            }
        }

        /// <summary>Brought by the president: one offer for each of the most valuable who can leave.</summary>
        internal IReadOnlyList<Bid> RescueBids(int count)
        {
            var made = new List<Bid>();
            if (!Dealing || State.Bids.Exists(b => b.Rescue))
            {
                return made;
            }
            var squad = new List<PlayerState>();
            foreach (int id in Squad(State.ClubId))
            {
                PlayerState p = FindPlayer(id);
                if (p.OwnerId == p.ClubId && CanMove(id, -1).Ok)
                {
                    squad.Add(p);
                }
            }
            squad.Sort((a, b) =>
            {
                int order = ValueOf(b).CompareTo(ValueOf(a));
                return order != 0 ? order : a.Id.CompareTo(b.Id);
            });
            ChaCha8Rng rng = MarketRng(BidDraw, (uint)State.ClubId);
            foreach (PlayerState p in squad)
            {
                if (made.Count == count)
                {
                    break;
                }
                State.Bids.RemoveAll(b => b.PlayerId == p.Id);
                // full value: this is a way out, not a punishment
                Bid bid = AddBid(p, 100, rng);
                if (bid != null)
                {
                    bid.Rescue = true;
                    bid.Deadline = State.Date + Market.RescueDays;
                    made.Add(bid);
                }
            }
            if (made.Count > 0)
            {
                PostNotice("caixa-aperto");
            }
            return made;
        }

        // refused by an answer or by silence
        private void TurnDown(Bid bid)
        {
            State.Bids.Remove(bid);
            PlayerState p = FindPlayer(bid.PlayerId);
            if (p != null && p.ClubId == State.ClubId && LevelOf(bid.ClubId) < LevelOf(State.ClubId))
            {
                bool quiet = TraitOf(p.Id) == Trait.Quiet;
                p.Morale = Morale(p.Morale - (quiet ? Market.RefuseUpQuietMorale : Market.RefuseUpMorale));
            }
            if (bid.Rescue && !State.Bids.Exists(b => b.Rescue))
            {
                State.Board = Bar(State.Board - Market.RefuseRescueBoard);
            }
        }

        /// <summary>After AskMore the bid stays with the new price, or is gone.</summary>
        public MarketResult AnswerBid(int bidId, BidAnswer answer)
        {
            Bid bid = State.Bids.Find(b => b.Id == bidId && !b.Agreed);
            if (bid == null || !Dealing)
            {
                return MarketResult.No("Essa proposta não está mais na mesa.");
            }
            PlayerState p = FindPlayer(bid.PlayerId);
            if (p == null || p.ClubId != State.ClubId)
            {
                State.Bids.Remove(bid);
                return MarketResult.No("Ele não joga mais aqui.");
            }
            if (answer == BidAnswer.Refuse)
            {
                TurnDown(bid);
                return MarketResult.Yes("Proposta recusada.");
            }
            if (answer == BidAnswer.AskMore)
            {
                return AskMore(bid, p);
            }
            MoveCheck check = CanMove(p.Id, bid.ClubId);
            if (!check.Ok)
            {
                return MarketResult.No(check.Message);
            }
            if (Club(bid.ClubId).Cash < bid.Price)
            {
                State.Bids.Remove(bid);
                return MarketResult.No("Eles não têm mais esse dinheiro.");
            }
            if (!Window.Open)
            {
                if (!bid.Rescue)
                {
                    State.Bids.Remove(bid);
                    return MarketResult.No("A janela fechou, e a proposta caiu.");
                }
                bid.Agreed = true;
                State.Bids.RemoveAll(b => b != bid && (b.Rescue || b.PlayerId == p.Id));
                return MarketResult.Yes("Venda combinada. Ele sai quando a janela abrir.");
            }
            if (bid.Rescue)
            {
                State.Bids.RemoveAll(b => b != bid && b.Rescue);
            }
            Sell(bid);
            return MarketResult.Yes("Negócio fechado por " + MarketMath.Money(bid.Price) + ".");
        }

        private MarketResult AskMore(Bid bid, PlayerState p)
        {
            if (bid.Rescue)
            {
                return MarketResult.No("Proposta de aperto é pegar ou largar.");
            }
            if (bid.Raised)
            {
                return MarketResult.No("Eles já subiram uma vez.");
            }
            ChaCha8Rng rng = MarketRng(AskMoreDraw, (uint)bid.Id);
            if ((int)rng.Below(100) >= Market.AskMoreChance)
            {
                State.Bids.Remove(bid);
                return MarketResult.No("Desistiram.");
            }
            int more = RoundToStep(bid.Price * (100 + Market.AskMorePercent) / 100);
            // never past what was paid this year, nor past what they have
            bid.Price = Math.Max(bid.Price, Math.Min(Math.Min(more, BidCeiling(p)), Club(bid.ClubId).Cash));
            bid.Raised = true;
            return MarketResult.Yes("Toparam: " + MarketMath.Money(bid.Price) + ".");
        }

        private void CompleteAgreedSales()
        {
            foreach (Bid bid in State.Bids.FindAll(b => b.Agreed))
            {
                PlayerState p = FindPlayer(bid.PlayerId);
                if (p != null && p.ClubId == State.ClubId && CanMove(p.Id, bid.ClubId).Ok)
                {
                    Sell(bid);
                }
                else
                {
                    State.Bids.Remove(bid);
                }
            }
        }

        private void Sell(Bid bid)
        {
            PlayerState p = FindPlayer(bid.PlayerId);
            bool starter = State.Lineup != null && Array.Exists(State.Lineup.Starters, s => s.PlayerId == p.Id);
            bool idol = IsIdol(p);
            Spend(bid.ClubId, bid.Price);
            Spend(State.ClubId, -bid.Price);
            Move(p.Id, bid.ClubId, DealKind.Transfer, bid.Price);
            p.Wage = WageToday(p);
            p.ContractYear = State.Year + Market.FairYears - 1;
            Forget(p.Id);
            if (idol || starter)
            {
                State.Crowd = Bar(State.Crowd - (idol ? Market.SellIdolCrowd : Market.SellStarterCrowd));
            }
        }

        // the most goals or the most games of the squad
        private bool IsIdol(PlayerState player)
        {
            bool goals = player.Goals > 0, games = player.Apps > 0;
            foreach (int id in Squad(State.ClubId))
            {
                PlayerState other = FindPlayer(id);
                goals &= other.Goals <= player.Goals;
                games &= other.Apps <= player.Apps;
            }
            return goals || games;
        }

        // what waited on him at the club
        private void Forget(int playerId)
        {
            State.Bids.RemoveAll(b => b.PlayerId == playerId);
            State.Listings.RemoveAll(l => l.PlayerId == playerId);
            State.Promises.RemoveAll(x => x.PlayerId == playerId);
        }

        /// <summary>Shown before <see cref="Release"/>, to confirm: half of what the contract still pays.</summary>
        public int ReleaseCost(int playerId)
        {
            PlayerState p = FindPlayer(playerId);
            if (Market == null || p == null || p.ClubId != State.ClubId || LevelOf(State.ClubId) == 0)
            {
                return 0;
            }
            var rounds = new HashSet<int>();
            var left = new HashSet<int>();
            foreach (Fixture f in State.Divisions[LevelOf(State.ClubId) - 1].Fixtures)
            {
                rounds.Add(f.Round);
                if (!f.Played)
                {
                    left.Add(f.Round);
                }
            }
            int owed = checked(p.Wage * (left.Count + rounds.Count * Math.Max(0, p.ContractYear - State.Year)));
            return owed * Market.ReleasePercent / 100;
        }

        public MarketResult Release(int playerId)
        {
            PlayerState p = FindPlayer(playerId);
            string why = NotOurs(p);
            if (why != null)
            {
                return MarketResult.No(why);
            }
            if (Squad(State.ClubId).Count < Market.ReleaseMinSquad)
            {
                return MarketResult.No("Se ele sair, falta gente para treinar.");
            }
            MoveCheck check = CanMove(playerId, -1);
            if (!check.Ok)
            {
                return MarketResult.No(check.Message);
            }
            int cost = ReleaseCost(playerId);
            if (cost > Cash)
            {
                return MarketResult.No("Faltam " + MarketMath.Money(cost - Cash) + " no caixa.");
            }
            Spend(State.ClubId, cost);
            Move(playerId, -1, DealKind.Release, 0);
            Forget(playerId);
            return MarketResult.Yes(NameOf(playerId) + " foi dispensado.");
        }

        /// <summary>Two years at today's wage, or three at a better one.</summary>
        public MarketResult Renew(int playerId, bool longer)
        {
            PlayerState p = FindPlayer(playerId);
            string why = NotOurs(p);
            if (why != null)
            {
                return MarketResult.No(why);
            }
            int until = State.Year + (longer ? Market.RaiseYears : Market.FairYears);
            if (p.ContractYear >= until)
            {
                return MarketResult.No("O contrato dele já vai até " + p.ContractYear + ".");
            }
            // below the floor never; between it and the line only for the better offer
            if (p.Morale < Market.RenewNeverBelow || (p.Morale < Market.RenewMorale && !longer))
            {
                return MarketResult.No("Não está feliz aqui e não quer renovar agora.");
            }
            int wage = WageToday(p);
            if (longer)
            {
                wage = (wage * (100 + Market.RenewRaisePercent) + 50) / 100;
            }
            string over = wage > p.Wage ? OverTheLimit(wage - p.Wage) : null;
            if (over != null)
            {
                return MarketResult.No(over);
            }
            p.Wage = wage;
            p.ContractYear = until;
            Record(new Deal { Date = State.Date, PlayerId = playerId, From = p.ClubId, To = p.ClubId, Kind = DealKind.Renewal });
            KeepRenewal(playerId);
            return MarketResult.Yes(NameOf(playerId) + " renovou até " + until + ".");
        }
    }
}
