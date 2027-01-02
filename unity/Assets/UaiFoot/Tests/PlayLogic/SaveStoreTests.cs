using System;
using System.IO;
using NUnit.Framework;
using UaiFoot.Core;
using UaiFoot.Game;

namespace UaiFoot.Tests
{
    public class SaveStoreTests
    {
        private static SeasonContent content;

        private string folder;
        private SaveStore store;

        private static SeasonContent Content
        {
            get
            {
                if (content != null)
                    return content;
                var dir = new DirectoryInfo(Directory.GetCurrentDirectory());
                while (dir != null)
                {
                    string data = Path.Combine(dir.FullName, "Assets/UaiFoot/Resources/Data");
                    if (Directory.Exists(data))
                    {
                        string Read(string name) => File.ReadAllText(Path.Combine(data, name));
                        return content = SeasonContent.Parse(Read("friendly.json"), Read("season.json"), Read("events.json"),
                            Read("season-tuning.json"));
                    }
                    dir = dir.Parent;
                }
                throw new DirectoryNotFoundException("Assets/UaiFoot/Resources/Data");
            }
        }

        [SetUp]
        public void CreateFolder()
        {
            folder = Path.Combine(Path.GetTempPath(), "uaifoot-saves-" + Guid.NewGuid().ToString("N"));
            store = new SaveStore(folder);
        }

        [TearDown]
        public void RemoveFolder()
        {
            if (Directory.Exists(folder))
                Directory.Delete(folder, true);
        }

        private static Career NewCareer(string coach) => Career.Start(Content, 5, coach, Content.Divisions[2].ClubIds[0]);

        private string File1(string suffix = "") => Path.Combine(folder, "slot1.sav" + suffix);

        private string Coach(out bool fromBackup)
        {
            Assert.AreEqual(LoadError.None, store.Load(1, out CareerState state, out fromBackup));
            return state.CoachName;
        }

        [Test]
        public void SavedCareer_ComesBack_WithItsSummary()
        {
            Career career = NewCareer("Ana");

            Assert.IsTrue(store.Save(1, career));

            Assert.AreEqual("Ana", Coach(out bool fromBackup));
            Assert.IsFalse(fromBackup);
            Assert.AreEqual(LoadError.None, store.Summary(1, out SaveSummary summary, out _));
            Assert.AreEqual(career.State.ClubId, summary.ClubId);
            Assert.AreEqual(3, summary.Level);
            Assert.AreEqual(1, summary.Round);
            Assert.That(summary.Position, Is.InRange(1, 20));
        }

        [Test]
        public void DamagedFile_OpensTheBackup()
        {
            store.Save(1, NewCareer("Ana"));
            store.Save(1, NewCareer("Bia"));
            byte[] bytes = File.ReadAllBytes(File1());
            bytes[bytes.Length / 2] ^= 1;
            File.WriteAllBytes(File1(), bytes);

            Assert.AreEqual("Ana", Coach(out bool fromBackup));
            Assert.IsTrue(fromBackup);
            Assert.AreEqual(LoadError.None, store.Summary(1, out SaveSummary summary, out fromBackup));
            Assert.AreEqual("Ana", summary.CoachName);
            Assert.IsTrue(fromBackup);
        }

        [Test]
        public void MissingFile_OpensTheBackup()
        {
            store.Save(1, NewCareer("Ana"));
            store.Save(1, NewCareer("Bia"));
            File.Delete(File1());

            Assert.AreEqual("Ana", Coach(out bool fromBackup));
            Assert.IsTrue(fromBackup);
        }

        [Test]
        public void SavingOverADamagedFile_SetsItAside_AndKeepsTheGoodBackup()
        {
            store.Save(1, NewCareer("Ana"));
            store.Save(1, NewCareer("Bia"));
            byte[] junk = { 1, 2, 3 };
            File.WriteAllBytes(File1(), junk);

            Assert.IsTrue(store.Save(1, NewCareer("Caio")));
            File.WriteAllBytes(File1(), junk);
            Assert.IsTrue(store.Save(1, NewCareer("Duda")));

            CollectionAssert.AreEqual(junk, File.ReadAllBytes(File1(".bad")));
            CollectionAssert.AreEqual(junk, File.ReadAllBytes(File1(".bad2")));
            Assert.AreEqual("Duda", Coach(out _));
            File.Delete(File1());
            Assert.AreEqual("Ana", Coach(out _));
        }

        [Test]
        public void RefusedWrite_ReturnsFalse_AndKeepsThePreviousFile()
        {
            store.Save(1, NewCareer("Ana"));
            // a folder where the temporary file goes: the disk says no, even to an administrator
            Directory.CreateDirectory(File1(".tmp"));

            Assert.IsFalse(store.Save(1, NewCareer("Bia")));

            Assert.AreEqual("Ana", Coach(out bool fromBackup));
            Assert.IsFalse(fromBackup);
        }

        [Test]
        public void NothingReadable_SaysWhy_AndDeletesNothing()
        {
            Assert.AreEqual(LoadError.Empty, store.Load(1, out CareerState state, out _));
            Assert.IsNull(state);
            Directory.CreateDirectory(folder);
            File.WriteAllBytes(File1(), new byte[] { 9, 9, 9 });

            Assert.AreEqual(LoadError.Damaged, store.Load(1, out state, out bool fromBackup));

            Assert.IsNull(state);
            Assert.IsFalse(fromBackup);
            Assert.IsTrue(File.Exists(File1()));
        }

        [Test]
        public void Delete_EmptiesTheSlot()
        {
            store.Save(1, NewCareer("Ana"));
            store.Save(1, NewCareer("Bia"));

            store.Delete(1);

            Assert.AreEqual(LoadError.Empty, store.Load(1, out _, out _));
        }

        private static Career EndedCareer()
        {
            Career career = NewCareer("Ana");
            foreach (int year in new[] { 2027, 2028 })
            {
                career.State.History.Add(new SeasonRecord
                {
                    Year = year, ClubId = career.State.ClubId, Level = 3, Position = 1, Champion = year == 2028,
                });
            }
            career.State.Phase = CareerPhase.Retired;
            return career;
        }

        [Test]
        public void AnEndedCareer_SaysItsYearsAndCups_AndIsNotContinued()
        {
            store.Save(1, EndedCareer());
            store.Save(2, NewCareer("Bia"));

            Assert.AreEqual(LoadError.None, store.Summary(1, out SaveSummary ended, out _));
            Assert.IsTrue(ended.Retired);
            Assert.AreEqual(2027, ended.FirstYear);
            Assert.AreEqual(2028, ended.Year);
            Assert.AreEqual(1, ended.Titles);
            Assert.AreEqual(2, store.Newest(1, out SaveSummary newest));
            Assert.AreEqual("Bia", newest.CoachName);
        }

        [Test]
        public void WithEveryCareerEnded_ThereIsNothingToContinue()
        {
            for (int slot = 1; slot <= SaveStore.Slots; slot++)
                store.Save(slot, EndedCareer());

            Assert.AreEqual(-1, store.Newest(2, out SaveSummary summary));
            Assert.IsNull(summary);
        }

        [Test]
        public void SlotOutOfRange_IsAProgrammingError()
        {
            Assert.Throws<ArgumentOutOfRangeException>(() => store.Load(4, out _, out _));
        }
    }
}
