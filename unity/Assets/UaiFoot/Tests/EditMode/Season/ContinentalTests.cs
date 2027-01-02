using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class ContinentalTests
    {
        private static readonly string[] Leagues = { "argental", "paraqui", "uruvia" };

        private static Career NewCareer(ulong seed, int club = 0) =>
            Career.Start(TestFiles.Everything, seed, "Téc. Uai", TestFiles.Everything.Divisions[0].ClubIds[club]);

        /// <summary>The cups of a year as if the club had won the national one the year before.</summary>
        private static void GiveAPlace(Career career, int clubId)
        {
            career.FindCup(Cup.National).ChampionId = clubId;
            Assert.Contains(clubId, career.ContinentalPlaces());
            career.BuildCups();
        }

        private static void AssertDraw(Career career, int[] places)
        {
            CupState cup = career.FindCup(Cup.Continental);
            Assert.AreEqual(16, cup.Groups.Distinct().Count());
            CollectionAssert.AreEquivalent(places, cup.Groups.Where(id => !career.IsForeign(id)));
            for (int g = 0; g < 4; g++)
            {
                IReadOnlyList<int> group = career.Group(g);
                CollectionAssert.AreEquivalent(Leagues, group.Where(career.IsForeign).Select(career.ForeignLeague));
                Assert.IsTrue(group.All(id => career.ContinentalGroupOf(id) == g));
                // three rounds, each club once in each, every pair once
                var games = cup.Ties.Where(f => group.Contains(f.Home)).ToList();
                Assert.AreEqual(6, games.Select(f => (System.Math.Min(f.Home, f.Away), System.Math.Max(f.Home, f.Away)))
                    .Distinct().Count());
                for (int round = 1; round <= 3; round++)
                {
                    CollectionAssert.AreEquivalent(group,
                        games.Where(f => f.Round == round).SelectMany(f => new[] { f.Home, f.Away }));
                }
            }
            Assert.AreEqual(24, cup.Ties.Length);
            CollectionAssert.AreEqual(Enumerable.Range(career.State.Year * 1000 + 800, 24), cup.Ties.Select(f => f.Id));
            Assert.AreEqual(1, cup.Phase);
        }

        [Test]
        public void TheFirstYear_HasNoContinentalCup()
        {
            Career career = NewCareer(1);

            Assert.IsNull(career.FindCup(Cup.Continental));
            Assert.IsNotNull(career.FindCup(Cup.State));
            Assert.AreEqual(0, career.Group(0).Count);
            Assert.AreEqual(-1, career.ContinentalGroupOf(career.State.ClubId));
        }

        [Test]
        public void ARepeatedCupChampion_LetsTheFourthIn()
        {
            Career career = NewCareer(2);
            int[] table = career.Table(1).Select(r => r.ClubId).ToArray();

            career.FindCup(Cup.National).ChampionId = table[1];
            CollectionAssert.AreEqual(table.Take(4), career.ContinentalPlaces());
            career.FindCup(Cup.National).ChampionId = table[9];
            CollectionAssert.AreEqual(new[] { table[0], table[1], table[2], table[9] }, career.ContinentalPlaces());
            career.FindCup(Cup.National).ChampionId = -1;
            Assert.IsNull(career.ContinentalPlaces());
        }

        [Test]
        public void ThreeHundredYears_OfDraws_AndThirtyToTheChampion()
        {
            Career career = NewCareer(3);
            int first = career.State.Year, opening = career.State.Date;
            var drawnGames = 0;
            var champions = new HashSet<int>();
            for (int i = 0; i < 300; i++)
            {
                career.State.Year = first + i;
                career.State.Date = opening + i * 365;
                career.State.Cups = new List<CupState>
                {
                    new CupState { Cup = Cup.National, State = "", ChampionId = career.State.Divisions[1].ClubIds[i % 20] },
                };
                int[] places = career.ContinentalPlaces();
                career.State.Cups.Clear();
                career.BuildContinental();
                AssertDraw(career, places);
                if (i % 10 != 0)
                {
                    continue;
                }

                career.FinishCups();

                CupState cup = career.FindCup(Cup.Continental);
                Assert.AreEqual(27, cup.Ties.Length);
                Assert.IsTrue(cup.Ties.All(f => f.Played));
                CollectionAssert.AreEqual(Enumerable.Range(career.State.Year * 1000 + 800, 27), cup.Ties.Select(f => f.Id));
                foreach (Fixture f in cup.Ties)
                {
                    // only a group game may end level
                    Assert.AreEqual(f.Round <= 3 && f.HomeGoals == f.AwayGoals, f.Winner < 0);
                    Assert.IsTrue(f.Round > 3 || (f.HomePens < 0 && !f.ExtraTime));
                    drawnGames += f.Winner < 0 ? 1 : 0;
                }
                int[] firsts = Enumerable.Range(0, 4).Select(g => career.GroupTable(g)[0].ClubId).ToArray();
                Fixture[] semis = cup.Ties.Where(f => f.Round == 4).ToArray();
                CollectionAssert.AreEquivalent(new[] { firsts[0], firsts[2] }, new[] { semis[0].Home, semis[0].Away });
                CollectionAssert.AreEquivalent(new[] { firsts[1], firsts[3] }, new[] { semis[1].Home, semis[1].Away });
                Assert.AreEqual(cup.Ties[26].Winner, cup.ChampionId);
                CollectionAssert.AreEqual(new[] { cup.ChampionId }, cup.Alive);
                champions.Add(cup.ChampionId);
            }
            Assert.Greater(drawnGames, 0);
            Assert.Greater(champions.Count, 5);
        }

        [Test]
        public void TheUsersClub_InTheGroups_GoesThroughOnlyAsFirst()
        {
            bool wentThrough = false, fellOut = false;
            for (ulong seed = 1; seed <= 12 && !(wentThrough && fellOut); seed++)
            {
                Career career = NewCareer(seed);
                int club = career.State.ClubId;
                GiveAPlace(career, club);
                Assert.IsNull(career.FindCup(Cup.State), "who plays the continental cup has no state cup");
                Assert.IsTrue(career.State.DrawDue);
                Assert.AreEqual(1, career.UserTie(Cup.Continental).Round);

                var reports = new List<RoundReport>();
                for (int day = 0; day < 200 && reports.Count < 3 && career.State.ClubId == club; day++)
                {
                    if (career.State.Phase == CareerPhase.Unemployed || career.AdvanceDay() != AdvanceStop.MatchDay)
                    {
                        continue;
                    }
                    RoundReport report = SeasonPlay.Round(career);
                    if (report.UserFixture.Cup == Cup.Continental)
                    {
                        reports.Add(report);
                    }
                }
                if (reports.Count < 3)
                {
                    continue;
                }

                for (int r = 0; r < 3; r++)
                {
                    Assert.AreEqual(r < 2, reports[r].InGroup);
                    Assert.That(reports[r].GroupPosition, Is.InRange(1, 4));
                    Assert.IsTrue(r == 2 || !reports[r].Through);
                }
                bool first = career.GroupTable(career.ContinentalGroupOf(club))[0].ClubId == club;
                Assert.AreEqual(first, reports[2].Through);
                Assert.AreEqual(first, career.AliveIn(Cup.Continental));
                List<CupRecord> records = career.State.CupHistory.Where(c => c.Cup == Cup.Continental).ToList();
                if (first)
                {
                    wentThrough = true;
                    Assert.AreEqual(0, records.Count);
                    Assert.AreEqual(4, career.UserTie(Cup.Continental).Round);
                }
                else
                {
                    fellOut = true;
                    Assert.AreEqual(3, records.Single().Phase);
                }
            }
            Assert.IsTrue(wentThrough && fellOut, $"through {wentThrough}, out {fellOut}");
        }

        [Test]
        public void TheSecondYear_HasTheContinentalCup_AndKeepsTheOthers()
        {
            Career career = NewCareer(4);
            SeasonPlay.ToTheEnd(career);
            if (career.State.ClubId < 0)
            {
                career.AcceptOffer(career.Offers[0].ClubId);
            }
            int champion = career.FindCup(Cup.National).ChampionId;
            int[] top = career.Table(1).Take(3).Select(r => r.ClubId).ToArray();

            career.StartNextSeason();

            CupState cup = career.FindCup(Cup.Continental);
            Assert.IsNotNull(cup);
            int[] places = cup.Groups.Where(id => !career.IsForeign(id)).ToArray();
            CollectionAssert.IsSubsetOf(top, places);
            if (!top.Contains(champion))
            {
                Assert.Contains(champion, places);
            }
            AssertDraw(career, places);
            Assert.IsNotNull(career.FindCup(Cup.National));
            Assert.AreEqual(places.Contains(career.State.ClubId), career.FindCup(Cup.State) == null);
        }

        [Test]
        public void AClubFromAbroad_PlaysWithTheStrengthOfItsRank_AndTheDataStays()
        {
            Career career = NewCareer(5);
            SeasonContent content = TestFiles.Everything;
            Club foreign = content.Base.Clubs.Where(c => c.Slug.StartsWith("ext-paraqui-"))
                .OrderByDescending(c => c.Strength).ThenBy(c => c.Id).Skip(7).First();
            int[] origin = content.Base.GetPlayer(foreign.DefaultLineup.Starters[5].PlayerId).Attributes;
            int[] before = (int[])origin.Clone();

            int[] boosted = career.ForeignAttributes(foreign.Id, origin);

            // the eighth of its league plays as a 59
            int bonus = 59 - foreign.Strength;
            CollectionAssert.AreEqual(before.Select(a => System.Math.Max(0, System.Math.Min(100, a + bonus))), boosted);
            CollectionAssert.AreEqual(before, origin);
            Assert.AreSame(boosted, career.ForeignAttributes(foreign.Id, origin));
            // as good as a club of the first division
            Assert.AreEqual(0, career.StepsAbove(foreign.Id));
        }

        [Test]
        public void ThreeSeasons_Twice_OneBackwards_SaveTheSameBytes()
        {
            byte[] Play(bool backwards)
            {
                Career career = NewCareer(6);
                career.SimulateBackwards = backwards;
                for (int season = 0; season < 3; season++)
                {
                    if (season > 0)
                    {
                        career.StartNextSeason();
                        Assert.IsNotNull(career.FindCup(Cup.Continental));
                    }
                    SeasonPlay.ToTheEnd(career);
                    if (career.State.ClubId < 0)
                    {
                        career.AcceptOffer(career.Offers[0].ClubId);
                    }
                }
                Assert.GreaterOrEqual(career.FindCup(Cup.Continental).ChampionId, 0);
                return SaveCodec.Write(career.State, new SaveSummary { CoachName = "Téc. Uai" });
            }

            CollectionAssert.AreEqual(Play(false), Play(true));
        }
    }
}
