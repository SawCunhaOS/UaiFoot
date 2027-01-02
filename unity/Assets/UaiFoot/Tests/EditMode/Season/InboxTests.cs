using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class InboxTests
    {
        private static SeasonContent Content => TestFiles.Content;

        private static Career NewCareer(ulong seed = 3) => TestFiles.NewCareer(seed, Content.Divisions[2].ClubIds[0]);

        // ---- the document and the data say the same ----

        private static string Document => File.ReadAllText(TestFiles.PathOf("../../docs/design/inbox-events.md"));

        private static string Section(string title, string document = null) =>
            Regex.Match(document ?? Document, "^## " + title + "\n(.*?)(?=^## |\\z)", RegexOptions.Multiline | RegexOptions.Singleline).Groups[1].Value;

        private static List<string[]> TableRows(string title) => Section(title).Split('\n')
            .Where(l => l.StartsWith("|")).Skip(2)
            .Select(l => l.Trim().Trim('|').Split('|').Select(c => c.Trim()).ToArray()).ToList();

        private static string CupDocument => File.ReadAllText(TestFiles.PathOf("../../docs/design/cups.md"));

        private static List<string[]> CupRows(string title) => Section(title, CupDocument).Split('\n')
            .Where(l => l.StartsWith("|")).Skip(2)
            .Select(l => l.Trim().Trim('|').Split('|').Select(c => c.Trim()).ToArray()).ToList();

        private static string ClubDocument => File.ReadAllText(TestFiles.PathOf("../../docs/design/club.md"));

        private static List<string[]> ClubRows(string title) => Section(title, ClubDocument).Split('\n')
            .Where(l => l.StartsWith("|")).Skip(2)
            .Select(l => l.Trim().Trim('|').Split('|').Select(c => c.Trim()).ToArray()).ToList();

        private static string CareerDocument => File.ReadAllText(TestFiles.PathOf("../../docs/design/career.md"));

        // the season's events, then the ones of the tactics, market, cups, club and career designs, as tools/season-data/events.py reads them
        private static string[] Blocks() =>
            new[] { Document, File.ReadAllText(TestFiles.PathOf("../../docs/design/tactics.md")),
                    File.ReadAllText(TestFiles.PathOf("../../docs/design/market.md")), CupDocument, ClubDocument, CareerDocument }
                .SelectMany(d => Regex.Split(Section("Acontecimentos", d), "^### ", RegexOptions.Multiline).Skip(1)).ToArray();

        /// <summary>The event as the document writes it, rebuilt from the data.</summary>
        private static List<string> AsWritten(EventDef e)
        {
            string Effect(EventEffect f) => f.Kind == "Next" ? $"Next:{f.Event}:{f.Amount}"
                : f.Kind == "Out" ? "Out:" + f.Amount
                : f.Kind == "Promise" ? "Promise:" + f.Event
                : f.Kind + (f.Amount < 0 ? "" : "+") + f.Amount;
            var lines = new List<string>
            {
                $"{e.Id} · {e.Title}",
                $"quando: {e.When} | sujeito: {e.Subject} | peso: {e.Weight}",
                $"{e.Sender}: {e.Body}",
            };
            for (int i = 0; i < e.Options.Length; i++)
            {
                EventOption o = e.Options[i];
                string outcomes = string.Join(" / ", o.Outcomes.Select(r =>
                    $"{r.Chance}: {r.Reply} [{string.Join(", ", r.Effects.Select(Effect))}]"));
                lines.Add($"- {(char)('A' + i)}{(o.IsDefault ? "*" : "")} {o.Label} => {outcomes}");
            }
            return lines;
        }

        [Test]
        public void Decisions_SayWhatTheDocumentSays()
        {
            EventDef[] decisions = Content.Events.Where(e => !e.Notice).ToArray();
            string[] blocks = Blocks();

            Assert.AreEqual(48 + 22 + 22 + 20 + 20 + 17, blocks.Length);
            Assert.AreEqual(blocks.Length, decisions.Length, "run tools/season-data/events.py");
            for (int i = 0; i < blocks.Length; i++)
            {
                // a paragraph between two events belongs to neither
                List<string> written = blocks[i].Split('\n').Where(l => l.Trim().Length > 0 && !l.StartsWith("`")).ToList();
                CollectionAssert.AreEqual(written, AsWritten(decisions[i]), decisions[i].Id);
            }
        }

        [Test]
        public void Notices_SayWhatTheDocumentSays()
        {
            EventDef[] notices = Content.Events.Where(e => e.Notice).ToArray();
            List<string[]> rows = TableRows("Avisos").Concat(CupRows("Avisos")).Concat(ClubRows("Avisos"))
                .Concat(Section("Avisos", CareerDocument).Split('\n').Where(l => l.StartsWith("|")).Skip(2)
                    .Select(l => l.Trim().Trim('|').Split('|').Select(c => c.Trim()).ToArray())).ToList();
            // then the notebook, one notice per line
            string[] lines = Section("Linhas do caderno", CareerDocument).Split('\n').Where(l => l.StartsWith("|")).Skip(2)
                .SelectMany(l => l.Trim().Trim('|').Split('|')[1].Trim().Split(new[] { " // " }, StringSplitOptions.None))
                .ToArray();

            Assert.AreEqual(19, rows.Count);
            Assert.AreEqual(39, lines.Length);
            CollectionAssert.AreEqual(rows.Select(r => $"{r[0]} | {r[2]} | {r[3]}"),
                notices.Take(rows.Count).Select(e => $"{e.Id} | {e.Sender} | {e.Body}"));
            CollectionAssert.AreEqual(lines, notices.Skip(rows.Count).Select(e => e.Body));
        }

        [Test]
        public void Senders_HaveTheNameOfTheCast()
        {
            Dictionary<string, string> names = TableRows("Quem escreve").ToDictionary(r => r[0], r => r[1].Split(',')[0]);

            foreach (EventDef e in Content.Events)
            {
                Assert.AreEqual(names[e.Sender], e.SenderName, e.Id);
            }
        }

        [Test]
        public void Texts_FitTheLimitsOfTheDocument()
        {
            string longName = new string('x', 24);
            foreach (EventDef e in Content.Events)
            {
                Assert.LessOrEqual(e.Title.Length, 34, e.Id);
                Assert.LessOrEqual(e.Body.Length, 170, e.Id);
                Assert.LessOrEqual(e.Body.Replace("{p}", longName).Length, 180, e.Id);
                foreach (EventOption o in e.Options)
                {
                    Assert.LessOrEqual(o.Label.Length, 24, e.Id);
                    Assert.IsTrue(o.Outcomes.All(r => r.Reply.Length <= 120), e.Id);
                }
            }
        }

        // ---- a season ----

        [Test]
        public void ThirtySeasons_BringTheRightNumberOfDecisions_NeverOnAMatchDay_AndOnlyToWhoFits()
        {
            var counts = new List<int>();
            for (ulong seed = 1; seed <= 30; seed++)
            {
                Career career = TestFiles.NewCareer(seed, Content.Divisions[2].ClubIds[(int)seed % 20]);
                var matchDays = new HashSet<int>(career.State.Divisions[2].Fixtures.Select(f => f.Date));
                var decisions = new HashSet<int>();
                bool running = true;
                while (running)
                {
                    // advance first and answer after, to see each new item on the day it arrives
                    running = SeasonDay.Live(career, null);
                    Assert.LessOrEqual(career.OpenDecisions.Count, 3);
                    foreach (InboxItem item in career.State.Inbox.Where(i => i.Chosen != -2 && !decisions.Contains(i.Id)).ToList())
                    {
                        decisions.Add(item.Id);
                        Assert.IsFalse(matchDays.Contains(item.Created), item.EventId + " on a match day");
                        Assert.GreaterOrEqual(item.Deadline, item.Created);
                        Assert.LessOrEqual(item.Deadline - item.Created, 3);
                        Assert.IsFalse(matchDays.Any(d => d > item.Created && d <= item.Deadline), "deadline past a match");
                        AssertSubjectFits(career, item);
                    }
                    // one decision in three is left to expire
                    foreach (InboxItem item in career.OpenDecisions.Where(i => i.Id % 3 != 0).ToList())
                    {
                        career.Decide(item.Id, SeasonDay.AnyOption(career, item));
                    }
                }
                // a sacked coach has a shorter season
                if (career.State.Phase == CareerPhase.SeasonOver)
                {
                    counts.Add(decisions.Count);
                }
            }
            TestContext.WriteLine($"Decisions a season: {counts.Min()} to {counts.Max()}, mean {counts.Average():0.0}");
            Assert.Greater(counts.Count, 20);
            Assert.GreaterOrEqual(counts.Min(), 28);
            Assert.LessOrEqual(counts.Max(), 42);
        }

        private static void AssertSubjectFits(Career career, InboxItem item)
        {
            EventDef def = Content.FindEvent(item.EventId);
            if (def.Subject == "None")
            {
                Assert.AreEqual(-1, item.PlayerId, def.Id);
                return;
            }
            CollectionAssert.Contains(Content.Squad(career.State.ClubId), item.PlayerId, def.Id);
            if (def.When == "Chain")
            {
                return;
            }
            PlayerState p = career.Player(item.PlayerId);
            int age = career.State.Year - Content.BirthYear(p.Id);
            Assert.AreEqual(def.Subject == "Injured", p.InjuredUntil > career.State.Date, def.Id);
            if (System.Enum.TryParse(def.Subject, out Trait trait))
            {
                Assert.AreEqual(trait, career.TraitOf(p.Id), def.Id);
            }
            switch (def.Subject)
            {
                case "Tired": Assert.Less(p.Condition, 75, def.Id); break;
                case "Booked": Assert.AreEqual(2, p.Yellows, def.Id); break;
                case "Benched": Assert.GreaterOrEqual(p.UnusedInRow, 3, def.Id); break;
                case "Scorer": Assert.Greater(p.LastGoals, 0, def.Id); break;
                case "LowMorale": Assert.Less(p.Morale, 40, def.Id); break;
                case "Veteran": Assert.GreaterOrEqual(age, 32, def.Id); break;
                case "Youngster": Assert.LessOrEqual(age, 21, def.Id); break;
                case "Keeper": Assert.AreEqual(career.State.Lineup.Starters[0].PlayerId, p.Id, def.Id); break;
            }
        }

        [Test]
        public void SameSeed_BringsTheSameInbox()
        {
            Career a = NewCareer(), b = NewCareer();
            for (int day = 0; day < 30; day++)
            {
                SeasonDay.Live(a, null);
                SeasonDay.Live(b, null);
            }

            CollectionAssert.IsNotEmpty(a.State.Seen);
            CollectionAssert.AreEqual(
                a.State.Inbox.Select(i => $"{i.Id} {i.EventId} {i.PlayerId} {i.Created}"),
                b.State.Inbox.Select(i => $"{i.Id} {i.EventId} {i.PlayerId} {i.Created}"));
        }

        [Test]
        public void ExpiredDecision_AppliesTheDefaultOnce_AndSaysWhichOne()
        {
            Career career = NewCareer();
            while (career.OpenDecisions.Count == 0)
            {
                career.AdvanceDay();
            }
            InboxItem item = career.OpenDecisions[0];
            EventDef def = Content.FindEvent(item.EventId);
            int byDefault = Array.FindIndex(def.Options, o => o.IsDefault);

            while (career.State.Date <= item.Deadline)
            {
                Assert.AreEqual(-1, item.Chosen);
                career.AdvanceDay();
            }

            Assert.AreEqual(byDefault, item.Chosen);
            InboxItem notice = career.State.Inbox.Single(i => i.EventId == "prazo" && i.OpponentId == item.Id);
            Assert.AreEqual(byDefault, notice.Outcome);
            StringAssert.Contains(def.Options[byDefault].Label, career.Describe(notice).Body);
            Assert.AreEqual(item.Deadline + 1, notice.Created);

            SeasonDay.Live(career, null);
            Assert.AreEqual(1, career.State.Inbox.Count(i => i.EventId == "prazo" && i.OpponentId == item.Id));
        }

        [Test]
        public void SameOptionFromTheSameSave_AnswersTheSame()
        {
            Career career = NewCareer();
            while (career.OpenDecisions.Count == 0)
            {
                career.AdvanceDay();
            }
            int id = career.OpenDecisions[0].Id;
            byte[] save = SaveCodec.Write(career.State, new SaveSummary());

            DecisionResult first = career.Decide(id, 0);
            SaveCodec.Read(save, out CareerState state);
            Career again = Career.Resume(Content, state);
            DecisionResult second = again.Decide(id, 0);

            Assert.AreEqual(Text(first), Text(second));
            CollectionAssert.AreEqual(
                SaveCodec.Write(career.State, new SaveSummary()), SaveCodec.Write(again.State, new SaveSummary()));
        }

        private static string Text(DecisionResult r) =>
            $"{r.Reply} {r.Board} {r.Crowd} {r.Squad} {r.Player} {r.Condition} {r.Cohesion}";

        // ---- effects ----

        /// <summary>Puts one open decision in the box, as if it had just arrived.</summary>
        private static InboxItem Ask(Career career, string eventId, int playerId)
        {
            var item = new InboxItem
            {
                Id = career.State.NextItemId++, EventId = eventId, PlayerId = playerId, OpponentId = -1,
                Created = career.State.Date, Deadline = career.State.Date + 3, Chosen = -1,
            };
            career.State.Inbox.Add(item);
            return item;
        }

        private static int Starter(Career career, int index) => career.State.Lineup.Starters[index].PlayerId;

        [Test]
        public void Effects_StopAtTheLimits_AndTellWhatReallyMoved()
        {
            Career career = NewCareer();
            PlayerState player = career.Player(Starter(career, 1));
            player.Morale = 90;

            DecisionResult result = career.Decide(Ask(career, "banco", player.Id).Id, 0);

            Assert.AreEqual(95, player.Morale);
            Assert.AreEqual(5, result.Player);
            Assert.AreEqual(Content.FindEvent("banco").Options[0].Outcomes[0].Reply, result.Reply);
        }

        [Test]
        public void Rest_GivesTheBonusToWhoWasFit_AndKeepsTheLaterReturn()
        {
            Career career = NewCareer();
            PlayerState fit = career.Player(Starter(career, 1));
            PlayerState hurt = career.Player(Starter(career, 2));
            fit.Condition = hurt.Condition = 50;
            hurt.InjuredUntil = career.State.Date + 30;

            // "joelho-frio" A: Out:2, Fit+6
            career.Decide(Ask(career, "joelho-frio", fit.Id).Id, 0);
            career.Decide(Ask(career, "joelho-frio", hurt.Id).Id, 0);

            Assert.AreEqual(56, fit.Condition);
            Assert.AreEqual(career.State.Date + 2, fit.InjuredUntil);
            Assert.AreEqual(50, hurt.Condition);
            Assert.AreEqual(career.State.Date + 30, hurt.InjuredUntil);
        }

        [Test]
        public void Promise_ComesBackForTheSamePlayer_EvenInjured()
        {
            Career career = NewCareer();
            int player = Starter(career, 3);
            // "banco" A: Next:promessa:12
            career.Decide(Ask(career, "banco", player).Id, 0);
            career.Player(player).InjuredUntil = career.State.Date + 200;

            int due = career.State.Date + 12;
            while (career.State.Date < due + 2)
            {
                SeasonDay.Live(career, item => item.EventId == "promessa" ? -1 : 1);
            }

            InboxItem promise = career.State.Inbox.Single(i => i.EventId == "promessa");
            Assert.AreEqual(player, promise.PlayerId);
            Assert.GreaterOrEqual(promise.Created, due);
            StringAssert.Contains(career.Data.GetPlayer(player).Name, career.Describe(promise).Body);
        }

        [Test]
        public void PlayerName_StaysAfterAChangeOfClub_AndNothingOfTheirsMoves()
        {
            Career career = NewCareer();
            int player = Starter(career, 1);
            InboxItem item = Ask(career, "banco", player);
            career.State.ClubId = Content.Divisions[2].ClubIds[1];
            int morale = career.Player(player).Morale;

            DecisionResult result = career.Decide(item.Id, 0);

            Assert.AreEqual(morale, career.Player(player).Morale);
            Assert.AreEqual(0, result.Player);
            StringAssert.Contains(career.Data.GetPlayer(player).Name, career.Describe(item).Body);
        }

        [Test]
        public void Welcome_SaysTheGoal_AndOpenItemsComeByDeadline()
        {
            Career career = NewCareer();
            InboxItem welcome = career.State.Inbox.Single(i => i.EventId == "bem-vindo");
            InboxText text = career.Describe(welcome);

            Assert.AreEqual("Tião", text.Sender);
            // notices have no title: the screen shows the character's name
            Assert.AreEqual("", text.Title);
            StringAssert.DoesNotContain("{", text.Body);
            career.MarkRead(welcome.Id);
            Assert.IsTrue(welcome.Read);

            InboxItem late = Ask(career, "vaca", -1);
            InboxItem soon = Ask(career, "feijao", -1);
            soon.Deadline--;
            CollectionAssert.AreEqual(new[] { soon, late }, career.OpenDecisions);
            Assert.IsNull(career.Describe(soon).Reply);
            Assert.AreEqual(0, career.Describe(soon).Default);
        }

        [TestCase(true)]
        [TestCase(false)]
        public void FollowUpStillWaiting_IsDropped_AtSeasonEndAndOnAChangeOfClub(bool seasonEnd)
        {
            Career career = NewCareer();
            // "banco" A: Next:promessa:12
            career.Decide(Ask(career, "banco", Starter(career, 3)).Id, 0);
            Ask(career, "vaca", -1);
            Assert.IsTrue(career.State.Scheduled.Any(s => s.EventId == "promessa"));

            if (seasonEnd)
            {
                career.CloseSeason();
            }
            else
            {
                career.State.OfferClubIds = new[] { Content.Divisions[2].ClubIds[1] };
                career.AcceptOffer(career.State.OfferClubIds[0]);
            }

            Assert.IsFalse(career.State.Scheduled.Any(s => s.EventId.Length > 0));
            CollectionAssert.IsEmpty(career.OpenDecisions);
        }

        [Test]
        public void HomeLines_OnePlayerPerReason_ShortTexts_MedBagForTheInjured()
        {
            Career career = NewCareer();
            PlayerState injured = career.Player(Starter(career, 1));
            injured.InjuredUntil = career.State.Date + 10;
            career.Player(Starter(career, 2)).Suspended = 1;
            career.Player(Starter(career, 3)).Yellows = 2;
            career.Player(Starter(career, 4)).Condition = 60;
            InboxItem asking = Ask(career, "banco", Starter(career, 5));

            IReadOnlyList<HomeLine> lines = career.HomeLines();

            Assert.AreEqual(6, lines.Count);
            Assert.AreEqual(6, lines.Select(l => l.PlayerId).Distinct().Count());
            Assert.AreEqual(asking.Id, lines[0].ItemId);
            Assert.AreEqual(HomeTarget.Inbox, lines[0].Target);
            HomeLine hurt = lines.Single(l => l.PlayerId == injured.Id);
            Assert.IsTrue(hurt.MedBag);
            StringAssert.StartsWith("Volto dia ", hurt.Action);
            // the last one has nothing to say
            Assert.IsNull(lines[5].Text);
            Assert.AreEqual("juggle", lines[5].Clip);
            foreach (HomeLine line in lines)
            {
                Assert.LessOrEqual((line.Text ?? "").Length, 22, line.Text);
                Assert.LessOrEqual((line.Action ?? "").Length, 20, line.Action);
            }
        }

        [Test]
        public void HomeLines_CelebrateWhoScoredInTheLastMatch()
        {
            Career career = NewCareer();
            var before = new Dictionary<int, int>();
            List<int> scorers = new List<int>();
            while (scorers.Count == 0)
            {
                foreach (int id in Content.Squad(career.State.ClubId))
                {
                    before[id] = career.Player(id).Goals;
                }
                Assert.IsTrue(SeasonDay.Live(career, null), "a season without a goal");
                scorers = before.Keys.Where(id => career.Player(id).Goals > before[id] && career.IsAvailable(id)
                    && career.Player(id).Yellows < 2).ToList();
            }

            HomeLine line = career.HomeLines().Single(l => l.Clip == "celebrate");

            CollectionAssert.Contains(scorers, line.PlayerId);
        }

        [Test]
        public void Box_KeepsSixtyItems_AndNeverDropsAnOpenOne()
        {
            Career career = NewCareer();
            InboxItem open = Ask(career, "vaca", -1);
            for (int i = 0; i < 80; i++)
            {
                career.PostNotice("alerta");
            }

            Assert.AreEqual(60, career.State.Inbox.Count);
            CollectionAssert.Contains(career.State.Inbox, open);

            career.DropDecisions();
            CollectionAssert.IsEmpty(career.OpenDecisions);
        }
    }
}
