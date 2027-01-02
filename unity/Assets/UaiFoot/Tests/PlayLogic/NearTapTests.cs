using NUnit.Framework;
using UaiFoot.Game;
using UnityEngine;

namespace UaiFoot.Tests
{
    public class NearTapTests
    {
        private static readonly Rect[] two = { new Rect(0, 0, 100, 50), new Rect(140, 0, 100, 50) };
        private static readonly bool[] safe = { false, false };

        private static int Pick(float x, float y, params bool[] final) =>
            NearTap.Pick(new Vector2(x, y), two, final.Length > 0 ? final : safe, 22f);

        [Test]
        public void ATapOnAButtonIsLeftAlone() => Assert.AreEqual(-1, Pick(50, 25));

        [Test]
        public void ATapJustBesideAButtonPressesIt()
        {
            Assert.AreEqual(0, Pick(50, 60));
            Assert.AreEqual(1, Pick(250, 25));
        }

        [Test]
        public void ATapFarFromAllPressesNothing() => Assert.AreEqual(-1, Pick(50, 80));

        [Test]
        public void ATapBetweenTwoPressesNothing() => Assert.AreEqual(-1, Pick(120, 25));

        [Test]
        public void AButtonThatCannotBeUndoneWantsTheTapOnItself() => Assert.AreEqual(-1, Pick(50, 60, true, false));

        [Test]
        public void TheButtonsThatCannotBeUndoneAreKnown()
        {
            Assert.IsTrue(NearTap.Final("confirm-yes", "Trocar"));
            Assert.IsTrue(NearTap.Final("slot-delete-2", "Apagar"));
            Assert.IsTrue(NearTap.Final(null, "Encerrar a carreira"));
            Assert.IsFalse(NearTap.Final("confirm", "Confirmar"));
            Assert.IsFalse(NearTap.Final("confirm-no", "Voltar"));
        }
    }
}
