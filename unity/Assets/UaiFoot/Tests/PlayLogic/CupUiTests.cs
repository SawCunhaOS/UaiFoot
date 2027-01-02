using System;
using System.Linq;
using NUnit.Framework;
using UaiFoot.Core;
using UaiFoot.Game;

namespace UaiFoot.Tests
{
    public class CupUiTests
    {
        [Test]
        public void TheScoreSaysThePenaltiesWhenThereWereAny()
        {
            Assert.That(CupUi.Score(new Fixture { HomeGoals = 2, AwayGoals = 1 }), Is.EqualTo("2 x 1"));
            Assert.That(CupUi.Score(new Fixture { HomeGoals = 1, AwayGoals = 1, HomePens = 5, AwayPens = 4 }),
                Is.EqualTo("1 x 1 (5 x 4 pên.)"));
            Assert.That(CupUi.Score(new Fixture()), Is.EqualTo("x"));
        }

        [Test]
        public void TheDivisionsApartAreSaidFromMySide()
        {
            Career career = Career.Start(SeasonFiles.Content, 7, "Teste",
                Career.OpeningOffers(SeasonFiles.Content, 7)[0].ClubId);
            int level = career.LevelOf(career.State.ClubId);
            Assert.That(level, Is.EqualTo(3));

            Assert.That(CupUi.Steps(career, career.State.Divisions[1].ClubIds[0]), Is.EqualTo("Uma divisão acima"));
            Assert.That(CupUi.Steps(career, career.State.Divisions[0].ClubIds[0]), Is.EqualTo("Duas divisões acima"));
            Assert.That(CupUi.Steps(career, career.State.ClubId), Is.Null);
        }

        [Test]
        public void ThePhasesHaveShortNames()
        {
            Assert.That(CupUi.Phase(Cup.National, 1), Is.EqualTo("1ª fase"));
            Assert.That(CupUi.Phase(Cup.National, 3), Is.EqualTo("Oitavas"));
            Assert.That(CupUi.Phase(Cup.State, 3), Is.EqualTo("Final"));
        }

        [Test]
        public void TheContinentSaysItsGroupRounds()
        {
            Assert.That(CupUi.Name(Cup.Continental) + " · " + CupUi.Phase(Cup.Continental, 2), Is.EqualTo("Taça do Condor · Grupo, 2ª rodada"));
            Assert.That(CupUi.Phase(Cup.Continental, 4), Is.EqualTo("Semifinal"));
            Assert.That(CupUi.Phase(Cup.Continental, 5), Is.EqualTo("Final"));
            Assert.That(CupUi.GroupName(1), Is.EqualTo("Grupo B"));
        }

        [Test]
        public void TheTwoGamesThatFeedATieStandTogether()
        {
            Fixture Tie(int id, int round, int home, int away) =>
                new Fixture { Id = id, Round = round, Home = home, Away = away, HomeGoals = round < 3 ? 1 : -1, AwayGoals = round < 3 ? 0 : -1 };
            var cup = new CupState
            {
                Cup = Cup.National, Phase = 3,
                Ties = new[]
                {
                    Tie(1, 2, 10, 11), Tie(2, 2, 12, 13), Tie(3, 2, 14, 15), Tie(4, 2, 16, 17),
                    Tie(5, 3, 16, 10), Tie(6, 3, 14, 12),
                },
            };

            Fixture[][] columns = CupUi.Columns(cup, 2, 4);

            Assert.That(columns[0].Select(f => f.Id), Is.EqualTo(new[] { 4, 1, 3, 2 }));
            Assert.That(columns[1].Select(f => f.Id), Is.EqualTo(new[] { 5, 6 }));
            Assert.That(columns[2], Is.Empty);
        }
    }
}
