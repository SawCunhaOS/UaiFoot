using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class SponsorTests
    {
        private static Career New(ulong seed = 5) =>
            Career.Start(TestFiles.WithClub, seed, "Téc. Uai", TestFiles.WithClub.Divisions[2].ClubIds[0]);

        private static SponsorDeal Sign(Career career, SponsorKind kind, Demand demand, int target = 0)
        {
            career.State.Sponsor = new SponsorDeal
            {
                PerRound = 36, Kind = kind, Demand = demand, Target = target, LastYear = career.State.Year,
            };
            career.State.SponsorOffers.Clear();
            return career.State.Sponsor;
        }

        private static Fixture Home(Career career, int round, int goals, int against, int reds = 0) => new Fixture
        {
            Level = 3, Round = round, Home = career.State.ClubId, Away = career.State.Divisions[2].ClubIds[1],
            HomeGoals = goals, AwayGoals = against, HomeReds = reds,
        };

        private static void Tick(Career career, Fixture fixture, FriendlyMatch match = null) =>
            career.TickSponsor(fixture, match, new RoundReport());

        private static void LastRound(Career career)
        {
            foreach (DivisionState division in career.State.Divisions)
            {
                foreach (Fixture f in division.Fixtures)
                {
                    f.HomeGoals = f.AwayGoals = 0;
                }
            }
        }

        [Test]
        public void TheFirstDay_BringsOneOfferOfEachKind()
        {
            Career career = New();

            CollectionAssert.AreEqual(new[] { SponsorKind.Calm, SponsorKind.Goal, SponsorKind.Bold },
                career.State.SponsorOffers.Select(o => o.Kind));
            Assert.AreEqual(3, career.State.SponsorOffers.Select(o => o.Brand).Distinct().Count());
            CollectionAssert.AreEqual(new[] { 15, 24, 36 }, career.State.SponsorOffers.Select(o => o.PerRound));
            Assert.AreEqual(Demand.None, career.State.SponsorOffers[0].Demand);
            Assert.AreNotEqual(Demand.None, career.State.SponsorOffers[1].Demand);
            Assert.AreNotEqual(Demand.None, career.State.SponsorOffers[2].Demand);
            Assert.AreEqual(2, career.State.OffersUntilRound);
        }

        [Test]
        public void Signing_KeepsOneAndPaysEveryRound()
        {
            Career career = New();
            int brand = career.State.SponsorOffers[0].Brand, cash = career.Cash;

            Assert.IsTrue(career.SignSponsor(0).Ok);
            Assert.AreEqual(brand, career.State.Sponsor.Brand);
            Assert.AreEqual(0, career.State.SponsorOffers.Count);
            Assert.IsFalse(career.SignSponsor(0).Ok);

            var report = new RoundReport();
            career.TickSponsor(Home(career, 1, 0, 0), null, report);

            Assert.AreEqual(15, report.Sponsor);
            Assert.AreEqual(cash + 15, career.Cash);
        }

        [Test]
        public void UnansweredOffers_LeaveAfterTwoRounds_AndComeBackAtTheTalk()
        {
            Career career = New();

            Tick(career, Home(career, 1, 0, 0));
            Assert.AreEqual(3, career.State.SponsorOffers.Count);
            Tick(career, Home(career, 2, 0, 0));
            Assert.AreEqual(0, career.State.SponsorOffers.Count);
            Tick(career, Home(career, 4, 0, 0));
            Assert.AreEqual(3, career.State.SponsorOffers.Count);
            Assert.AreEqual(TalkTopic.Sponsor, career.Talk);
        }

        [Test]
        public void Position_IsJudgedAtRoundTen()
        {
            Career met = New();
            Sign(met, SponsorKind.Goal, Demand.PositionByRound10, 20);
            Tick(met, Home(met, 9, 0, 0));
            Assert.IsFalse(met.State.Sponsor.Met);
            Tick(met, Home(met, 10, 0, 0));
            Assert.IsTrue(met.State.Sponsor.Met);

            Career failed = New();
            Sign(failed, SponsorKind.Goal, Demand.PositionByRound10, 0);
            Tick(failed, Home(failed, 10, 0, 0));
            Assert.IsTrue(failed.State.Sponsor.Failed);
            var report = new RoundReport();
            failed.TickSponsor(Home(failed, 11, 0, 0), null, report);
            Assert.AreEqual(18, report.Sponsor, "half from then on");
        }

        [Test]
        public void ThreeWins_MustComeInARow()
        {
            Career met = New();
            Sign(met, SponsorKind.Bold, Demand.ThreeWinsInARow);
            foreach (int goals in new[] { 1, 1, 0, 1, 1, 1 })
            {
                Tick(met, Home(met, 1, goals, 0));
            }
            Assert.IsTrue(met.State.Sponsor.Met);
            Assert.AreEqual((3, 3, "Vencer 3 seguidas."), met.SponsorProgress);

            Career failed = New();
            Sign(failed, SponsorKind.Bold, Demand.ThreeWinsInARow);
            int board = failed.State.Board;
            LastRound(failed);
            Tick(failed, Home(failed, 19, 0, 0));

            Assert.IsNull(failed.State.Sponsor, "the bold one leaves");
            Assert.AreEqual(board - 4, failed.State.Board);
        }

        [Test]
        public void TwentyGoals_AreCountedInTheTable()
        {
            Career met = New();
            Sign(met, SponsorKind.Bold, Demand.TwentyGoalsByRound12);
            Fixture first = met.State.Divisions[2].Fixtures.First(f => f.Home == met.State.ClubId);
            first.HomeGoals = 20;
            first.AwayGoals = 0;
            Tick(met, Home(met, 11, 0, 0));
            Assert.IsTrue(met.State.Sponsor.Met);

            Career failed = New();
            Sign(failed, SponsorKind.Bold, Demand.TwentyGoalsByRound12);
            Tick(failed, Home(failed, 12, 0, 0));
            Assert.IsNull(failed.State.Sponsor);
        }

        [Test]
        public void AttackAtHome_CountsTheStartingPosture()
        {
            Career met = New();
            Sign(met, SponsorKind.Goal, Demand.AttackAtHome);
            met.State.Lineup.Posture = Posture.Ofensiva;
            for (int round = 1; round <= 3; round++)
            {
                Tick(met, Home(met, round, 0, 0));
            }
            Assert.IsTrue(met.State.Sponsor.Met);

            Career failed = New();
            Sign(failed, SponsorKind.Goal, Demand.AttackAtHome);
            failed.State.Lineup.Posture = Posture.Equilibrada;
            Tick(failed, Home(failed, 1, 0, 0));
            Assert.AreEqual(0, failed.State.Sponsor.Progress);
            LastRound(failed);
            Tick(failed, Home(failed, 19, 0, 0));
            Assert.IsTrue(failed.State.Sponsor.Failed);
        }

        [Test]
        public void Homegrown_NeedsFiveMatchesWithOneOfTheHouse()
        {
            Career career = New();
            FriendlyMatch match = null;
            SeasonDay.Live(career, null);
            while (career.NextFixture != null && match == null)
            {
                if (career.AdvanceDay() == AdvanceStop.MatchDay)
                {
                    match = SeasonPlay.Finish(career.CreateUserMatch());
                }
            }
            Sign(career, SponsorKind.Goal, Demand.HomegrownFive);
            foreach (PlayerState p in career.State.Players)
            {
                p.Homegrown = p.ClubId == career.State.ClubId && match.Live.State.Performances.ContainsKey(p.Id);
            }
            for (int round = 1; round <= 5; round++)
            {
                Tick(career, Home(career, round, 0, 0), match);
            }
            Assert.IsTrue(career.State.Sponsor.Met);

            Sign(career, SponsorKind.Goal, Demand.HomegrownFive);
            foreach (PlayerState p in career.State.Players)
            {
                p.Homegrown = false;
            }
            Tick(career, Home(career, 6, 0, 0), match);
            Assert.AreEqual(0, career.State.Sponsor.Progress);
            LastRound(career);
            Tick(career, Home(career, 19, 0, 0), match);
            Assert.IsTrue(career.State.Sponsor.Failed);
        }

        [Test]
        public void NoRed_IsFiveCleanRounds()
        {
            Career met = New();
            Sign(met, SponsorKind.Goal, Demand.NoRedFiveRounds);
            for (int round = 1; round <= 5; round++)
            {
                Tick(met, Home(met, round, 0, 0));
            }
            Assert.IsTrue(met.State.Sponsor.Met);

            Career failed = New();
            Sign(failed, SponsorKind.Goal, Demand.NoRedFiveRounds);
            Tick(failed, Home(failed, 1, 0, 0, 1));
            Assert.IsTrue(failed.State.Sponsor.Failed);
        }

        [Test]
        public void CupPhaseOne_FollowsTheNationalTie()
        {
            foreach (bool through in new[] { true, false })
            {
                Career career = New();
                Sign(career, SponsorKind.Goal, Demand.CupPhaseOne);
                Tick(career, Home(career, 1, 0, 0));
                Assert.IsFalse(career.State.Sponsor.Met || career.State.Sponsor.Failed, "not drawn yet");

                career.DrawNational();
                Fixture tie = career.UserTie(Cup.National);
                bool home = tie.Home == career.State.ClubId;
                tie.HomeGoals = home == through ? 2 : 0;
                tie.AwayGoals = home == through ? 0 : 2;
                Tick(career, Home(career, 2, 0, 0));

                Assert.AreEqual(through, career.State.Sponsor.Met);
                Assert.AreEqual(!through, career.State.Sponsor.Failed);
            }
        }

        [Test]
        public void Cida_LiftsTheSquad()
        {
            Career career = New();
            career.State.SponsorOffers[0].Brand = 7;
            PlayerState man = career.State.Players.First(p => p.ClubId == career.State.ClubId);
            int morale = man.Morale;

            career.SignSponsor(0);

            Assert.AreEqual(morale + 2, man.Morale);
        }
    }
}
