using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;
using UaiFoot.Core;
using UaiFoot.Game;

namespace UaiFoot.Tests
{
    public class SquadEditorTests
    {
        private Career career;
        private IReadOnlyList<int> squad;

        [SetUp]
        public void Start()
        {
            career = Career.Start(SeasonFiles.Content, 7, "Teste", Career.OpeningOffers(SeasonFiles.Content, 7)[0].ClubId);
            squad = SeasonFiles.Content.Squad(career.State.ClubId);
        }

        private SquadEditor Editor() => new SquadEditor(new CareerSquadRules(career), squad, career.State.Lineup);

        private bool Keeper(int id) => career.Data.GetPlayer(id).NaturalPosition == Core.Position.Gol;

        [Test]
        public void SwappingAStarterWithTheBenchExchangesTheirPlaces()
        {
            SquadEditor editor = Editor();
            int starter = editor.Starters[5].PlayerId;
            int reserve = editor.Bench.First(id => !Keeper(id));

            Assert.IsNull(editor.Swap(starter, reserve));

            Assert.AreEqual(5, editor.SlotOf(reserve));
            Assert.AreEqual(-1, editor.SlotOf(starter));
            CollectionAssert.Contains(editor.Bench, starter);
            Assert.IsTrue(editor.Changed);
            Assert.IsTrue(editor.Check().Ok);
        }

        [Test]
        public void SwappingTwoStartersExchangesTheirCells()
        {
            SquadEditor editor = Editor();
            int first = editor.Starters[1].PlayerId, second = editor.Starters[9].PlayerId;

            Assert.IsNull(editor.Swap(first, second));

            Assert.AreEqual(9, editor.SlotOf(first));
            Assert.AreEqual(1, editor.SlotOf(second));
        }

        [Test]
        public void AKeeperAndAnOutfieldPlayerDoNotTradePlaces()
        {
            SquadEditor editor = Editor();
            int keeper = editor.Starters[0].PlayerId, outfield = editor.Starters[3].PlayerId;

            string reason = editor.Swap(keeper, outfield);

            Assert.IsNotEmpty(reason);
            Assert.AreEqual(0, editor.SlotOf(keeper));
            Assert.IsFalse(editor.Changed);
        }

        [Test]
        public void ASuspendedStarterGetsAnAvailableReplacement()
        {
            SquadEditor editor = Editor();
            int starter = editor.Starters[4].PlayerId;
            career.Player(starter).Suspended = 1;

            int replacement = editor.Suggest(starter);

            Assert.GreaterOrEqual(replacement, 0);
            Assert.AreEqual(-1, editor.SlotOf(replacement));
            Assert.IsTrue(career.IsAvailable(replacement));
        }

        [Test]
        public void SwappingOutASuspendedStarterLeavesNobodySuspendedOnTheBench()
        {
            SquadEditor editor = Editor();
            int starter = editor.Starters[4].PlayerId;
            career.Player(starter).Suspended = 1;

            Assert.IsNull(editor.Swap(starter, editor.Suggest(starter)));

            CollectionAssert.DoesNotContain(editor.Bench, starter);
            Assert.IsTrue(editor.Check().Ok);
        }

        [Test]
        public void ChangingTheFormationKeepsTheEleven()
        {
            SquadEditor editor = Editor();
            editor.SetFormation("4-4-2");
            var before = editor.Starters.Select(s => s.PlayerId).OrderBy(id => id).ToList();
            int keeper = editor.Starters[0].PlayerId;

            editor.SetFormation("3-5-2");

            CollectionAssert.AreEqual(before, editor.Starters.Select(s => s.PlayerId).OrderBy(id => id).ToList());
            Assert.AreEqual(keeper, editor.Starters[0].PlayerId);
            Assert.AreEqual("3-5-2", editor.Formation);
            Assert.IsTrue(editor.Check().Ok);
        }
    }
}
