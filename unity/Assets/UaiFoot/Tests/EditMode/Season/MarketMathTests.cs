using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    /// <summary>The accounts of docs/design/market.md.</summary>
    public class MarketMathTests
    {
        private static MarketRules Rules => TestFiles.Content.Market;

        [TestCase(45, 3, 1)]
        [TestCase(30, 3, 1)]
        [TestCase(65, 3, 12)]
        [TestCase(70, 3, 30)]
        [TestCase(80, 3, 125)]
        [TestCase(85, 3, 185)]
        [TestCase(65, 2, 14)]
        [TestCase(65, 1, 18)]
        public void Wage_FollowsTheTableAndTheDivision(int strength, int level, int wage) =>
            Assert.AreEqual(wage, MarketMath.Wage(Rules, strength, level));

        [TestCase(65, 25, false, 580)]
        [TestCase(70, 20, false, 1680)]
        [TestCase(70, 33, false, 360)]
        [TestCase(65, 25, true, 290)]
        [TestCase(45, 35, true, 10)]
        public void Value_ByStrengthAgeAndContract(int strength, int age, bool lastYear, int value) =>
            Assert.AreEqual(value, MarketMath.Value(Rules, strength, age, lastYear));

        [Test]
        public void Asking_RisesForAStarter_FallsForWhoSitsOut()
        {
            Assert.AreEqual(580, MarketMath.Asking(Rules, 500, false, false));
            Assert.AreEqual(860, MarketMath.Asking(Rules, 500, true, false));
            Assert.AreEqual(460, MarketMath.Asking(Rules, 500, false, true));
        }

        [Test]
        public void AcceptPercent_ByTheOffer()
        {
            Assert.AreEqual(30, MarketMath.AcceptPercent(Rules, PriceOffer.Bargain, -3));
            Assert.AreEqual(40, MarketMath.AcceptPercent(Rules, PriceOffer.Bargain, 2));
            Assert.AreEqual(55, MarketMath.AcceptPercent(Rules, PriceOffer.Bargain, 20));
            Assert.AreEqual(85, MarketMath.AcceptPercent(Rules, PriceOffer.Fair, 20));
            Assert.AreEqual(100, MarketMath.AcceptPercent(Rules, PriceOffer.Irresistible, 0));
        }

        private static PlayerView Same() => new PlayerView { LevelNow = 3, LevelNew = 3, Reputation = 0, Morale = 55 };

        [Test]
        public void Answer_TheSameOffer_WithNothingMore_IsNo()
        {
            PlayerAnswer answer = MarketMath.Answer(Rules, Same(), WageOffer.Fair);

            Assert.IsFalse(answer.Yes);
            Assert.AreEqual(50, answer.Score);
            Assert.AreEqual("Ainda conhece pouco o seu trabalho.", answer.Reasons.Single().Reason);
        }

        [Test]
        public void Answer_EachReasonMovesTheSum()
        {
            int Score(System.Action<PlayerView> change, WageOffer offer = WageOffer.Fair)
            {
                PlayerView view = Same();
                change(view);
                return MarketMath.Answer(Rules, view, offer).Score;
            }

            Assert.AreEqual(65, Score(v => v.LevelNew = 2));
            Assert.AreEqual(25, Score(v => v.LevelNew = 3 + 1));
            Assert.AreEqual(54, Score(v => v.Reputation = 20));
            Assert.AreEqual(65, Score(v => v.ClearStarter = true));
            Assert.AreEqual(30, Score(v => v.BetterAtPosition = 2));
            Assert.AreEqual(70, Score(v => { }, WageOffer.Raise));
            Assert.AreEqual(65, Score(v => { }, WageOffer.Promise));
            Assert.AreEqual(60, Score(v => v.Morale = 34));
        }

        [Test]
        public void Answer_ReasonsComeHeaviestFirst_AndTheRefusalIsTrue()
        {
            PlayerView view = Same();
            view.LevelNow = 2;
            view.Reputation = 20;

            PlayerAnswer answer = MarketMath.Answer(Rules, view, WageOffer.Promise);

            Assert.IsFalse(answer.Yes);
            CollectionAssert.AreEqual(new[] { -25, 15, 4, 0 }, answer.Reasons.Select(r => r.Points));
            Assert.AreEqual("Não quer descer de divisão.", answer.Reasons[0].Reason);
        }
    }
}
