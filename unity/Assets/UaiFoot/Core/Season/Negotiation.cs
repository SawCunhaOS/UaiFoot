// The table of a deal (docs/design/market.md): price, contract, signature.
namespace UaiFoot.Core
{
    /// <summary>
    /// A talk at the table. Not saved: a door closed in it already is. A loan has fixed terms and opens ready to
    /// sign; a free agent has no price step.
    /// </summary>
    public sealed class Negotiation
    {
        private readonly Career _career;

        internal Negotiation(Career career)
        {
            _career = career;
        }

        /// <summary>Wage is what the user's club pays per round: half of it, on a loan.</summary>
        public int PlayerId, FromClub, Asking, Price, Wage, Years;
        public bool Loan, Free;

        internal bool PriceAgreed, WageAgreed, Signed;
        internal WageOffer Offer;

        public int PricePercent(PriceOffer offer) => _career.PercentOf(this, offer);

        public int PriceOf(PriceOffer offer) => _career.PriceFor(this, offer);

        /// <summary>Once; a refusal closes the door.</summary>
        public MarketResult ProposePrice(PriceOffer offer) => _career.Propose(this, offer);

        public PlayerAnswer PreviewAnswer(WageOffer offer) => _career.AnswerOf(this, offer);

        /// <summary>Once; a refusal closes the door.</summary>
        public MarketResult ProposeWage(WageOffer offer) => _career.Propose(this, offer);

        /// <summary>Cash and wage bill after.</summary>
        public MarketCost Cost => _career.CostOf(this);

        /// <summary>Checks everything again, then moves him.</summary>
        public MarketResult Sign() => _career.Close(this);
    }
}
