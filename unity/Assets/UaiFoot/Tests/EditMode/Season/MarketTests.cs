using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    /// <summary>The user's deals: the table, the offers, renewal and release.</summary>
    public class MarketTests
    {
        private const int Club = 52;

        private static Career NewCareer() => TestFiles.NewCareer(1, Club);

        private static MarketRules Rules => TestFiles.Content.Market;

        private static ClubState Purse(Career career, int club) => career.State.Clubs.First(c => c.Id == club);

        /// <summary>Money to spare and room in the wage bill, so that only what is being tested refuses.</summary>
        private static void Enrich(Career career)
        {
            Purse(career, Club).Cash = 100000;
            foreach (int id in career.Squad(Club))
            {
                career.Player(id).Wage = 0;
            }
        }

        private static int Level(Career career, int club) =>
            career.State.Divisions.First(d => d.ClubIds.Contains(club)).Level;

        /// <summary>A player of another club of the level given who would come for a better wage.</summary>
        private static Negotiation Willing(Career career, int level, bool yes = true)
        {
            foreach (MarketRow row in career.Search(null))
            {
                if (row.ClubId < 0 || Level(career, row.ClubId) != level)
                {
                    continue;
                }
                Negotiation talk = career.Open(row.PlayerId, false);
                if (talk != null && talk.PreviewAnswer(WageOffer.Raise).Yes == yes)
                {
                    return talk;
                }
            }
            Assert.Fail("Nobody fits.");
            return null;
        }

        private static void GoTo(Career career, int round, int after = 0) =>
            career.State.Date = career.State.Divisions[2].Fixtures.First(f => f.Round == round).Date + after;

        private static Bid Offer(Career career, int player, int club, int price)
        {
            var bid = new Bid
            {
                Id = career.State.NextBidId++, PlayerId = player, ClubId = club, Price = price,
                Created = career.State.Date, Deadline = career.State.Date + 3,
            };
            career.State.Bids.Add(bid);
            Purse(career, club).Cash = 100000;
            return bid;
        }

        private static int Rival(Career career, int level) =>
            career.State.Divisions[level - 1].ClubIds.First(c => c != Club);

        [Test]
        public void FromTheChosenPlayerToTheSignature_AreFourActions()
        {
            Career career = NewCareer();
            Enrich(career);
            Negotiation talk = Willing(career, 3);
            int squad = career.Squad(Club).Count, theirs = Purse(career, talk.FromClub).Cash;

            MarketResult price = talk.ProposePrice(PriceOffer.Irresistible);
            MarketResult wage = talk.ProposeWage(WageOffer.Raise);
            MarketCost cost = talk.Cost;
            MarketResult signed = talk.Sign();

            Assert.IsTrue(price.Ok && wage.Ok && signed.Ok, price.Message + wage.Message + signed.Message);
            Assert.AreEqual(squad + 1, career.Squad(Club).Count);
            Assert.AreEqual(100000 - talk.Price, career.Cash);
            Assert.AreEqual(theirs + talk.Price, Purse(career, talk.FromClub).Cash);
            Assert.AreEqual((cost.CashAfter, cost.WageBillAfter), (career.Cash, career.WageBill(Club)));
            Assert.AreEqual(career.State.Year + 2, career.Player(talk.PlayerId).ContractYear);
            Assert.IsFalse(talk.Sign().Ok);
        }

        [Test]
        public void NoCash_SaysHowMuchIsMissing_AndClosesNoDoor()
        {
            Career career = NewCareer();
            Negotiation talk = Willing(career, 3);
            Purse(career, Club).Cash = talk.PriceOf(PriceOffer.Bargain) - 35;

            MarketResult result = talk.ProposePrice(PriceOffer.Bargain);

            Assert.IsFalse(result.Ok);
            Assert.AreEqual("Faltam R$ 35 mil no caixa.", result.Message);
            CollectionAssert.IsEmpty(career.State.Doors);
            Assert.IsNotNull(career.Open(talk.PlayerId, false));
        }

        [Test]
        public void APlayerWhoSaysNo_GivesTheReason_AndTheDoorStaysShutTenDays()
        {
            Career career = NewCareer();
            Enrich(career);
            Negotiation talk = Willing(career, 1, false);
            int cash = career.Cash;

            talk.ProposePrice(PriceOffer.Irresistible);
            MarketResult result = talk.ProposeWage(WageOffer.Fair);

            Assert.IsFalse(result.Ok);
            Assert.AreEqual("Não quer descer de divisão.", result.Message);
            Assert.AreEqual(cash, career.Cash);
            Assert.IsNull(career.Open(talk.PlayerId, false));
            Assert.AreEqual("O clube volta a conversar sobre ele em 10 dias.", career.Refusal);
            career.State.Date += 10;
            Assert.IsNotNull(career.Open(talk.PlayerId, false));
        }

        [Test]
        public void TheSameOfferOnTheSameDay_HasTheSameAnswer()
        {
            string Answers()
            {
                Career career = NewCareer();
                Enrich(career);
                return string.Join("|", career.Search(null).Where(r => r.ClubId >= 0).Take(40).Select(r =>
                {
                    Negotiation talk = career.Open(r.PlayerId, false);
                    return talk == null ? career.Refusal : talk.ProposePrice(PriceOffer.Bargain).Message;
                }));
            }

            string first = Answers();

            Assert.AreEqual(first, Answers());
            StringAssert.Contains("liberam", first);
            StringAssert.Contains("aceitou", first);
        }

        [Test]
        public void OutOfTheWindow_OnlyFreeAgentsSign_InTwoActions()
        {
            Career career = NewCareer();
            Enrich(career);
            int free = career.Squad(Rival(career, 3)).Last();
            career.Move(free, -1, DealKind.Release, 0);
            GoTo(career, 5);

            Assert.IsFalse(career.Window.Open);
            Assert.AreEqual(career.State.Divisions[2].Fixtures.First(f => f.Round == 9).Date + 1, career.Window.NextOpens);
            CollectionAssert.AreEqual(new[] { free }, career.Search(null).Select(r => r.PlayerId));
            Assert.IsNull(career.Open(career.Squad(Rival(career, 3))[0], false));
            Negotiation talk = career.Open(free, false);

            Assert.IsTrue(talk.Free);
            Assert.IsTrue(talk.ProposeWage(WageOffer.Raise).Ok);
            Assert.IsTrue(talk.Sign().Ok);
            Assert.AreEqual(Club, career.ClubOf(free));
            Assert.AreEqual(100000, career.Cash);
        }

        [Test]
        public void TheWindow_ClosesOnTheEveOfTheFourthRound()
        {
            Career career = NewCareer();

            GoTo(career, 4, -1);
            Assert.AreEqual((true, 1), (career.Window.Open, career.Window.DaysLeft));
            GoTo(career, 4);
            Assert.IsFalse(career.Window.Open);
            GoTo(career, 9, 1);
            Assert.IsTrue(career.Window.Open);
        }

        [Test]
        public void ALoan_OpensReadyToSign_AndHeGoesBackAtTheEndOfTheYear()
        {
            Career career = NewCareer();
            Enrich(career);
            MarketRow row = career.Search(new MarketFilter { LoanOnly = true }).First(r => !r.DoorClosed);

            Negotiation talk = career.Open(row.PlayerId, true);

            Assert.IsNotNull(talk, career.Refusal);
            Assert.AreEqual((row.Asking, row.Wage, 1), (talk.Price, talk.Wage, talk.Years));
            int bill = career.WageBill(Club);
            MarketResult signed = talk.Sign();
            Assert.IsTrue(signed.Ok, signed.Message);
            Assert.AreEqual(Club, career.ClubOf(row.PlayerId));
            Assert.AreEqual(bill + row.Wage, career.WageBill(Club));
            Assert.AreEqual(100000 - row.Asking, career.Cash);
            Assert.IsFalse(career.List(row.PlayerId, true).Ok);
            career.TurnYear();
            Assert.AreEqual(talk.FromClub, career.ClubOf(row.PlayerId));
        }

        [Test]
        public void Accepting_SellsAtOnce_AndTheCrowdMindsAStarter()
        {
            Career career = NewCareer();
            int player = career.State.Lineup.Starters[5].PlayerId, to = Rival(career, 2);
            int cash = career.Cash, crowd = career.State.Crowd;
            Bid bid = Offer(career, player, to, 500);

            MarketResult result = career.AnswerBid(bid.Id, BidAnswer.Accept);

            Assert.IsTrue(result.Ok, result.Message);
            Assert.AreEqual(to, career.ClubOf(player));
            Assert.AreEqual(cash + 500, career.Cash);
            Assert.AreEqual(crowd - Rules.SellStarterCrowd, career.State.Crowd);
            Assert.AreEqual(-1, career.State.Lineup.Starters[5].PlayerId);
            CollectionAssert.IsEmpty(career.OpenBids);
        }

        [Test]
        public void RefusingABiggerClub_HurtsHisMorale()
        {
            Career career = NewCareer();
            int player = career.Squad(Club).First(id => career.TraitOf(id) != Trait.Quiet);
            career.Player(player).Morale = 60;
            Bid bid = Offer(career, player, Rival(career, 1), 500);

            Assert.IsTrue(career.AnswerBid(bid.Id, BidAnswer.Refuse).Ok);

            Assert.AreEqual(54, career.Player(player).Morale);
            CollectionAssert.IsEmpty(career.OpenBids);
        }

        [Test]
        public void AskingForMore_RaisesOnceOrLosesTheOffer()
        {
            Career career = NewCareer();
            var seen = new System.Collections.Generic.HashSet<bool>();
            foreach (int player in career.Squad(Club))
            {
                Bid bid = Offer(career, player, Rival(career, 2), 400);

                MarketResult result = career.AnswerBid(bid.Id, BidAnswer.AskMore);

                seen.Add(result.Ok);
                Assert.AreEqual(result.Ok, career.OpenBids.Any(b => b.Id == bid.Id), result.Message);
                if (result.Ok)
                {
                    Assert.AreEqual(460, bid.Price);
                    Assert.IsFalse(career.AnswerBid(bid.Id, BidAnswer.AskMore).Ok);
                    Assert.AreEqual(460, bid.Price);
                }
            }
            Assert.AreEqual(2, seen.Count);
        }

        [Test]
        public void WhoWasBoughtThisYear_NeverGetsAnOfferAboveThePrice()
        {
            Career career = NewCareer();
            Enrich(career);
            Negotiation talk = Willing(career, 3);
            talk.ProposePrice(PriceOffer.Irresistible);
            talk.ProposeWage(WageOffer.Raise);
            Assert.IsTrue(talk.Sign().Ok);
            // cheap, so that any normal offer would be above it
            career.Player(talk.PlayerId).PaidPrice = 20;
            foreach (ClubState club in career.State.Clubs.Where(c => c.Id != Club))
            {
                club.Cash = 100000;
            }

            int offers = 0;
            for (int day = 0; day < 15; day++)
            {
                if (day % 5 == 0)
                {
                    career.List(talk.PlayerId, false);
                    career.List(talk.PlayerId, true);
                }
                career.State.Date++;
                career.RunMarketDay();
                foreach (Bid bid in career.OpenBids.Where(b => b.PlayerId == talk.PlayerId))
                {
                    offers++;
                    Assert.LessOrEqual(bid.Price, 20);
                }
            }
            Assert.Greater(offers, 0);
        }

        [Test]
        public void AListedPlayer_GetsOffersOfHisValue_AndSilenceIsRefusal()
        {
            Career career = NewCareer();
            foreach (ClubState club in career.State.Clubs.Where(c => c.Id != Club))
            {
                club.Cash = 100000;
            }
            foreach (int id in career.Squad(Club).Skip(3).Take(5))
            {
                career.List(id, true);
            }

            for (int day = 0; day < 4; day++)
            {
                career.State.Date++;
                career.RunMarketDay();
            }
            Assert.Greater(career.OpenBids.Count, 0);
            int first = career.OpenBids[0].Id;
            career.State.Date = career.OpenBids[0].Deadline + 1;
            career.RunMarketDay();

            Assert.IsFalse(career.OpenBids.Any(b => b.Id == first));
            Assert.IsTrue(career.State.Inbox.Any(i => i.EventId == "proposta-venceu"));
        }

        [Test]
        public void TheLastGoalkeepers_AreNotForSale()
        {
            Career career = NewCareer();
            Enrich(career);
            var keepers = career.Squad(Club)
                .Where(id => career.Data.GetPlayer(id).NaturalPosition == Position.Gol).ToList();
            while (keepers.Count > 2)
            {
                Assert.IsTrue(career.Release(keepers[0]).Ok);
                keepers.RemoveAt(0);
            }

            Assert.IsFalse(career.List(keepers[0], true).Ok);
            Assert.IsFalse(career.Release(keepers[0]).Ok);
            Assert.IsFalse(career.AnswerBid(Offer(career, keepers[0], Rival(career, 2), 100).Id, BidAnswer.Accept).Ok);
        }

        [Test]
        public void Release_CostsHalfOfWhatIsLeft()
        {
            Career career = NewCareer();
            int player = career.Squad(Club).Last();
            career.Player(player).Wage = 10;
            career.Player(player).ContractYear = career.State.Year + 1;
            Purse(career, Club).Cash = 1000;
            int rounds = career.State.Divisions[2].Fixtures.Select(f => f.Round).Distinct().Count();

            Assert.AreEqual(10 * rounds * 2 / 2, career.ReleaseCost(player));
            Assert.IsTrue(career.Release(player).Ok);

            Assert.AreEqual(1000 - 10 * rounds, career.Cash);
            Assert.AreEqual(-1, career.ClubOf(player));
        }

        [Test]
        public void Renewal_NeedsMoraleForTheShortOne_AndNeverBelowTheFloor()
        {
            Career career = NewCareer();
            Enrich(career);
            int player = career.Squad(Club)[0];
            PlayerState state = career.Player(player);
            state.ContractYear = career.State.Year;

            state.Morale = Rules.RenewNeverBelow - 1;
            Assert.IsFalse(career.Renew(player, true).Ok);
            state.Morale = Rules.RenewMorale - 1;
            Assert.IsFalse(career.Renew(player, false).Ok);
            MarketResult result = career.Renew(player, true);

            Assert.IsTrue(result.Ok, result.Message);
            Assert.AreEqual(career.State.Year + 3, state.ContractYear);
            Assert.Greater(state.Wage, 0);
            Assert.AreEqual(DealKind.Renewal, career.State.Deals.Last().Kind);
        }

        [Test]
        public void ThreeRoundsInTheRed_BringThreeOffers_AndRefusingAllCostsTheBoard()
        {
            Career career = NewCareer();
            foreach (ClubState club in career.State.Clubs)
            {
                club.Cash = 100000;
            }
            var offers = career.RescueBids(3).ToList();
            int board = career.State.Board;

            Assert.AreEqual(3, offers.Count);
            Assert.AreEqual(3, offers.Select(b => b.PlayerId).Distinct().Count());
            Assert.IsTrue(career.State.Inbox.Any(i => i.EventId == "caixa-aperto"));
            career.AnswerBid(offers[0].Id, BidAnswer.Refuse);
            career.AnswerBid(offers[1].Id, BidAnswer.Refuse);
            Assert.AreEqual(board, career.State.Board);
            career.AnswerBid(offers[2].Id, BidAnswer.Refuse);
            Assert.AreEqual(board - Rules.RefuseRescueBoard, career.State.Board);
        }

        [Test]
        public void ARescueSaleOutOfTheWindow_HappensWhenItOpens()
        {
            Career career = NewCareer();
            foreach (ClubState club in career.State.Clubs)
            {
                club.Cash = 100000;
            }
            GoTo(career, 5);
            Bid bid = career.RescueBids(3)[0];

            Assert.IsTrue(career.AnswerBid(bid.Id, BidAnswer.Accept).Ok);
            Assert.AreEqual(Club, career.ClubOf(bid.PlayerId));
            CollectionAssert.IsEmpty(career.OpenBids);
            GoTo(career, 9, 1);
            career.RunMarketDay();

            Assert.AreEqual(bid.ClubId, career.ClubOf(bid.PlayerId));
        }
    }
}
