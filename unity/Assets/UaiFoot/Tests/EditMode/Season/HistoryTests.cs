using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class HistoryTests
    {
        private static Career Rookie(ulong seed) => TestFiles.NewCareer(seed, TestFiles.Content.Divisions[2].ClubIds[0]);

        private static void LiveToTheEnd(Career career)
        {
            for (int day = 0; SeasonDay.Live(career, i => SeasonDay.AnyOption(career, i)); day++)
            {
                Assert.Less(day, 400, "the season does not end");
            }
        }

        [Test]
        public void Speech_PushesOnce_AndPrintsTheArrival()
        {
            Career career = Rookie(3);
            int board = career.State.Board;

            DecisionResult result = career.GiveSpeech(1, 3, -1, 2);

            Assert.AreEqual(board + 3, career.State.Board);
            Assert.AreEqual(3, result.Board);
            Assert.IsFalse(career.State.PresentationDue);
            Clipping page = career.TakePages().Single();
            Assert.AreEqual(Front.Presentation, page.Front);
            Assert.AreEqual(1, page.Speech);
            Assert.AreSame(page, career.State.Clippings.Single());
            Assert.IsEmpty(career.TakePages());
            Assert.Throws<System.InvalidOperationException>(() => career.GiveSpeech(0, 1, 1, 1));
        }

        [Test]
        public void Season_AddsUpTheSpellTheMedalsAndThePages()
        {
            Career career = Rookie(11);

            LiveToTheEnd(career);

            Spell spell = career.State.Spells[0];
            Assert.AreEqual(spell.Games, spell.Wins + spell.Draws + spell.Losses);
            Assert.AreEqual(career.State.GamesInCharge, spell.Games);
            Assert.AreEqual(spell.Wins > 0, career.State.Medals.Any(m => m.Medal == Medal.FirstWin));
            Assert.AreEqual(career.State.Medals.Count, career.State.Medals.Select(m => m.Medal).Distinct().Count());
            Assert.IsTrue(career.State.Clippings.All(Career.IsImportant));
            var pages = career.TakePages();
            // the last match gives way to the front of the season
            Assert.AreEqual(spell.Games - 1, pages.Count(p => p.Kind == PageKind.Round));
            Assert.AreEqual(1, pages.Count(p => p.Kind == PageKind.SeasonEnd || p.Kind == PageKind.Sacked));
        }

        [Test]
        public void SameSituationAgain_TakesTheNextText()
        {
            Career career = Rookie(11);

            LiveToTheEnd(career);

            foreach (var same in career.TakePages().GroupBy(p => p.Front))
            {
                CollectionAssert.AreEqual(Enumerable.Range(0, same.Count()), same.Select(p => p.Variant), same.Key.ToString());
            }
        }

        [Test]
        public void Sacking_EndsTheSpellAndAsksForTheFarewell()
        {
            Career career = Rookie(5);
            for (int day = 0; career.State.Spells.Count == 0; day++)
            {
                SeasonDay.Live(career, i => SeasonDay.AnyOption(career, i));
            }

            career.SackUser();

            Assert.IsTrue(career.Spell.Ended);
            Assert.IsTrue(career.State.FarewellDue);
            Assert.AreEqual(Front.Sacking, career.State.Clippings[career.State.Clippings.Count - 1].Front);
            career.SeeFarewell();
            Assert.IsFalse(career.State.FarewellDue);

            career.AcceptOffer(career.State.OfferClubIds[0]);
            Assert.IsTrue(career.State.PresentationDue);
            career.GiveSpeech(0, 1, 1, 1);
            Assert.AreEqual(2, career.State.Spells.Count);
            Assert.IsFalse(career.Spell.Ended);
        }
    }
}
