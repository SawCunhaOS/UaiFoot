using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    /// <summary>The cash of the clubs, by the round.</summary>
    public class MoneyTests
    {
        private const int Club = 52;

        private static Career NewCareer() => TestFiles.NewCareer(1, Club);

        private static MarketRules Rules => TestFiles.Content.Market;

        private static int CashOf(Career career, int club) => career.State.Clubs.First(c => c.Id == club).Cash;

        /// <summary>A Série C match of the club with the wages set to the total given.</summary>
        private static int Round(Career career, bool home, int goalsFor, int goalsAgainst, int wages, int crowd = 50)
        {
            var squad = career.Squad(Club).Select(career.Player).ToList();
            foreach (PlayerState p in squad)
            {
                p.Wage = 0;
            }
            squad[0].Wage = wages;
            career.State.Crowd = crowd;
            int other = career.State.Divisions[2].ClubIds.First(c => c != Club);
            int before = career.Cash;
            career.PayRound(new[]
            {
                new Fixture
                {
                    Level = 3, Home = home ? Club : other, Away = home ? other : Club,
                    HomeGoals = home ? goalsFor : goalsAgainst, AwayGoals = home ? goalsAgainst : goalsFor,
                },
            });
            return career.Cash - before;
        }

        [Test]
        public void NewCareer_HasSixRoundsOfWagesInTheDrawer()
        {
            Career career = NewCareer();

            Assert.Greater(career.WageBill(Club), 0);
            Assert.AreEqual(6 * career.WageBill(Club), career.Cash);
            Assert.AreEqual(career.ExpectedIncome(Club) * 115 / 100, career.MaxWageBill(Club));
        }

        [Test]
        public void EveryClub_StartsInsideTheLimit_AndNearlyAllCanSignSomebody()
        {
            foreach (ulong seed in new ulong[] { 1, 2, 7, 11, 2027 })
            {
                Career career = TestFiles.NewCareer(seed, Club);
                int canSign = 0;
                foreach (DivisionState division in career.State.Divisions)
                {
                    // the man in the middle of the division, in his prime
                    int[] strengths = division.ClubIds.SelectMany(career.Squad).Select(career.StrengthOf)
                        .OrderBy(x => x).ToArray();
                    int typical = strengths[strengths.Length / 2];
                    int wage = MarketMath.Wage(Rules, typical, division.Level);
                    int asking = MarketMath.Asking(Rules, MarketMath.Value(Rules, typical, 25, false), false, false);
                    foreach (int club in division.ClubIds)
                    {
                        int bill = career.WageBill(club), limit = career.MaxWageBill(club);
                        string who = $"seed {seed}, club {club}: {bill} of {limit}";
                        Assert.GreaterOrEqual(bill, limit * 70 / 100, who);
                        Assert.LessOrEqual(bill, limit * 95 / 100, who);
                        canSign += bill + wage <= limit && asking <= CashOf(career, club) ? 1 : 0;
                    }
                }
                Assert.GreaterOrEqual(canSign, 50, "seed " + seed);
            }
        }

        [Test]
        public void HomeWinAndAwayDefeat_MoveTheCashByTheTable()
        {
            Career career = NewCareer();
            int gate = 140 + 28 * System.Math.Max(0, career.Strength(Club) - 62);

            Assert.AreEqual(125 + gate + 30 - 249, Round(career, true, 2, 0, 249));
            Assert.AreEqual(125 - 249, Round(career, false, 0, 1, 249));
            Assert.AreEqual((125, 0, 0, 249), (career.State.LastRound.Tv, career.State.LastRound.Gate,
                career.State.LastRound.WinBonus, career.State.LastRound.Wages));
        }

        [Test]
        public void TheCrowd_MovesTheGateBetweenEightyAndAHundredAndTwentyPercent()
        {
            Career career = NewCareer();
            int gate = 140 + 28 * System.Math.Max(0, career.Strength(Club) - 62);

            Assert.AreEqual(125 + gate * 80 / 100, Round(career, true, 0, 0, 0, 0));
            Assert.AreEqual(125 + gate * 120 / 100, Round(career, true, 0, 0, 0, 100));
        }

        [Test]
        public void RoundsInTheRed_CostTheBoardAndAreCounted()
        {
            Career career = NewCareer();
            career.State.Clubs.First(c => c.Id == Club).Cash = -1;
            int board = career.State.Board;

            for (int i = 0; i < 3; i++)
            {
                Round(career, false, 0, 1, 500);
            }

            Assert.AreEqual((board - 9, 3), (career.State.Board, career.State.RoundsInRed));
            Round(career, true, 1, 0, 0);
            career.State.Clubs.First(c => c.Id == Club).Cash = 100;
            Round(career, true, 1, 0, 0);
            Assert.AreEqual(0, career.State.RoundsInRed);
        }

        [Test]
        public void ASeasonWithoutDeals_CashIsWhatCameInLessWhatWentOut()
        {
            Career career = NewCareer();
            int[] clubs = career.State.Clubs.Select(c => c.Id).ToArray();
            long start = clubs.Sum(c => (long)CashOf(career, c)), wages = 0, income = 0;

            while (career.State.Phase != CareerPhase.SeasonOver && career.State.Phase != CareerPhase.Unemployed)
            {
                career.State.Board = 60;
                if (career.AdvanceDay() != AdvanceStop.MatchDay)
                {
                    continue;
                }
                int date = career.State.Date;
                int crowd = career.State.Crowd;
                Fixture[] today = career.State.Divisions.SelectMany(d => d.Fixtures).Where(f => f.Date == date).ToArray();
                wages += clubs.Sum(c => (long)career.WageBill(c));
                SeasonPlay.Round(career);
                foreach (Fixture f in today)
                {
                    int full = 140 + 28 * System.Math.Max(0, career.Strength(f.Home) - 62);
                    full = full * Rules.GateLevelPercent[f.Level - 1] / 100;
                    income += 2 * Rules.Tv[f.Level - 1] + full * (8000 + 40 * (f.Home == Club ? crowd : 50)) / 10000
                        + (f.HomeGoals == f.AwayGoals ? 0 : Rules.WinBonus[f.Level - 1]);
                }
            }
            for (int level = 1; level <= 3; level++)
            {
                income += Enumerable.Range(1, 20).Sum(p => 25 * (20 - p) * Rules.PrizeLevelPercent[level - 1] / 100);
            }

            Assert.AreEqual(CareerPhase.SeasonOver, career.State.Phase);
            Assert.AreEqual(start + income - wages, clubs.Sum(c => (long)CashOf(career, c)));
        }
    }
}
