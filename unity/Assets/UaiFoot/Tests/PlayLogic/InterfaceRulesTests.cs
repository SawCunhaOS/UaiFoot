using System.IO;
using System.Linq;
using NUnit.Framework;
using UaiFoot.Core;
using UaiFoot.Game;

namespace UaiFoot.Tests
{
    public class InterfaceRulesTests
    {
        [TestCase(1280, 720, 0.75f)]
        [TestCase(1920, 1080, 1f)]
        [TestCase(2560, 1440, 1.5f)]
        [TestCase(3440, 1440, 1.5f)]
        [TestCase(3840, 2160, 2.25f)]
        [TestCase(200, 100, 0.25f)]
        public void ScaleSnapsDownToQuarters(int width, int height, float expected) =>
            Assert.AreEqual(expected, UiScale.For(width, height), 1e-5f);

        [Test]
        public void EveryApproachHasItsOwnSentence()
        {
            var all = (Approach[])System.Enum.GetValues(typeof(Approach));
            Assert.AreEqual(all.Length, all.Select(a => Narration.Change(a, "Uai")).Distinct().Count());
            foreach (Approach approach in all)
            {
                StringAssert.Contains("Uai", Narration.Change(approach, "Uai"));
                StringAssert.Contains(ApproachUi.Name(approach).ToLowerInvariant(), Narration.Assistant(approach, true));
                Assert.AreNotEqual(Narration.Assistant(approach, true), Narration.Assistant(approach, false));
            }
        }

        [Test]
        public void TheDuelLineSaysHowItWentAndTheRehearsal()
        {
            var report = new RoundReport
            {
                Approach = Approach.Wings, Duel = DuelResult.Lost, RehearsalBefore = 60, RehearsalAfter = 66,
            };
            Assert.AreEqual("Duelo de jeitos perdido. Ensaio de pelas pontas: 60 → 66.", Narration.Duel(report));
        }

        [Test]
        public void PanelIsNeverSmallerThanTheDesignSize()
        {
            for (int width = 1280; width <= 3840; width += 37)
            {
                int height = width * 9 / 16;
                float scale = UiScale.For(width, height);
                if (height < 720)
                    continue;
                Assert.GreaterOrEqual(width / scale, 1600f - 0.01f, $"{width}x{height}");
                Assert.GreaterOrEqual(height / scale, 900f - 0.01f, $"{width}x{height}");
                // one art pixel (4 panel px) stays a whole number of screen pixels
                Assert.AreEqual(0f, scale * 4f % 1f, 1e-5f);
            }
        }

        private static readonly (int, int)[] Modes =
        {
            (800, 600), (1280, 720), (1920, 1080), (1920, 1080), (1600, 900), (2560, 1440), (1280, 1024),
        };

        [Test]
        public void ResolutionsComeOnceLargestFirst()
        {
            var offered = DisplayRules.Resolutions(Modes, 1920, 1080, false);
            CollectionAssert.AreEqual(
                new[] { (2560, 1440), (1920, 1080), (1600, 900), (1280, 1024), (1280, 720) }, offered);
        }

        [Test]
        public void AWindowOnlyGetsWhatFitsBesideItsFrame()
        {
            var offered = DisplayRules.Resolutions(Modes, 1920, 1080, true);
            CollectionAssert.AreEqual(new[] { (1600, 900), (1280, 1024), (1280, 720) }, offered);
        }

        [Test]
        public void ATinyMonitorStillHasOneChoice()
        {
            var offered = DisplayRules.Resolutions(new[] { (800, 600) }, 800, 600, true);
            CollectionAssert.AreEqual(new[] { (1280, 720) }, offered);
        }

        [Test]
        public void SavedSizeWinsWhileItIsOnOffer()
        {
            var offered = DisplayRules.Resolutions(Modes, 1920, 1080, false);
            Assert.AreEqual((1600, 900), DisplayRules.Choose(offered, 1600, 900, 1920, 1080));
            Assert.AreEqual((1920, 1080), DisplayRules.Choose(offered, 1024, 768, 1920, 1080));
            Assert.AreEqual((2560, 1440), DisplayRules.Choose(offered, 0, 0, 111, 111));
        }

        [Test]
        public void CountdownShowsWholeSecondsAndExpires()
        {
            var countdown = new Countdown(15f);
            Assert.AreEqual(15, countdown.Seconds);
            countdown.Tick(14.5f);
            Assert.AreEqual(1, countdown.Seconds);
            Assert.IsFalse(countdown.Expired);
            countdown.Tick(0.5f);
            Assert.IsTrue(countdown.Expired);
            Assert.AreEqual(0, countdown.Seconds);
        }

        // a layout and a style sheet of one name: Resources.Load gives back the layout's own empty sheet
        [Test]
        public void NoStyleSheetSharesItsNameWithALayout()
        {
            var folder = new DirectoryInfo(TestContext.CurrentContext.TestDirectory);
            while (folder != null && !Directory.Exists(Path.Combine(folder.FullName, "Assets", "UaiFoot")))
                folder = folder.Parent;
            string ui = Path.Combine(folder?.FullName ?? Directory.GetCurrentDirectory(), "Assets", "UaiFoot", "Resources", "UI");

            var layouts = Directory.GetFiles(ui, "*.uxml").Select(Path.GetFileNameWithoutExtension);
            var sheets = Directory.GetFiles(ui, "*.uss").Select(Path.GetFileNameWithoutExtension);

            CollectionAssert.IsEmpty(layouts.Intersect(sheets));
        }
    }
}
