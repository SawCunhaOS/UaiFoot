using System;
using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class YouthTests
    {
        private static readonly string[] Continental = { "argental", "paraqui", "uruvia", "mexara", "estadana" };

        private static Career New(ulong seed = 5) =>
            Career.Start(TestFiles.WithClub, seed, "Téc. Uai", TestFiles.WithClub.Divisions[2].ClubIds[0]);

        private static HashSet<int> IdsOfClubs(Func<string, bool> slug) => new HashSet<int>(
            TestFiles.Data.Clubs.Where(c => slug(c.Slug))
                .SelectMany(c => c.DefaultLineup.Starters.Select(s => s.PlayerId).Concat(c.DefaultLineup.Bench)));

        private static void AssertOnePlacePerId(Career career, string when)
        {
            var ids = career.State.Players.Select(p => p.Id)
                .Concat(career.State.House.Select(k => k.PlayerId))
                .Concat(career.State.Candidates.Select(k => k.PlayerId)).ToList();
            Assert.AreEqual(ids.Count, ids.Distinct().Count(), when);
            CollectionAssert.IsOrdered(career.State.Players.Select(p => p.Id), when);
        }

        [Test]
        public void TheBorrowedIds_AreOnlyOfTheFarLeagues()
        {
            Career career = New();
            HashSet<int> continental = IdsOfClubs(s => Continental.Any(c => s.StartsWith("ext-" + c + "-")));

            Assert.AreEqual(702, career.Borrowable.Count);
            Assert.IsFalse(career.Borrowable.Overlaps(continental));
            Assert.IsFalse(career.Borrowable.Overlaps(career.State.Players.Select(p => p.Id)));
        }

        [Test]
        public void AThousandTrials_StayInTheRanges()
        {
            Career career = New();
            int kids = 0, right = 0;
            var sizes = new HashSet<int>();
            for (int i = 0; i < 1000; i++)
            {
                career.State.Year = 2027 + i;
                career.Book.Levels[(int)Work.Academy] = i % 4;
                career.DrawTrial();

                Assert.AreEqual(3 + i % 4, career.Trial.Count);
                sizes.Add(career.Trial.Count);
                foreach (Youngster kid in career.Trial)
                {
                    Assert.That(career.State.Year - kid.BornYear, Is.InRange(16, 18));
                    Assert.That(kid.Growth, Is.InRange(-40, 40));
                    Assert.That(kid.Talent, Is.GreaterThanOrEqualTo(Math.Min(40, kid.Growth + 8)).And.LessThanOrEqualTo(40));
                    Assert.That(career.StrengthOfKid(kid), Is.InRange(1, 100));
                    // the talent cap at 40 would blur the third it came from
                    if (kid.Talent < 40)
                    {
                        int room = kid.Talent - kid.Growth - i % 4;
                        kids++;
                        right += kid.Hint == (room - 8) * 3 / 15 ? 1 : 0;
                    }
                }
                Assert.AreEqual(career.Trial.Count, career.Trial.Select(k => k.Name).Distinct().Count());
                AssertOnePlacePerId(career, "trial " + i);
            }

            CollectionAssert.AreEquivalent(new[] { 3, 4, 5, 6 }, sizes);
            Assert.That(100.0 * right / kids, Is.InRange(70, 80));
        }

        [Test]
        public void TheSameState_BringsTheSameKids_AndReloadingKeepsThem()
        {
            Career first = New(9), second = New(9);
            first.DrawTrial();
            second.DrawTrial();
            byte[] saved = SaveCodec.Write(first.State, new SaveSummary { CoachName = "Zé" });

            CollectionAssert.AreEqual(saved, SaveCodec.Write(second.State, new SaveSummary { CoachName = "Zé" }));
            Assert.AreEqual(LoadError.None, SaveCodec.Read(saved, out CareerState read));
            CollectionAssert.AreEqual(first.Trial.Select(k => k.Name), Career.Resume(TestFiles.WithClub, read).Trial.Select(k => k.Name));
        }

        [Test]
        public void TheTrial_OpensAfterRoundSix_AndEndsWithTheNext()
        {
            Career career = New();

            career.TickTrial(5);
            Assert.AreEqual(0, career.Trial.Count);
            career.TickTrial(6);
            Assert.Greater(career.Trial.Count, 0);
            Assert.AreEqual(TalkTopic.Sponsor, career.Talk);
            career.State.SponsorOffers.Clear();
            Assert.AreEqual(TalkTopic.Trial, career.Talk);
            career.TickTrial(7);

            Assert.AreEqual(0, career.Trial.Count);
            Assert.AreEqual(0, career.State.House.Count, "who was not chosen goes home");
            career.TickTrial(6);
            Assert.AreEqual(0, career.Trial.Count, "one a year");
        }

        [Test]
        public void Closing_KeepsTwo_AndAFullHouseAsksWhoLeaves()
        {
            Career career = New();
            for (int year = 0; year < 3; year++)
            {
                career.State.Year = 2027 + year;
                career.DrawTrial();
                Assert.Throws<InvalidOperationException>(() => career.CloseTrial(career.Trial.Take(3).Select(k => k.PlayerId).ToList(), null));
                career.CloseTrial(career.Trial.Take(2).Select(k => k.PlayerId).ToList(), null);
            }
            Assert.AreEqual(6, career.State.House.Count);
            career.State.Year++;
            career.DrawTrial();
            int[] two = career.Trial.Take(2).Select(k => k.PlayerId).ToArray();

            Assert.Throws<InvalidOperationException>(() => career.CloseTrial(two, null));
            int[] leaving = career.State.House.Take(2).Select(k => k.PlayerId).ToArray();
            career.CloseTrial(two, leaving);

            Assert.AreEqual(6, career.State.House.Count);
            Assert.IsFalse(career.State.House.Any(k => leaving.Contains(k.PlayerId)));
            Assert.Throws<InvalidOperationException>(() => career.CloseTrial(two, null));
        }

        [Test]
        public void APromotedKid_Plays_Saves_AndIsALegend()
        {
            Career career = New(4);
            career.DrawTrial();
            Youngster kid = career.Trial[0];
            career.CloseTrial(new[] { kid.PlayerId }, null);
            int strength = career.StrengthOfKid(kid), squad = career.Squad(career.State.ClubId).Count;

            Assert.IsTrue(career.Promote(kid.PlayerId).Ok);

            PlayerState man = career.Player(kid.PlayerId);
            Assert.AreEqual(squad + 1, career.Squad(career.State.ClubId).Count);
            Assert.AreEqual(0, career.State.House.Count);
            Assert.IsTrue(man.Homegrown);
            Assert.AreEqual(1, man.Wage);
            Assert.AreEqual(kid.Name, career.NameOf(man.Id));
            Assert.AreEqual(strength, career.StrengthOf(man.Id));
            AssertOnePlacePerId(career, "promoted");

            LineupChoice choice = career.AutoLineup(career.State.Lineup.Formation, Posture.Equilibrada);
            if (!choice.Starters.Any(s => s.PlayerId == man.Id))
            {
                // in the place of the last of the line, so he is sure to play
                choice.Starters[choice.Starters.Length - 1].PlayerId = man.Id;
                choice.Bench = choice.Bench.Where(id => id != man.Id).ToArray();
            }
            Assert.IsTrue(career.SetLineup(choice).Ok, "the kid goes on the pitch");

            int debuts = 0;
            for (int played = 0; played < 2;)
            {
                if (career.AdvanceDay() != AdvanceStop.MatchDay)
                {
                    continue;
                }
                if (!career.CheckLineup(career.State.Lineup).Ok)
                {
                    Assert.IsTrue(career.SetLineup(career.AutoLineup(choice.Formation, choice.Posture)).Ok);
                }
                career.FinishUserMatch(SeasonPlay.Finish(career.CreateUserMatch()));
                while (career.SimulateNext())
                {
                }
                debuts += career.CloseRound().DebutId == man.Id ? 1 : 0;
                played++;
            }

            Assert.AreEqual(1, debuts);
            Assert.IsTrue(man.Debuted);
            Assert.AreEqual(1, career.State.Memories.Count(m => m.Kind == MemoryKind.YouthDebut));

            Assert.AreEqual(LoadError.None, SaveCodec.Read(SaveCodec.Write(career.State, new SaveSummary { CoachName = "Zé" }), out CareerState read));
            Career reopened = Career.Resume(TestFiles.WithClub, read);
            Assert.AreEqual(kid.Name, reopened.NameOf(man.Id));
            for (int day = 0; SeasonDay.Live(reopened, i => SeasonDay.AnyOption(reopened, i)); day++)
            {
                Assert.Less(day, 400, "the season does not end");
            }
            Assert.IsTrue(reopened.State.Legends.Any(l => l.PlayerId == man.Id && l.Name == kid.Name));
        }

        [Test]
        public void SellingOneOfTheHouse_CostsTheCrowd()
        {
            Career career = New();
            career.DrawTrial();
            int id = career.Trial[0].PlayerId;
            career.CloseTrial(new[] { id }, null);
            career.Promote(id);
            int crowd = career.State.Crowd;

            career.Move(id, career.State.Divisions[2].ClubIds[1], DealKind.Transfer, 100);

            Assert.AreEqual(crowd - 5, career.State.Crowd);
        }

        [Test]
        public void WithThirtyInTheSquad_PromotionIsRefused()
        {
            Career career = New();
            career.DrawTrial();
            int id = career.Trial[0].PlayerId;
            career.CloseTrial(new[] { id }, null);
            foreach (PlayerState p in career.State.Players.Where(p => p.ClubId != career.State.ClubId)
                .Take(30 - career.Squad(career.State.ClubId).Count).ToList())
            {
                p.ClubId = p.OwnerId = career.State.ClubId;
            }
            // the squads are indexed once: a new career reads the state again
            Career full = Career.Resume(TestFiles.WithClub, career.State);

            MarketResult result = full.Promote(id);

            Assert.IsFalse(result.Ok);
            StringAssert.Contains("30", result.Message);
            Assert.AreEqual(1, full.State.House.Count);
        }

        [Test]
        public void TheHouseGrows_AndWhoTurnsNineteenLeaves()
        {
            Career career = New();
            career.Book.Levels[(int)Work.Academy] = 3;
            career.State.House.Add(new Youngster { PlayerId = career.Borrowable.Min(), Growth = 0, Talent = 20, BornYear = 2011, Name = "A", Bonus = 2 });
            career.State.House.Add(new Youngster { PlayerId = career.Borrowable.Max(), Growth = 0, Talent = 20, BornYear = 2009, Name = "B" });

            career.GrowHouse();

            Youngster stayed = career.State.House.Single();
            Assert.AreEqual("A", stayed.Name);
            Assert.That(stayed.Growth, Is.InRange(1, 20));
            Assert.AreEqual(0, stayed.Bonus);
        }

        [Test]
        public void TwentyYears_NeverPutAnIdInTwoPlaces()
        {
            Career career = New(21);
            var scores = new Random(1);
            for (int season = 0; season < 20; season++)
            {
                career.DrawTrial();
                int room = Math.Min(2, 6 - career.State.House.Count);
                career.CloseTrial(career.Trial.Take(room).Select(k => k.PlayerId).ToList(), null);
                foreach (Youngster kid in career.State.House.Where(k => career.State.Year - k.BornYear >= 18).ToList())
                {
                    career.Promote(kid.PlayerId);
                }
                AssertOnePlacePerId(career, "season " + season);

                // the year without its days: made-up scores, the real turn
                Fixture[] all = career.State.Divisions.SelectMany(d => d.Fixtures).ToArray();
                foreach (Fixture f in all)
                {
                    f.HomeGoals = scores.Next(4);
                    f.AwayGoals = scores.Next(4);
                }
                career.State.Date = all.Max(f => f.Date);
                career.CloseSeason();
                if (career.State.ClubId < 0)
                {
                    career.AcceptOffer(career.State.OfferClubIds[0]);
                }
                career.StartNextSeason();
                AssertOnePlacePerId(career, "turn " + season);
            }

            Assert.IsTrue(career.State.Players.Any(p => p.Homegrown));
        }
    }
}
