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

        [Test]
        public void ANewFormationAndTheBestTeamKeepTheApproach()
        {
            SquadEditor editor = Editor();
            editor.SetApproach(Approach.LongBall);

            editor.SetFormation("3-5-2");
            Assert.AreEqual(Approach.LongBall, editor.Approach);
            editor.Best();

            Assert.AreEqual(Approach.LongBall, editor.Approach);
            Assert.AreEqual(Approach.LongBall, editor.Choice().Approach);
        }

        [Test]
        public void ConfirmingSavesTheApproachAndNothingBeforeThatDoes()
        {
            SquadEditor editor = Editor();
            Approach before = career.State.Lineup.Approach;
            Approach other = before == Approach.Wings ? Approach.HighPress : Approach.Wings;

            editor.SetApproach(other);

            Assert.IsTrue(editor.Changed);
            Assert.AreEqual(before, career.State.Lineup.Approach);
            Assert.IsTrue(career.SetLineup(editor.Choice()).Ok);
            Assert.AreEqual(other, career.State.Lineup.Approach);
        }

        [Test]
        public void TheLockerRoomShowsThePromisedFirstThenTheMoodAndTheLeadersOnce()
        {
            int promised = squad[4], down = squad[7], up = squad[9];
            foreach (int id in squad)
                career.Player(id).Morale = 55;
            career.Player(down).Morale = 20;
            career.Player(up).Morale = 95;
            career.State.Promises.Add(new Promise { Id = 1, PlayerId = promised, Kind = PromiseKind.Starter, Needed = 2, RoundsLeft = 4 });

            var cast = LockerRoomView.Cast(career, squad);

            Assert.AreEqual(promised, cast[0].Id);
            CollectionAssert.IsSubsetOf(new[] { down, up }, cast.Select(c => c.Id).ToList());
            Assert.IsTrue(squad.Where(id => career.TraitOf(id) == Trait.Leader).All(id => cast.Any(c => c.Id == id)));
            CollectionAssert.AllItemsAreUnique(cast.Select(c => c.Id).ToList());
            Assert.LessOrEqual(cast.Count, 8);
        }

        [Test]
        public void EveryDrawingTheTacticsScreensAskForIsInTheArt()
        {
            string manifest = System.IO.File.ReadAllText(System.IO.Path.Combine(ResourcesFolder(), "UI16/extra/extra16.json"));
            var names = new List<string>
            {
                "locker/focus-physical", "locker/focus-tactical", "locker/focus-rest", "locker/promise-open",
                "locker/promise-due", "locker/prop-dumbbells", "locker/prop-board", "locker/prop-radio",
                "locker/posture-bus", "locker/posture-defensive", "locker/posture-balanced", "locker/posture-offensive",
                "locker/posture-allout", "locker/duel-arrow-on", "locker/duel-arrow-off",
            };
            names.AddRange(((Approach[])System.Enum.GetValues(typeof(Approach))).Select(ApproachUi.Icon));
            names.AddRange(((Trait[])System.Enum.GetValues(typeof(Trait))).Select(PlayerCard.TraitIcon));

            foreach (string name in names)
                StringAssert.Contains("\"" + name + "\"", manifest);
            foreach (string drill in new[] { "physical", "setpiece", "rest" })
                FileAssert.Exists(System.IO.Path.Combine(ResourcesFolder(), "UI16/stage2/training/" + drill + ".png"));
        }

        private static string ResourcesFolder()
        {
            var folder = new System.IO.DirectoryInfo(System.IO.Directory.GetCurrentDirectory());
            while (folder != null && !System.IO.Directory.Exists(System.IO.Path.Combine(folder.FullName, "Assets/UaiFoot")))
                folder = folder.Parent;
            return System.IO.Path.Combine(folder.FullName, "Assets/UaiFoot/Resources");
        }
    }
}
