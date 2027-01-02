// The monthly talk with the board (docs/design/club.md): one subject, the first that holds, in the order of the enum.
namespace UaiFoot.Core
{
    public enum TalkTopic { None, Sponsor, WorkDone, Trial, ChooseWork, SpareCash }

    public sealed partial class Career
    {
        private const int DaysARound = 7;

        /// <summary>What the board wants to talk about today.</summary>
        public TalkTopic Talk
        {
            get
            {
                if (ClubData == null || LevelOf(State.ClubId) == 0)
                {
                    return TalkTopic.None;
                }
                if (State.SponsorOffers.Count > 0)
                {
                    return TalkTopic.Sponsor;
                }
                ClubBook book = Book;
                if (book != null && book.Delivered > 0 && State.Date - book.Delivered <= ClubData.TalkEveryRounds * DaysARound)
                {
                    return TalkTopic.WorkDone;
                }
                if (Trial.Count > 0 || State.House.Exists(kid => State.Year - kid.BornYear >= ClubData.LeaveAge - 1))
                {
                    return TalkTopic.Trial;
                }
                bool room = false, affordable = false;
                foreach (Work work in System.Enum.GetValues(typeof(Work)))
                {
                    int cost = WorkCost(work);
                    room |= cost > 0;
                    affordable |= cost > 0 && cost / 2 <= Cash;
                }
                if (affordable && (book == null || book.Building == 0))
                {
                    return TalkTopic.ChooseWork;
                }
                // with everything built there is only the sponsor and the house to talk about
                return room && Cash > 2 * Market.StartCashRounds * WageBill(State.ClubId) ? TalkTopic.SpareCash : TalkTopic.None;
            }
        }
    }
}
