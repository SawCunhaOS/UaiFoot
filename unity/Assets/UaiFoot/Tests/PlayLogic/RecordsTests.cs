using System.Collections.Generic;
using NUnit.Framework;
using UaiFoot.Core;
using UaiFoot.Game;

namespace UaiFoot.Tests
{
    public sealed class RecordsTests
    {
        private static CareerState State() => new CareerState
        {
            Legends = new List<Legend>(), Memories = new List<Memory>(), Coaches = new List<ExCoach>(),
            Leagues = new List<LeagueSummary>(),
        };

        private static Legend Stay(int player, int club, int apps, int goals = 0, int from = 2027, int to = 2027) =>
            new Legend
            {
                PlayerId = player, ClubId = club, Apps = apps, Goals = goals, FromYear = from, ToYear = to, Name = "P" + player,
            };

        [Test]
        public void MatchesGoalsAndAStartWithTheCoachMakeTheOrder()
        {
            CareerState state = State();
            state.Legends.Add(Stay(1, 10, 40));          // 40
            state.Legends.Add(Stay(2, 10, 20, 12));      // 44
            state.Legends.Add(Stay(3, 10, 30));          // 30 + 20
            state.Memories.Add(new Memory { Kind = MemoryKind.YouthDebut, PlayerId = 3, PlayerName = "P3", Year = 2028 });

            List<Remarkable> wall = CareerRecords.Remarkables(state);

            Assert.That(wall.ConvertAll(r => r.Main.PlayerId), Is.EqualTo(new[] { 3, 2, 1 }));
            Assert.That((wall[0].Why, wall[0].Year), Is.EqualTo((RemarkableWhy.Kid, 2028)));
            Assert.That(wall[1].Why, Is.EqualTo(RemarkableWhy.TopScorer));
            Assert.That(wall[2].Why, Is.EqualTo(RemarkableWhy.MostApps));
        }

        [Test]
        public void TwoStaysAddUpAndTheLongerOneGivesTheShirt()
        {
            CareerState state = State();
            state.Legends.Add(Stay(1, 10, 9, 1, 2027, 2027));
            state.Legends.Add(Stay(1, 20, 12, 2, 2030, 2031));

            Remarkable one = CareerRecords.Remarkables(state)[0];

            Assert.That((one.Apps, one.Goals, one.FromYear, one.ToYear), Is.EqualTo((21, 3, 2027, 2031)));
            Assert.That(one.Main.ClubId, Is.EqualTo(20));
        }

        [Test]
        public void UnderFifteenMatchesStaysOutAndTheWallHoldsEleven()
        {
            CareerState state = State();
            state.Legends.Add(Stay(1, 10, 14));
            Assert.That(CareerRecords.Remarkables(state), Is.Empty);

            for (int player = 2; player < 20; player++)
                state.Legends.Add(Stay(player, 10, 15 + player));
            Assert.That(CareerRecords.Remarkables(state).Count, Is.EqualTo(11));
        }

        [Test]
        public void TheDivisionsAreEmptyBeforeAYearIsClosed()
        {
            CareerState state = State();
            Assert.That(CareerRecords.Divisions(state), Is.Empty);

            state.Leagues.Add(new LeagueSummary { Year = 2027, Level = 1, ChampionId = 4, Points = 80, ScorerGoals = 20, ScorerName = "A" });
            state.Leagues.Add(new LeagueSummary { Year = 2028, Level = 1, ChampionId = 5, Points = 90, ScorerGoals = 15, ScorerName = "B" });
            state.Leagues.Add(new LeagueSummary { Year = 2029, Level = 1, ChampionId = 4, Points = 70, ScorerGoals = 12, ScorerName = "C" });
            DivisionRecords first = CareerRecords.Divisions(state)[0];

            Assert.That((first.MostTitlesClubId, first.MostTitles), Is.EqualTo((4, 2)));
            Assert.That((first.BestPointsClubId, first.BestPoints, first.BestPointsYear), Is.EqualTo((5, 90, 2028)));
            Assert.That((first.ScorerName, first.ScorerGoals, first.ScorerYear), Is.EqualTo(("A", 20, 2027)));
        }

        [Test]
        public void ADrawIsTheDayThePhaseBeforeItWasPlayed()
        {
            var groupGame = new Fixture { Round = 3, Date = 100, HomeGoals = 1, AwayGoals = 0 };
            var semi = new Fixture { Round = 4, Date = 130 };
            var cup = new CupState { Cup = Cup.Continental, Ties = new[] { groupGame, semi } };

            Assert.That(CupUi.DrawnOn(cup, groupGame), Is.EqualTo(0));
            Assert.That(CupUi.DrawnOn(cup, semi), Is.EqualTo(100));
            Assert.That(CupUi.DrawnOn(new CupState { Cup = Cup.National, Ties = new[] { semi } }, new Fixture { Round = 1 }),
                Is.EqualTo(1));
        }
    }
}
