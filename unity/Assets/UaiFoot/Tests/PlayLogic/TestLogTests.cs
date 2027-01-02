using System;
using NUnit.Framework;
using UaiFoot.Game;

namespace UaiFoot.Tests
{
    public sealed class TestLogTests
    {
        private Func<string> read;
        private Action<string> write;
        private string kept;

        [SetUp]
        public void KeepInMemory()
        {
            (read, write) = (TestLog.Read, TestLog.Write);
            kept = "";
            TestLog.Read = () => kept;
            TestLog.Write = text => kept = text;
            TestLog.Clear();
        }

        [TearDown]
        public void GiveBack() => (TestLog.Read, TestLog.Write) = (read, write);

        [Test]
        public void MarkKeepsTheFirstTime()
        {
            TestLog.Play(75f);
            TestLog.Mark(TestMark.Menu);
            TestLog.Play(60f);
            TestLog.Mark(TestMark.Menu);

            StringAssert.Contains("Menu: aos 1 min 15 s", TestLog.Summary());
            StringAssert.Contains("Tempo de jogo: 2 min 15 s", TestLog.Summary());
        }

        [Test]
        public void CountsAddUp()
        {
            TestLog.Count(TestCount.Matches);
            TestLog.Count(TestCount.Matches);
            TestLog.Seen("HomeView");

            StringAssert.Contains("Partidas: 2 ·", TestLog.Summary());
            StringAssert.Contains("Última tela: HomeView", TestLog.Summary());
        }

        [Test]
        public void SummaryFitsInTwelveLines()
        {
            foreach (TestMark mark in (TestMark[])Enum.GetValues(typeof(TestMark)))
                TestLog.Mark(mark);
            foreach (TestCount count in (TestCount[])Enum.GetValues(typeof(TestCount)))
                TestLog.Count(count);

            Assert.LessOrEqual(TestLog.Summary().Split('\n').Length, 12);
        }

        [Test]
        public void ClearForgetsEverything()
        {
            TestLog.Play(30f);
            TestLog.Count(TestCount.Opens);
            TestLog.Mark(TestMark.CareerStart);

            TestLog.Clear();

            string summary = TestLog.Summary();
            StringAssert.Contains("Vezes aberto: 0", summary);
            StringAssert.Contains("Tempo de jogo: 0 s", summary);
            StringAssert.Contains("Carreira começada: ainda não", summary);
        }
    }
}
