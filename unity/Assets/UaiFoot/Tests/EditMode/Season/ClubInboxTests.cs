using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    /// <summary>The events of the user's club: when they may arrive, what they do and the monthly talk.</summary>
    public class ClubInboxTests
    {
        private static Career New(ulong seed = 5) =>
            Career.Start(TestFiles.WithClub, seed, "Téc. Uai", TestFiles.WithClub.Divisions[2].ClubIds[0]);

        private static readonly string[] OfTheClub = TestFiles.Content.Events.Where(e => e.NeedsClub).Select(e => e.Id).ToArray();

        private static DecisionResult Answer(Career career, string eventId, int option)
        {
            var item = new InboxItem
            {
                Id = career.State.NextItemId++, EventId = eventId, PlayerId = -1, OpponentId = -1,
                Created = career.State.Date, Deadline = career.State.Date + 3, Chosen = -1,
            };
            career.State.Inbox.Add(item);
            return career.Decide(item.Id, option);
        }

        /// <summary>Which of the club's events come out of many draws of today.</summary>
        private static HashSet<string> Draws(Career career, int times)
        {
            var seen = new HashSet<string>();
            for (uint i = 0; i < times; i++)
            {
                career.State.Inbox.Clear();
                career.State.Seen.Clear();
                Assert.IsTrue(career.DrawEvent(SeedTree.Stream(1, 1, 1, 1, i, null), new List<int>()));
                EventDef drawn = TestFiles.Content.FindEvent(career.State.Inbox.Single().EventId);
                if (drawn.NeedsClub)
                {
                    seen.Add(drawn.Id);
                    Assert.IsTrue(career.Triggered(drawn.When), drawn.Id);
                }
            }
            return seen;
        }

        // no decision drawn for the days ahead: only the notice may stop the calendar
        private static void Quiet(Career career) =>
            career.State.Scheduled = new List<Scheduled> { new Scheduled { EventId = "", Date = career.State.Date + 100, PlayerId = -1 } };

        private static void PlayedLast(Career career, int round)
        {
            foreach (Fixture f in career.State.Divisions[2].Fixtures.Where(f => f.Round <= round))
            {
                f.HomeGoals = f.AwayGoals = 0;
            }
            career.State.Date = career.State.Divisions[2].Fixtures.Where(f => f.Round == round).Max(f => f.Date) + 1;
        }

        [Test]
        public void ThereAreTwenty_AndNoneWithoutTheFile()
        {
            Assert.AreEqual(20, OfTheClub.Length);

            Career career = Career.Start(TestFiles.WithCups, 5, "Téc. Uai", TestFiles.WithCups.Divisions[2].ClubIds[0]);

            Assert.AreEqual(0, Draws(career, 500).Count);
        }

        [Test]
        public void EachOne_ArrivesWhenItsTriggerHolds()
        {
            Career career = New();
            var all = new HashSet<string>();
            career.State.Sponsor = null;
            CollectionAssert.IsSupersetOf(Draws(career, 1500), new[] { "patrocinio-estranho" });
            Assert.IsFalse(Draws(career, 300).Contains("obra-barulho"), "nothing is being built");
            Assert.IsFalse(Draws(career, 300).Contains("irmao-menor"), "nobody of the house in the squad");
            all.UnionWith(Draws(career, 1500));

            career.DrawTrial();
            int[] two = career.Trial.Take(2).Select(k => k.PlayerId).ToArray();
            all.UnionWith(Draws(career, 1500));
            career.CloseTrial(two, null);
            career.Promote(two[0]);
            career.Book.Building = (int)Work.Pitch + 1;
            career.Book.RoundsLeft = 2;
            career.State.Sponsor = new SponsorDeal { PerRound = 15, LastYear = career.State.Year };
            all.UnionWith(Draws(career, 3000));

            career.Book.Delivered = career.State.Date;
            PlayedLast(career, 4);
            career.Book.Delivered = career.State.Date;
            all.UnionWith(Draws(career, 3000));

            CollectionAssert.AreEquivalent(OfTheClub, all);
        }

        [Test]
        public void Works_NeverGoBelowOneRound()
        {
            Career career = New();
            career.Book.Building = (int)Work.Pitch + 1;
            career.Book.RoundsLeft = 1;

            // A of the noise: Works-1, later; A of the rival's bricklayer: Works+1, sooner
            Assert.AreEqual(-1, Answer(career, "obra-barulho", 0).Works);
            Assert.AreEqual(2, career.Book.RoundsLeft);
            career.Book.RoundsLeft = 1;
            Assert.AreEqual(0, Answer(career, "obra-atraso", 0).Works);
            Assert.AreEqual(1, career.Book.RoundsLeft);

            career.Book.Building = 0;
            career.Book.RoundsLeft = 0;
            Assert.AreEqual(0, Answer(career, "obra-barulho", 0).Works);
            Assert.AreEqual(0, career.Book.RoundsLeft);
        }

        [Test]
        public void Youth_GoesToAKidOfTheHouse_OrNowhere()
        {
            Career career = New();
            Assert.AreEqual(0, Answer(career, "base-almoco", 0).Youth);

            career.State.House.Add(new Youngster { PlayerId = career.Borrowable.Min(), BornYear = 2010, Talent = 20, Name = "A" });
            DecisionResult result = Answer(career, "base-almoco", 0);

            Assert.AreEqual(2, result.Youth);
            Assert.AreEqual(2, career.State.House[0].Bonus);
        }

        [Test]
        public void Cash_NeverGoesBelowZero()
        {
            Career career = New();
            career.State.Clubs.Single(c => c.Id == career.State.ClubId).Cash = 3;

            Answer(career, "base-almoco", 0);

            Assert.AreEqual(0, career.Cash);
        }

        [Test]
        public void TheMonthlyTalk_ArrivesAtRoundFour_AndStopsTheCalendar()
        {
            Career career = New();
            Assert.AreEqual(1, career.State.Inbox.Count(i => i.EventId == "conversa-mes"), "the first day: the sponsor");
            Quiet(career);
            Assert.AreEqual(AdvanceStop.Notice, career.AdvanceDay());
            career.State.Inbox.Clear();

            int rounds = 0;
            while (rounds < 4)
            {
                if (career.AdvanceDay() != AdvanceStop.MatchDay)
                {
                    continue;
                }
                bool league = career.NextFixture.Cup == Cup.None;
                if (!career.CheckLineup(career.State.Lineup).Ok)
                {
                    career.SetLineup(career.AutoLineup(career.State.Lineup.Formation, career.State.Lineup.Posture));
                }
                career.FinishUserMatch(SeasonPlay.Finish(career.CreateUserMatch()));
                while (career.SimulateNext())
                {
                }
                career.CloseRound();
                rounds += league ? 1 : 0;
            }

            InboxItem talk = career.State.Inbox.Single(i => i.EventId == "conversa-mes");
            Quiet(career);
            Assert.AreEqual(AdvanceStop.Notice, career.AdvanceDay());
            Assert.AreEqual(talk.Created + 1, career.State.Date);
            Assert.AreNotEqual(TalkTopic.None, career.Talk);
        }
    }
}
