using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    /// <summary>The events of the market: when they may arrive and what they do to the cash and to a contract.</summary>
    public class MarketInboxTests
    {
        private const int Club = 52;

        private static Career NewCareer() => TestFiles.NewCareer(1, Club);

        private static ClubState Purse(Career career) => career.State.Clubs.First(c => c.Id == Club);

        private static int Rival(Career career) => career.State.Divisions[2].ClubIds.First(c => c != Club);

        private static DecisionResult Answer(Career career, string eventId, int option, int playerId = -1)
        {
            var item = new InboxItem
            {
                Id = career.State.NextItemId++, EventId = eventId, PlayerId = playerId, OpponentId = Rival(career),
                Created = career.State.Date, Deadline = career.State.Date + 3, Chosen = -1,
            };
            career.State.Inbox.Add(item);
            return career.Decide(item.Id, option);
        }

        [Test]
        public void TheWindowTriggers_FollowTheCalendar()
        {
            Career career = NewCareer();
            Assert.IsTrue(career.Triggered("WindowOpen"));

            career.State.Date += career.Window.DaysLeft - 3;
            Assert.IsTrue(career.Triggered("WindowClosing"));
            career.State.Date--;
            Assert.IsFalse(career.Triggered("WindowClosing"));
            career.State.Date += 4;
            Assert.IsFalse(career.Triggered("WindowOpen"));
        }

        [Test]
        public void TheCashTriggers_CountWageBills()
        {
            Career career = NewCareer();
            int bill = career.WageBill(Club);

            Purse(career).Cash = 2 * bill - 1;
            Assert.IsTrue(career.Triggered("CashLow"));
            Assert.IsFalse(career.Triggered("CashHigh"));
            Purse(career).Cash = 10 * bill + 1;
            Assert.IsTrue(career.Triggered("CashHigh"));
            Assert.IsFalse(career.Triggered("CashLow"));
        }

        [Test]
        public void ASigning_IsNewsForTenDays_AndHeIsTheNewcomerForThirty()
        {
            Career career = NewCareer();
            Assert.IsFalse(career.Triggered("BoughtRecently"));
            CollectionAssert.IsEmpty(career.Subjects("Newcomer"));
            int player = career.Squad(Rival(career)).Last();
            career.State.Date++;

            career.Move(player, Club, DealKind.Transfer, 100);

            Assert.IsTrue(career.Triggered("BoughtRecently"));
            CollectionAssert.AreEqual(new[] { player }, career.Subjects("Newcomer"));
            career.State.Date += 11;
            Assert.IsFalse(career.Triggered("BoughtRecently"));
            CollectionAssert.Contains(career.Subjects("Newcomer"), player);
            career.State.Date += 20;
            CollectionAssert.IsEmpty(career.Subjects("Newcomer"));
        }

        [Test]
        public void ASale_IsNews_AndTheNextOpponentMayHaveHim()
        {
            Career career = NewCareer();
            Fixture next = career.NextFixture;
            int opponent = next.Home == Club ? next.Away : next.Home;
            Assert.IsFalse(career.Triggered("SoldRecently"));
            Assert.IsFalse(career.Triggered("FacingFormer"));

            career.Move(career.Squad(Club).Last(), opponent, DealKind.Transfer, 100);

            Assert.IsTrue(career.Triggered("SoldRecently"));
            Assert.IsTrue(career.Triggered("FacingFormer"));
        }

        [Test]
        public void LoanedAndExpiring_AreWhoTheyShould()
        {
            Career career = NewCareer();
            foreach (int id in career.Squad(Club))
            {
                career.Player(id).ContractYear = career.State.Year + 1;
            }
            int expiring = career.Squad(Club)[3], loaned = career.Squad(Club)[4];
            CollectionAssert.IsEmpty(career.Subjects("Expiring"));
            CollectionAssert.IsEmpty(career.Subjects("OnLoan"));

            career.Player(expiring).ContractYear = career.State.Year;
            career.Player(loaned).OwnerId = Rival(career);

            CollectionAssert.AreEqual(new[] { expiring }, career.Subjects("Expiring"));
            CollectionAssert.AreEqual(new[] { loaned }, career.Subjects("OnLoan"));
        }

        [Test]
        public void CashEffects_NeverTakeMoreThanThereIs()
        {
            Career career = NewCareer();
            Purse(career).Cash = 15;

            DecisionResult result = Answer(career, "dinheiro-sobra", 2);

            Assert.AreEqual(-15, result.Cash);
            Assert.AreEqual(0, career.Cash);
        }

        [Test]
        public void ThePromiseToRenew_IsKeptByRenewing()
        {
            Career career = NewCareer();
            int player = career.Squad(Club)[3];
            career.Player(player).ContractYear = career.State.Year;
            career.Player(player).Morale = 60;
            foreach (int id in career.Squad(Club))
            {
                career.Player(id).Wage = 1;
            }

            Assert.AreEqual(PromiseKind.Renew, Answer(career, "contrato-fim", 0, player).Promise);
            CollectionAssert.IsEmpty(career.PromisesAtRisk(career.State.Lineup));
            MarketResult renewed = career.Renew(player, false);

            Assert.IsTrue(renewed.Ok, renewed.Message);
            CollectionAssert.IsEmpty(career.OpenPromises);
            Assert.IsTrue(career.State.Scheduled.Any(s => s.EventId == "promessa-cumprida" && s.PlayerId == player));
        }
    }
}
