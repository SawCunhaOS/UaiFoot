using System;
using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class LongCareerTests
    {
        private static Career NewCareer(ulong seed) =>
            Career.Start(TestFiles.Everything, seed, "Téc. Uai", TestFiles.Everything.Divisions[2].ClubIds[0]);

        private static PlayerState Man(Career career, int index)
        {
            int id = career.Squad(career.State.ClubId)[index];
            return career.State.Players.First(p => p.Id == id);
        }

        // the club's league games get these scores, in order, seen from the club
        private static void Play(Career career, params (int Mine, int Theirs)[] scores)
        {
            int me = career.State.ClubId;
            Fixture[] games = career.State.Divisions[2].Fixtures.Where(f => f.Home == me || f.Away == me)
                .OrderBy(f => f.Date).ToArray();
            for (int i = 0; i < scores.Length; i++)
            {
                bool home = games[i].Home == me;
                games[i].HomeGoals = home ? scores[i].Mine : scores[i].Theirs;
                games[i].AwayGoals = home ? scores[i].Theirs : scores[i].Mine;
            }
            career.State.GamesInCharge += scores.Length;
        }

        private static SeasonRecord EndYear(Career career, int position = 5, bool sacked = false)
        {
            var record = new SeasonRecord
            {
                Year = career.State.Year, Level = 3, ClubId = career.State.ClubId, Position = position, Goal = 8, Sacked = sacked,
            };
            career.State.History.Add(record);
            career.State.Phase = CareerPhase.SeasonOver;
            return record;
        }

        [Test]
        public void TheAlbum_HasThePagesOfWhatHappened_AndAskingChangesNothing()
        {
            Career career = NewCareer(3);
            int me = career.State.ClubId;
            Play(career, (4, 0), (0, 3), (1, 1));
            PlayerState scorer = Man(career, 9);
            scorer.Apps = 30;
            scorer.Goals = 12;
            int bought = Man(career, 5).Id;
            career.State.Deals.Add(new Deal
            {
                Date = career.State.Date + 30, PlayerId = bought, From = career.State.Divisions[2].ClubIds[1], To = me,
                Price = 800, Kind = DealKind.Transfer,
            });
            career.Remember(MemoryKind.YouthDebut, playerId: Man(career, 20).Id);
            EndYear(career);
            string before = SeasonPlay.Dump(career.State);

            IReadOnlyList<RecapPage> pages = null;
            for (int i = 0; i < 10; i++)
            {
                pages = career.Recap();
            }

            Assert.AreEqual(before, SeasonPlay.Dump(career.State));
            CollectionAssert.AreEqual(
                new[] { RecapKind.Win, RecapKind.Worst, RecapKind.Scorer, RecapKind.Deal, RecapKind.Newcomer, RecapKind.BiaGood },
                pages.Select(p => p.Kind));
            Assert.AreEqual((4, 0), (pages[0].GoalsFor, pages[0].GoalsAgainst));
            Assert.AreEqual((0, 3), (pages[1].GoalsFor, pages[1].GoalsAgainst));
            Assert.AreEqual((12, scorer.Id * 31), (pages[2].Goals, pages[2].Look));
            Assert.AreEqual(800, pages[3].Price);
            Assert.AreEqual(career.NameOf(Man(career, 20).Id), pages[4].Name);
        }

        [Test]
        public void AYearWithoutADefeat_HasNoWorstDay_AndASackingKeepsItsClub()
        {
            Career career = NewCareer(3);
            int me = career.State.ClubId;
            Play(career, (2, 0), (1, 1));
            EndYear(career, 18, sacked: true);
            // CloseSeason leaves a sacked coach without a club
            career.State.ClubId = -1;

            IReadOnlyList<RecapPage> pages = career.Recap();

            CollectionAssert.DoesNotContain(pages.Select(p => p.Kind).ToList(), RecapKind.Worst);
            Assert.AreEqual(RecapKind.BiaSacked, pages.Last().Kind);
            Assert.IsTrue(pages.All(p => p.ClubId == me));
            Assert.AreEqual(RecapKind.Win, pages[0].Kind);
        }

        [Test]
        public void TheStory_TellsOnlyWhatHappened()
        {
            Career career = NewCareer(3);
            CollectionAssert.AreEqual(new[] { RecapKind.First, RecapKind.Numbers, RecapKind.Close },
                career.Story().Select(p => p.Kind));

            PlayerState p = Man(career, 0);
            p.Apps = 40;
            career.CloseYearBook();
            EndYear(career, 1).Champion = true;

            IReadOnlyList<RecapPage> story = career.Story();

            CollectionAssert.AreEqual(
                new[] { RecapKind.First, RecapKind.Best, RecapKind.Star, RecapKind.Last, RecapKind.Numbers, RecapKind.Close },
                story.Select(s => s.Kind));
            Assert.AreEqual((40, career.NameOf(p.Id)), (story[2].Apps, story[2].Name));
            Assert.AreEqual((1, 1), (story[4].Seasons, story[4].Titles));
        }

        [Test]
        public void AFormerPlayerWithGamesEnough_MayCoachAnotherClub()
        {
            int appointed = 0;
            for (ulong seed = 1; seed <= 12; seed++)
            {
                Career career = NewCareer(seed);
                PlayerState old = Man(career, 0), young = Man(career, 1);
                old.Apps = 50;
                young.Apps = 49;
                career.CloseYearBook();
                string name = career.NameOf(old.Id);
                int look = career.LookOf(old.Id);
                career.NoteRetired(old);
                career.NoteRetired(young);
                old.Generation++;
                career.State.Year++;

                career.AppointCoaches();

                if (career.State.Coaches.Count == 0)
                {
                    continue;
                }
                appointed++;
                ExCoach coach = career.State.Coaches.Single();
                Assert.AreEqual((old.Id, name, look, 50), (coach.PlayerId, coach.Name, coach.Look, coach.Apps));
                Assert.AreNotEqual(career.State.ClubId, coach.ClubId);
                Assert.Greater(career.LevelOf(coach.ClubId), 0);
                Assert.AreSame(coach, career.CoachOf(coach.ClubId));
                Clipping page = career.TakePages().Single(c => c.Front == Front.ExPlayerCoach);
                Assert.AreEqual((name, coach.ClubId), (page.PlayerName, page.OpponentId));

                career.State.Year += TestFiles.Everything.CareerRules.CoachYears;
                career.AppointCoaches();
                Assert.IsEmpty(career.State.Coaches);
            }
            // a coin for each: never none and never all in twelve careers
            Assert.That(appointed, Is.InRange(1, 11));
        }

        [Test]
        public void AgainstAFormerPlayer_TheLastWayIsEnoughToBeRead()
        {
            Career career = NewCareer(3);
            Fixture game = career.NextFixtures(3).First(f => f.Cup == Cup.None);
            int other = game.Home == career.State.ClubId ? game.Away : game.Home;
            career.State.Coaches.Add(new ExCoach { ClubId = other, Name = "Zico", Since = career.State.Year });
            for (int way = 0; way < Approaches.Count; way++)
            {
                career.State.RecentApproaches = new[] { -1, -1, -1, -1 };
                Approach main = career.PlanFor(game, other).Main;
                career.State.RecentApproaches = new[] { -1, -1, -1, way };
                Approach chosen = career.PlanFor(game, other).Approach;
                if (Approaches.Duel(main, (Approach)way) == DuelResult.Won)
                {
                    Assert.AreEqual(main, chosen);
                }
            }
        }

        [Test]
        public void WhoTheUserMeetsAgain_NeverInTheFirstSeason()
        {
            Career career = NewCareer(3);
            Fixture game = career.NextFixtures(3).First(f => f.Cup == Cup.None);
            int other = game.Home == career.State.ClubId ? game.Away : game.Home;
            PlayerState sold = Man(career, 12);
            career.Move(sold.Id, other, DealKind.Transfer, 100);
            Assert.IsNull(career.MeetingFor(game));

            EndYear(career);
            career.State.Year++;

            Meeting meeting = career.MeetingFor(game);
            Assert.AreEqual((MeetingKind.Sold, other, career.NameOf(sold.Id)), (meeting.Kind, meeting.ClubId, meeting.Name));
            // the file went to a youngster: he is not the one who left
            sold.Generation++;
            sold.Name = "Outro Menino";
            Assert.IsNull(career.MeetingFor(game));
        }

        [Test]
        public void ARetiredCareer_OpensAndNeverMovesAgain()
        {
            Career career = NewCareer(3);
            Assert.IsFalse(career.CanRetire);
            Assert.Throws<InvalidOperationException>(career.Retire);
            EndYear(career);

            career.Retire();

            Career loaded = Career.Resume(TestFiles.Everything, SeasonPlay.Copy(career.State));
            Assert.AreEqual(CareerPhase.Retired, loaded.State.Phase);
            Assert.AreEqual(Front.Retirement, loaded.State.Clippings.Last().Front);
            Assert.IsFalse(loaded.CanRetire);
            Assert.Throws<InvalidOperationException>(() => loaded.AdvanceDay());
            Assert.Throws<InvalidOperationException>(() => loaded.StartNextSeason());
            Assert.Throws<InvalidOperationException>(() => loaded.CreateUserMatch());
            Assert.IsNotEmpty(loaded.Story());
        }

        [Test]
        public void ThreeSeasons_PlayedTwice_EndTheSame()
        {
            string Run(bool backwards)
            {
                Career career = NewCareer(11);
                career.SimulateBackwards = backwards;
                for (int year = 0; year < 3; year++)
                {
                    SeasonPlay.ToTheEnd(career);
                    Assert.IsNotEmpty(career.Recap());
                    if (career.State.ClubId < 0)
                    {
                        career.AcceptOffer(career.Offers[0].ClubId);
                    }
                    career.StartNextSeason();
                }
                return SeasonPlay.Dump(career.State);
            }

            Assert.AreEqual(Run(false), Run(true));
        }
    }
}
