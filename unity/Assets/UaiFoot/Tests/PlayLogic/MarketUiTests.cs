using NUnit.Framework;
using UaiFoot.Core;
using UaiFoot.Game;

namespace UaiFoot.Tests
{
    public class MarketUiTests
    {
        [TestCase(0, "R$ 0")]
        [TestCase(240, "R$ 240 mil")]
        [TestCase(999, "R$ 999 mil")]
        [TestCase(1000, "R$ 1 mi")]
        [TestCase(1250, "R$ 1,2 mi")]
        [TestCase(-30, "-R$ 30 mil")]
        [TestCase(12345, "R$ 12,3 mi")]
        public void MoneyIsWrittenOneWay(int thousand, string words)
        {
            Assert.That(MarketUi.Money(thousand), Is.EqualTo(words));
        }

        [Test]
        public void AStrangerIsComparedWithMyManOfThePosition()
        {
            Assert.That(MarketUi.Compare(7, "Ronto"), Is.EqualTo("7 a mais que Ronto"));
            Assert.That(MarketUi.Compare(-3, "Ronto"), Is.EqualTo("3 a menos que Ronto"));
            Assert.That(MarketUi.Compare(0, "Ronto"), Is.EqualTo("Igual a Ronto"));
            Assert.That(MarketUi.Compare(0, null), Is.EqualTo("Você não tem ninguém na posição"));
        }

        [Test]
        public void ThePaperTellsAtMostThreeDealsMineFirst()
        {
            Career career = Career.Start(SeasonFiles.Content, 7, "Teste",
                Career.OpeningOffers(SeasonFiles.Content, 7)[0].ClubId);
            int mine = career.State.ClubId, mineId = career.Squad(mine)[0];
            int other = SeasonFiles.Content.Base.Clubs[0].Id == mine
                ? SeasonFiles.Content.Base.Clubs[1].Id : SeasonFiles.Content.Base.Clubs[0].Id;
            career.State.Deals.Add(new Deal { PlayerId = mineId, From = mine, To = other, Price = 300, Kind = DealKind.Transfer });
            for (int i = 0; i < 4; i++)
                career.State.Deals.Add(new Deal { PlayerId = mineId, From = -1, To = other, Kind = DealKind.Free });
            career.State.Deals.Add(new Deal { PlayerId = mineId, From = mine, To = mine, Kind = DealKind.Renewal });

            var lines = MarketUi.NewsLines(career);

            Assert.That(lines.Count, Is.EqualTo(3));
            Assert.That(lines[0], Does.Contain("R$ 300 mil"));
        }

        [Test]
        public void EveryMomentAtTheTableHasALine()
        {
            Assert.That(TableLines.Say(TableLines.PlayerAccepts, int.MaxValue, "Ronto"), Is.Not.Empty);
            Assert.That(TableLines.Say(TableLines.PlayerRefuses, -1, "Ronto"), Does.Not.Contain("{p}"));
        }
    }
}
