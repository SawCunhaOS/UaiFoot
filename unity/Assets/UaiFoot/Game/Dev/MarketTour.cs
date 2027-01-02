#if UNITY_STANDALONE && !UNITY_EDITOR
using System.Collections;
using UaiFoot.Core;

namespace UaiFoot.Game
{
    /// <summary>Pictures of the market's windows. Nothing is proposed or signed, so the season goes on as it was.</summary>
    public sealed partial class ScreenTour
    {
        private IEnumerator MarketWindows()
        {
            Career career = app.Career;
            app.Show(new MarketView(app));
            yield return Arrive<MarketView>();

            foreach (MarketRow row in career.Search(new MarketFilter { Affordable = true }))
            {
                Negotiation deal = career.Open(row.PlayerId, false);
                if (deal == null)
                    continue;
                NegotiationDesk.Open(app, app.Current.Root, deal, null);
                yield return Shot("market-desk", 1f);
                yield return Press("desk-leave");
                break;
            }

            int mine = career.State.ClubId;
            int man = career.Squad(mine)[career.Squad(mine).Count - 1];
            var bid = new Bid
            {
                Id = career.State.NextBidId, PlayerId = man, ClubId = NextLeagueOpponent(), Price = 240,
                Created = career.State.Date, Deadline = career.State.Date + 3,
            };
            career.State.Bids.Add(bid);
            BidWindow.Open(app, app.Current.Root, bid, null);
            yield return Shot("market-bid", 1f);
            CareerUi.Dismiss(app.Current.Root);
            career.State.Bids.Remove(bid);

            SignedScene.Show(app, app.Current.Root, man);
            yield return Shot("market-signed", 2.5f);
            yield return Press("signed-close");

            int cash = career.Cash;
            ClubState club = System.Array.Find(career.State.Clubs, c => c.Id == mine);
            club.Cash = -30;
            app.Show(new MarketView(app));
            yield return Arrive<MarketView>();
            yield return Shot("market-no-cash", 1f);
            club.Cash = cash;

            app.Show(new YearChangesView(app, () => app.Show(new CareerHomeView(app))));
            yield return Arrive<YearChangesView>();
            yield return Shot("year-changes", 1f);
            yield return Press("year-done");
            yield return Arrive<CareerHomeView>();
        }
    }
}
#endif
