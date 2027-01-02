using System;
using System.IO;
using NUnit.Framework;
using UaiFoot.Core;
using UaiFoot.Game;

namespace UaiFoot.Tests
{
    public class SupportTests
    {
        private string folder;
        private SaveStore store;

        [SetUp]
        public void Open()
        {
            folder = Path.Combine(Path.GetTempPath(), "uaifoot-support-" + Guid.NewGuid().ToString("N"));
            store = new SaveStore(folder);
        }

        [TearDown]
        public void Close()
        {
            if (Directory.Exists(folder))
                Directory.Delete(folder, true);
        }

        [Test]
        public void AnExportedSaveComesBackInAnotherSlot()
        {
            Career career = SeasonFiles.OnMatchDay();
            Assert.IsTrue(store.Save(1, career));
            byte[] file = store.Bytes(1);

            Assert.AreEqual(LoadError.None, SaveStore.Check(SeasonFiles.Content, file));
            Assert.IsTrue(store.Import(2, file));

            Assert.AreEqual(LoadError.None, store.Load(2, out CareerState state, out _));
            Assert.AreEqual(career.State.Date, state.Date);
            Assert.AreEqual(career.State.ClubId, state.ClubId);
        }

        [Test]
        public void ABadFileIsRefusedAndTouchesNothing()
        {
            Assert.IsTrue(store.Save(1, SeasonFiles.OnMatchDay()));
            byte[] before = store.Bytes(1);
            byte[] cut = new byte[before.Length / 2];
            Array.Copy(before, cut, cut.Length);
            byte[] flipped = (byte[])before.Clone();
            flipped[flipped.Length / 2] ^= 0xFF;

            foreach (byte[] bad in new[] { null, new byte[0], new byte[] { 1, 2, 3 }, cut, flipped })
            {
                Assert.AreNotEqual(LoadError.None, SaveStore.Check(SeasonFiles.Content, bad));
                Assert.IsFalse(store.Import(1, bad));
            }

            CollectionAssert.AreEqual(before, File.ReadAllBytes(Path.Combine(folder, "slot1.sav")));
            Assert.IsFalse(File.Exists(Path.Combine(folder, "slot1.sav.bak")));
        }

        [Test]
        public void ImportingKeepsWhatWasThereAsTheBackup()
        {
            Career career = SeasonFiles.OnMatchDay();
            Assert.IsTrue(store.Save(1, career));
            byte[] first = store.Bytes(1);

            Assert.IsTrue(store.Import(1, first));

            CollectionAssert.AreEqual(first, File.ReadAllBytes(Path.Combine(folder, "slot1.sav.bak")));
        }

        [Test]
        public void TheReportCarriesTheWordsTheVersionAndTheSave()
        {
            string report = Support.Report("  sumiu o gol  ", "1.2", "PC", new DateTime(2027, 1, 2, 15, 30, 0), null, 2,
                new byte[] { 1, 2, 3 });

            StringAssert.Contains("Versão: 1.2", report);
            StringAssert.Contains("sumiu o gol", report);
            StringAssert.Contains("Save do espaço 2", report);
            StringAssert.Contains("AQID", report);
            StringAssert.DoesNotContain("Último erro", report);
        }
    }
}
