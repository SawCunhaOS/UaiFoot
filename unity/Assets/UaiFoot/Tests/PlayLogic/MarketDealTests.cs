using System;
using System.Linq;
using NUnit.Framework;
using UaiFoot.Core;
using UaiFoot.Game;

namespace UaiFoot.Tests
{
    /// <summary>What the market screens ask of the engine, in the order they ask it.</summary>
    public class MarketDealTests
    {
        private static SeasonContent content;
        private Career career;
        private ClubState mine;

        [SetUp]
        public void Start()
        {
            content = content ?? SeasonContent.Parse(SeasonFiles.Read("friendly"), SeasonFiles.Read("season"),
                SeasonFiles.Read("events"), SeasonFiles.Read("season-tuning"), SeasonFiles.Read("tactics"),
                SeasonFiles.Read("market"));
            career = Career.Start(content, 7, "Teste", Career.OpeningOffers(content, 7)[0].ClubId);
            mine = Array.Find(career.State.Clubs, c => c.Id == career.State.ClubId);
            mine.Cash = 1000000;
            // room in the wage bill: these tests are about the talk, not about the limit
            foreach (PlayerState p in career.State.Players.Where(p => p.ClubId == mine.Id))
                p.Wage = 1;
        }

        private bool Mine(int id) => career.Squad(career.State.ClubId).Contains(id);

        // the cheapest first, so that the wage bill has room for them
        private MarketRow[] Targets(bool loan = false, bool free = false) =>
            career.Search(new MarketFilter { LoanOnly = loan, FreeOnly = free }).OrderBy(r => r.Wage).ToArray();

        [Test]
        public void ABoughtManComesAfterPriceWageAndSignature()
        {
            Assert.That(career.Window.Open, Is.True);
            foreach (MarketRow row in Targets().Where(r => r.ClubId >= 0))
            {
                Negotiation deal = career.Open(row.PlayerId, false);
                if (deal == null || !deal.ProposePrice(PriceOffer.Irresistible).Ok || !deal.ProposeWage(WageOffer.Raise).Ok)
                    continue;
                MarketCost cost = deal.Cost;
                Assert.That(cost.Fits, Is.True);
                Assert.That(deal.Sign().Ok, Is.True);
                Assert.That(Mine(row.PlayerId), Is.True);
                Assert.That(career.Cash, Is.EqualTo(cost.CashAfter));
                return;
            }
            Assert.Fail("nobody could be bought");
        }

        [Test]
        public void ALoanGoesStraightToTheSignature()
        {
            foreach (MarketRow row in Targets(loan: true))
            {
                Negotiation deal = career.Open(row.PlayerId, true);
                if (deal == null)
                    continue;
                Assert.That(deal.Years, Is.EqualTo(1));
                Assert.That(deal.Wage, Is.GreaterThan(0));
                Assert.That(deal.Price, Is.GreaterThan(0));
                if (!deal.Sign().Ok)
                    continue;
                Assert.That(Mine(row.PlayerId), Is.True);
                return;
            }
            Assert.Fail("nobody could be borrowed");
        }

        [Test]
        public void AFreeManHasNoPriceToTalkAbout()
        {
            if (Targets(free: true).Length == 0)
            {
                int other = career.State.Clubs.First(c => c.Id != mine.Id).Id;
                PlayerState p = Array.Find(career.State.Players, x => x.ClubId == other);
                p.ClubId = p.OwnerId = -1;
            }
            foreach (MarketRow row in Targets(free: true))
            {
                Negotiation deal = career.Open(row.PlayerId, false);
                if (deal == null)
                    continue;
                Assert.That(deal.Free, Is.True);
                if (!deal.ProposeWage(WageOffer.Raise).Ok)
                    continue;
                int cash = career.Cash;
                Assert.That(deal.Sign().Ok, Is.True);
                Assert.That(career.Cash, Is.EqualTo(cash));
                Assert.That(Mine(row.PlayerId), Is.True);
                return;
            }
            Assert.Fail("no free man signed");
        }

        [Test]
        public void ARefusalClosesTheDoorAndALackOfMoneyDoesNot()
        {
            MarketRow priced = Targets().First(r => r.ClubId >= 0 && r.Asking > 0 && career.Open(r.PlayerId, false) != null);
            mine.Cash = 0;
            Assert.That(career.Open(priced.PlayerId, false).ProposePrice(PriceOffer.Fair).Ok, Is.False);
            Assert.That(MarketUi.DoorClosed(career, priced.PlayerId), Is.False);

            mine.Cash = 1000000;
            foreach (MarketRow row in Targets().Where(r => r.ClubId >= 0).OrderByDescending(r => r.Strength))
            {
                Negotiation deal = career.Open(row.PlayerId, false);
                if (deal == null || deal.ProposePrice(PriceOffer.Bargain).Ok)
                    continue;
                Assert.That(MarketUi.DoorClosed(career, row.PlayerId), Is.True);
                Assert.That(career.Open(row.PlayerId, false), Is.Null);
                Assert.That(career.Refusal, Does.Contain("dias"));
                return;
            }
            Assert.Fail("every bargain was taken");
        }

        [Test]
        public void ASoldManLeavesAndPays()
        {
            int buyer = career.State.Clubs.First(c => c.Id != mine.Id).Id;
            Array.Find(career.State.Clubs, c => c.Id == buyer).Cash = 1000000;
            foreach (int id in career.Squad(mine.Id).Reverse().ToArray())
            {
                var bid = new Bid
                {
                    Id = career.State.NextBidId++, PlayerId = id, ClubId = buyer, Price = 240,
                    Created = career.State.Date, Deadline = career.State.Date + 3,
                };
                career.State.Bids.Add(bid);
                int cash = career.Cash;
                if (!career.AnswerBid(bid.Id, BidAnswer.Accept).Ok)
                {
                    career.State.Bids.Remove(bid);
                    continue;
                }
                Assert.That(Mine(id), Is.False);
                Assert.That(career.Cash, Is.EqualTo(cash + 240));
                Assert.That(career.OpenBids.Any(b => b.Id == bid.Id), Is.False);
                return;
            }
            Assert.Fail("nobody could be sold");
        }

        [Test]
        public void TheLastDayIsCalledSoAndTheNextOneOnlyTheFreeCanBeTalkedTo()
        {
            int date = career.State.Date;
            career.State.Date = date + career.Window.DaysLeft - 1;

            Assert.That(career.Window.Open, Is.True);
            Assert.That(MarketUi.DaysLeft(career.Window.DaysLeft), Is.EqualTo("Último dia da janela"));
            MarketRow row = Targets().First(r => r.ClubId >= 0);

            career.State.Date++;

            Assert.That(career.Window.Open, Is.False);
            Assert.That(career.Window.NextOpens, Is.GreaterThan(career.State.Date));
            Assert.That(career.Open(row.PlayerId, false), Is.Null);
            Assert.That(career.Refusal, Does.Contain("janela"));
            Assert.That(Targets().All(r => r.ClubId < 0), Is.True);
        }
    }
}
