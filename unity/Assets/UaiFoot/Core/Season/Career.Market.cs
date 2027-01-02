// The user's deals (docs/technical/market.md). T018-P1 fills it; until then the window is closed and nothing is
// for sale: the screens can be built on these contracts.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public enum BidAnswer { Accept, Refuse, AskMore }

    public sealed class MarketResult
    {
        public bool Ok;
        /// <summary>In Portuguese, always filled.</summary>
        public string Message;
    }

    public sealed class WindowInfo
    {
        public bool Open;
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

    /// <summary>A talk at the table. Not saved: a door closed in it already is.</summary>
    public sealed class Negotiation
    {
        public int PlayerId, FromClub, Asking, Price, Wage, Years;
        public bool Loan, Free;

        public int PricePercent(PriceOffer offer) => 0;

        public int PriceOf(PriceOffer offer) => 0;

        /// <summary>Once; a refusal closes the door.</summary>
        public MarketResult ProposePrice(PriceOffer offer) => Closed();

        public PlayerAnswer PreviewAnswer(WageOffer offer) =>
            new PlayerAnswer { Reasons = Array.Empty<(string, int)>() };

        /// <summary>Once; a refusal closes the door.</summary>
        public MarketResult ProposeWage(WageOffer offer) => Closed();

        /// <summary>Cash and wage bill after.</summary>
        public MarketCost Cost => new MarketCost();

        /// <summary>Checks everything again, then moves him.</summary>
        public MarketResult Sign() => Closed();

        private static MarketResult Closed() => new MarketResult { Message = Career.MarketClosed };
    }

    public sealed partial class Career
    {
        internal const string MarketClosed = "A janela está fechada. Só dá para assinar com quem está livre.";

        public WindowInfo Window => new WindowInfo();

        /// <summary>By strength, then id; at most 200.</summary>
        public IReadOnlyList<MarketRow> Search(MarketFilter filter) => Array.Empty<MarketRow>();

        /// <summary>Why the last <see cref="Open"/> gave nothing; null when it did.</summary>
        public string Refusal { get; private set; }

        /// <summary>Null, with <see cref="Refusal"/> filled, when there is no talk to be had.</summary>
        public Negotiation Open(int playerId, bool loan)
        {
            Refusal = MarketClosed;
            return null;
        }

        public IReadOnlyList<Bid> OpenBids => State.Bids;

        public MarketResult AnswerBid(int bidId, BidAnswer answer) => new MarketResult { Message = MarketClosed };

        public MarketResult List(int playerId, bool on) => new MarketResult { Message = MarketClosed };

        public MarketResult Release(int playerId) => new MarketResult { Message = MarketClosed };

        /// <summary>Shown before <see cref="Release"/>, to confirm.</summary>
        public int ReleaseCost(int playerId) => 0;

        public MarketResult Renew(int playerId, bool longer) => new MarketResult { Message = MarketClosed };
    }
}
