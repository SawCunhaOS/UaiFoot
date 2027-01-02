using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    /// <summary>The other clubs: they fill what is missing and do not spend what they do not have.</summary>
    public class MarketAiTests
    {
        private const int Club = 52;

        private static Career NewCareer(ulong seed = 1) => TestFiles.NewCareer(seed, Club);

        private static MarketRules Rules => TestFiles.Content.Market;

        private static bool Keeper(Career career, int id) => career.Data.GetPlayer(id).NaturalPosition == Position.Gol;

        private static int[] Others(Career career) =>
            career.State.Divisions.SelectMany(d => d.ClubIds).Where(c => c != Club).OrderBy(c => c).ToArray();

        /// <summary>The market days of both windows, with the rounds paid but not played; the deals, by window.</summary>
        private static List<List<Deal>> Year(Career career)
        {
            var windows = new List<List<Deal>>();
            var seen = new HashSet<Deal>(career.State.Deals);
            bool open = false;
            int last = career.State.Divisions[2].Fixtures.Max(f => f.Date);
            while (career.State.Date <= last)
            {
                if (career.Window.Open)
                {
                    if (!open)
                    {
                        windows.Add(new List<Deal>());
                    }
                    career.RunMarketDay();
                    foreach (Deal deal in career.State.Deals.Where(d => seen.Add(d)))
                    {
                        windows.Last().Add(deal);
                        if (deal.Kind == DealKind.Transfer && deal.To != Club)
                        {
                            Assert.GreaterOrEqual(career.State.Clubs.First(c => c.Id == deal.To).Cash,
                                Rules.AiCashRounds * career.WageBill(deal.To), "club " + deal.To);
                        }
                    }
                }
                open = career.Window.Open;
                career.PayRound(career.State.Divisions.SelectMany(d => d.Fixtures)
                    .Where(f => f.Date == career.State.Date)
                    .Select(f => new Fixture { Level = f.Level, Home = f.Home, Away = f.Away, HomeGoals = 1, AwayGoals = 1 })
                    .ToList());
                career.State.Date++;
            }
            return windows;
        }

        [Test]
        public void AClubWithOneGoalkeeper_GetsAnotherOnTheFirstDay()
        {
            Career career = NewCareer();
            int club = Others(career)[0];
            foreach (int id in career.Squad(club).Where(id => Keeper(career, id)).Skip(1).ToList())
            {
                career.Player(id).ClubId = -1;
            }
            career = Career.Resume(TestFiles.Content, career.State);
            Assert.AreEqual(1, career.Squad(club).Count(id => Keeper(career, id)));

            career.RunMarketDay();

            Assert.AreEqual(2, career.Squad(club).Count(id => Keeper(career, id)));
        }

        [Test]
        public void EveryWindow_HasDeals_AndNobodyTouchesTheUsersSquad()
        {
            var counts = new List<int>();
            for (ulong seed = 1; seed <= 20; seed++)
            {
                Career career = NewCareer(seed);
                int[] mine = career.Squad(Club).ToArray();

                List<List<Deal>> windows = Year(career);

                Assert.AreEqual(2, windows.Count);
                counts.AddRange(windows.Select(w => w.Count));
                CollectionAssert.AreEqual(mine, career.Squad(Club));
                foreach (int club in Others(career))
                {
                    Assert.That(career.Squad(club).Count, Is.InRange(Rules.SquadMin, Rules.SquadMax));
                    Assert.GreaterOrEqual(career.Squad(club).Count(id => Keeper(career, id)), Rules.KeeperMin);
                }
            }
            TestContext.Progress.WriteLine("Deals per window: " + string.Join(" ", counts));
            Assert.That(counts.Min(), Is.GreaterThanOrEqualTo(25));
            Assert.That(counts.Max(), Is.LessThanOrEqualTo(80));
        }

        [Test]
        public void TheSameSeed_MakesTheSameDeals()
        {
            string Deals()
            {
                Career career = NewCareer(3);
                return string.Join(";", Year(career).SelectMany(w => w)
                    .Select(d => $"{d.Date}:{d.PlayerId}:{d.From}:{d.To}:{d.Price}"));
            }

            Assert.AreEqual(Deals(), Deals());
        }

        [Test]
        public void AYearOfMarketDays_IsQuick()
        {
            Career career = NewCareer();
            var watch = Stopwatch.StartNew();

            Year(career);

            TestContext.Progress.WriteLine("A year of market days: " + watch.ElapsedMilliseconds + " ms");
            // the budget is 1 s; the margin is for a busy machine running the tests in parallel
            Assert.Less(watch.ElapsedMilliseconds, 3000);
        }
    }
}
