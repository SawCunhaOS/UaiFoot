using System;
using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class RecallTests
    {
        private static readonly Dictionary<string, MemoryKind> Triggers = new Dictionary<string, MemoryKind>
        {
            { "PastTitle", MemoryKind.Title }, { "PastCup", MemoryKind.CupTitle }, { "PastUp", MemoryKind.Promotion },
            { "PastDown", MemoryKind.Relegation }, { "PastSack", MemoryKind.Sacking },
            { "PastGiant", MemoryKind.GiantKilled }, { "PastDerby", MemoryKind.DerbyWin },
            { "PastWin", MemoryKind.BigWin }, { "PastLoss", MemoryKind.BigLoss }, { "PastSale", MemoryKind.Sold },
            { "PastKid", MemoryKind.YouthDebut }, { "PastPromise", MemoryKind.PromiseBroken },
        };

        private static Career NewCareer(ulong seed = 1) =>
            Career.Start(TestFiles.Everything, seed, "Téc. Uai", TestFiles.Everything.Divisions[2].ClubIds[0]);

        private static Memory Of(Career career, MemoryKind kind, int year) => new Memory
        {
            Kind = kind, Year = year, Date = career.State.Date - 400, ClubId = career.State.Divisions[1].ClubIds[3],
            OtherClubId = career.State.Divisions[0].ClubIds[5], PlayerId = career.State.Lineup.Starters[1].PlayerId,
            PlayerName = "Nome Daquele Dia",
        };

        /// <summary>Draws the decision of a day; the box is emptied first.</summary>
        private static InboxItem Draw(Career career, ulong day)
        {
            career.State.Inbox.Clear();
            career.State.Seen.Clear();
            career.State.Date = career.State.SeasonStart + (int)day;
            Assert.IsTrue(career.DrawEvent(SeedTree.Stream(1, 41, 1, career.State.Date, 0, 0), new List<int>()));
            return career.State.Inbox.Single();
        }

        private static Career InSeason(int season)
        {
            Career career = NewCareer();
            career.State.Year = career.Content.SeasonYear + season - 1;
            foreach (MemoryKind kind in (MemoryKind[])Enum.GetValues(typeof(MemoryKind)))
            {
                career.State.Memories.Add(Of(career, kind, career.State.Year - 1));
            }
            return career;
        }

        [TestCase(1, 0)]
        [TestCase(2, 0)]
        [TestCase(3, 20)]
        [TestCase(5, 45)]
        public void TheSeasonSaysHowOftenADecisionLooksBack(int season, int percent)
        {
            Career career = InSeason(season);
            int back = 0;
            for (ulong day = 0; day < 2000; day++)
            {
                back += Draw(career, day).Past != null ? 1 : 0;
            }

            Assert.AreEqual(percent, back / 20.0, percent == 0 ? 0 : 5);
        }

        [Test]
        public void EveryTrigger_TellsItsMemory_WithTheNamesOfThatDay()
        {
            Career career = InSeason(6);
            var heard = new HashSet<string>();
            bool noted = false;
            for (ulong day = 0; day < 4000 && (heard.Count < Triggers.Count || !noted); day++)
            {
                InboxItem item = Draw(career, day);
                if (item.Past == null)
                {
                    continue;
                }
                InboxText text = career.Describe(item);
                string all = text.Body + text.Notebook;
                EventDef def = career.Content.FindEvent(item.EventId);
                StringAssert.DoesNotContain("{", all);
                if (item.PastLine >= 0)
                {
                    noted = true;
                    Assert.IsNotEmpty(text.Notebook);
                    Assert.IsFalse(Triggers.ContainsKey(def.When));
                    continue;
                }
                Assert.IsNull(text.Notebook);
                Assert.AreEqual(Triggers[def.When], item.Past.Kind, def.Id);
                heard.Add(def.When);
                if (def.Body.Contains("{year}"))
                {
                    StringAssert.Contains(item.Past.Year.ToString(), text.Body, def.Id);
                }
                if (def.Body.Contains("{was}"))
                {
                    StringAssert.Contains(TestFiles.Data.GetClub(item.Past.ClubId).Name, text.Body, def.Id);
                }
                if (def.Body.Contains("{them}"))
                {
                    StringAssert.Contains(TestFiles.Data.GetClub(item.Past.OtherClubId).Name, text.Body, def.Id);
                }
                if (def.Body.Contains("{who}"))
                {
                    StringAssert.Contains("Nome Daquele Dia", text.Body, def.Id);
                }
            }
            CollectionAssert.AreEquivalent(Triggers.Keys, heard);
            Assert.IsTrue(noted);
        }

        [Test]
        public void NothingOfThisYear_AndNothingStillInTheBox_IsTold()
        {
            Career career = InSeason(6);
            career.State.Memories.Clear();
            career.State.Memories.Add(Of(career, MemoryKind.Title, career.State.Year));
            for (ulong day = 0; day < 200; day++)
            {
                Assert.IsNull(Draw(career, day).Past);
            }

            career.State.Memories.Add(Of(career, MemoryKind.Title, career.State.Year - 1));
            ulong found = 0;
            while (Draw(career, found).Past == null)
            {
                found++;
            }
            // the message stays: the same memory is not told again
            InboxItem told = career.State.Inbox.Single();
            for (ulong day = found + 1; day < found + 100; day++)
            {
                career.State.Date = career.State.SeasonStart + (int)day;
                career.DrawEvent(SeedTree.Stream(1, 41, 1, career.State.Date, 0, 0), new List<int>());
            }
            Assert.AreEqual(1, career.State.Inbox.Count(i => i.Past != null));
            Assert.AreSame(told, career.State.Inbox.First(i => i.Past != null));
        }

        [Test]
        public void ADrawnGroupGame_IsNeitherAWinNorALoss()
        {
            Career career = NewCareer();
            int club = career.State.ClubId;
            var game = new Fixture
            {
                Cup = Cup.Continental, Round = 1, Date = career.State.Date + 5, Home = club,
                Away = career.State.Divisions[0].ClubIds[0],
            };
            career.State.Cups.Add(new CupState { Cup = Cup.Continental, State = "", Alive = new[] { club }, Ties = new[] { game } });

            Assert.IsTrue(career.Triggered("ContinentSoon"));
            Assert.IsFalse(career.Triggered("CupLost"));

            career.State.Date = game.Date + 1;
            game.HomeGoals = game.AwayGoals = 1;
            Assert.IsFalse(career.Triggered("ContinentSoon"));
            Assert.IsFalse(career.Triggered("ContinentWon"));
            Assert.IsFalse(career.Triggered("ContinentLost"));
            game.AwayGoals = 0;
            Assert.IsTrue(career.Triggered("ContinentWon"));
            game.AwayGoals = 2;
            Assert.IsTrue(career.Triggered("ContinentLost"));
        }
    }
}
