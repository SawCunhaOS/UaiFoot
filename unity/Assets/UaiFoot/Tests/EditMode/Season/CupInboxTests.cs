using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class CupInboxTests
    {
        private static Career NewCareer(ulong seed) =>
            Career.Start(TestFiles.WithCups, seed, "Téc. Uai", TestFiles.WithCups.Divisions[2].ClubIds[(int)seed % 20]);

        private static readonly string[] Triggers =
        {
            "CupDraw", "CupWeek", "GiantWeek", "CupWon", "CupLost", "CupFinal", "CupDerby", "AwayTrip", "StateWeek",
            "StateFinal", "AfterExtraTime",
        };

        [Test]
        public void TheStart_TellsAboutTheStateCup_AndNoCupTriggerHoldsWithoutCups()
        {
            Career career = NewCareer(3);
            InboxItem notice = career.State.Inbox.Single(i => i.EventId == "estadual");
            Fixture tie = career.UserTie(Cup.State);
            Assert.AreEqual(tie.Home == career.State.ClubId ? tie.Away : tie.Home, notice.OpponentId);
            StringAssert.DoesNotContain("{", career.Describe(notice).Body);

            Career plain = TestFiles.NewCareer(3, TestFiles.Content.Divisions[2].ClubIds[3]);
            Assert.IsFalse(plain.State.Inbox.Any(i => i.EventId == "estadual"));
            Assert.IsFalse(Triggers.Any(plain.Triggered));
        }

        [Test]
        public void EachCupTrigger_HoldsWithItsFact()
        {
            Career career = NewCareer(3);
            int me = career.State.ClubId;
            Fixture tie = career.UserTie(Cup.State);
            bool away = tie.Away == me;

            Assert.IsTrue(career.Triggered("CupWeek") || tie.Date - career.State.Date > 6);
            Assert.IsTrue(career.Triggered("StateWeek"));
            Assert.IsFalse(career.Triggered("StateFinal") || career.Triggered("CupFinal") || career.Triggered("CupWon"));
            Assert.IsFalse(career.Triggered("AwayTrip"), "the state cup stays in the state, away " + away);

            tie.Round = 3;
            Assert.IsTrue(career.Triggered("StateFinal"));
            tie.Round = 1;

            career.State.Date = tie.Date + 1;
            tie.HomeGoals = tie.Home == me ? 2 : 0;
            tie.AwayGoals = tie.Home == me ? 0 : 2;
            Assert.IsTrue(career.Triggered("CupWon"));
            Assert.IsFalse(career.Triggered("CupLost"));
            tie.ExtraTime = true;
            Assert.IsTrue(career.Triggered("AfterExtraTime"));
            career.State.Date = tie.Date + 3;
            Assert.IsFalse(career.Triggered("AfterExtraTime"));

            // the national cup: drawn at the first league round, a club of the first division away
            career.State.Date = career.State.Divisions[0].Fixtures.Min(f => f.Date);
            career.DrawNational();
            Assert.IsTrue(career.Triggered("CupDraw"));
            Fixture national = career.UserTie(Cup.National);
            int giant = career.State.Divisions[0].ClubIds
                .First(id => TestFiles.Data.GetClub(id).State != TestFiles.Data.GetClub(me).State);
            national.Home = giant;
            national.Away = me;
            Assert.IsTrue(career.Triggered("GiantWeek"));
            Assert.IsTrue(career.Triggered("AwayTrip"));
            national.Round = 6;
            Assert.IsTrue(career.Triggered("CupFinal"));
        }

        [Test]
        public void AWeekWithACupTie_BringsOneDecision_ThatEndsBeforeTheMatch()
        {
            var seen = new HashSet<string>();
            int cupWeeks = 0;
            for (ulong seed = 1; seed <= 6; seed++)
            {
                Career career = NewCareer(seed);
                int club = career.State.ClubId;
                var ofWeek = new Dictionary<int, int>();
                var decisions = new HashSet<int>();
                bool running = true;
                while (running && career.State.ClubId == club)
                {
                    running = SeasonDay.Live(career, null);
                    foreach (InboxItem item in career.OpenDecisions.ToList())
                    {
                        EventDef def = TestFiles.WithCups.FindEvent(item.EventId);
                        if (decisions.Add(item.Id))
                        {
                            // follow-ups and the chase of a promise are not drawn
                            if (def.When != "Chain")
                            {
                                int monday = item.Created - (item.Created + 3) % 7;
                                ofWeek[monday] = (ofWeek.TryGetValue(monday, out int n) ? n : 0) + 1;
                            }
                            seen.Add(def.Id);
                            Fixture next = career.NextFixtures(1).FirstOrDefault(f => f.Date > item.Created);
                            if (next != null)
                            {
                                Assert.Less(item.Deadline, next.Date, def.Id);
                            }
                        }
                        career.Decide(item.Id, SeasonDay.AnyOption(career, item));
                    }
                }
                foreach (int monday in ofWeek.Keys)
                {
                    bool cupWeek = career.Cups.Any(c => c.Ties.Any(
                        f => f.Date >= monday && f.Date < monday + 7 && (f.Home == club || f.Away == club)));
                    if (cupWeek)
                    {
                        cupWeeks++;
                        Assert.AreEqual(1, ofWeek[monday], "seed " + seed + ", week of " + monday);
                    }
                }
            }
            Assert.Greater(cupWeeks, 10);
            Assert.IsTrue(seen.Any(id => Triggers.Contains(TestFiles.WithCups.FindEvent(id).When)));
        }
    }
}
