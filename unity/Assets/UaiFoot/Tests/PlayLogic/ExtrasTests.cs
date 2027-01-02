using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;
using UaiFoot.Core;
using UaiFoot.Game;

namespace UaiFoot.Tests
{
    public class ExtrasTests
    {
        [Test]
        public void ThereAreAtMostEightTipsAndOnePerScreen()
        {
            Assert.That(TipBook.Tips.Length, Is.LessThanOrEqualTo(8));
            Assert.That(TipBook.Tips.Select(t => t.Screen).Distinct().Count(), Is.EqualTo(TipBook.Tips.Length));
        }

        // a renamed screen would silently lose its tip
        [Test]
        public void EveryTipNamesAScreenOfTheGame()
        {
            var screens = typeof(ScreenView).Assembly.GetTypes().Select(t => t.Name).ToArray();
            foreach ((string screen, string _) in TipBook.Tips)
                Assert.That(screens, Does.Contain(screen));
        }

        [Test]
        public void ATipComesOnce()
        {
            int tip = TipBook.Next("SquadView", 0);
            Assert.That(tip, Is.GreaterThanOrEqualTo(0));
            Assert.That(TipBook.Next("SquadView", 1 << tip), Is.EqualTo(-1));
            Assert.That(TipBook.Next("HomeView", 0), Is.EqualTo(-1));
        }

        [Test]
        public void RecordsAddTheSpellsAndKeepTheWidestWin()
        {
            var state = new CareerState { Spells = new List<Spell>(), History = new List<SeasonRecord>() };
            state.Spells.Add(new Spell
            {
                ClubId = 1, Games = 3, Wins = 2, BestWinRun = 2, ScorerId = 10, ScorerGoals = 5,
                BestWin = new MatchMark { OpponentId = 4, GoalsFor = 3 },
            });
            state.Spells.Add(new Spell
            {
                ClubId = 2, Games = 4, Wins = 1, BestWinRun = 1, ScorerId = 20, ScorerGoals = 9,
                BestWin = new MatchMark { OpponentId = 5, GoalsFor = 4 },
            });
            state.History.Add(new SeasonRecord { ClubId = 1, Level = 3, Position = 1, Champion = true });
            state.History.Add(new SeasonRecord { ClubId = 2, Level = 2, Position = 9 });

            CareerRecords all = CareerRecords.Of(state), first = CareerRecords.Of(state, 1);

            Assert.That((all.Games, all.Wins, all.BestWinRun, all.Titles), Is.EqualTo((7, 3, 2, 1)));
            Assert.That((all.BestWin.OpponentId, all.ScorerId, all.BestSeason.Level), Is.EqualTo((5, 20, 2)));
            Assert.That((first.Games, first.BestWin.OpponentId, first.BestSeason.Level), Is.EqualTo((3, 4, 3)));
            Assert.That(all.WorstLoss, Is.Null);
        }
    }
}
