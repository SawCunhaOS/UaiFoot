// The inbox: decisions, notices and the lines of the home screen (T008-P1). The draw and the triggers are in
// InboxRules.cs.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const int Unanswered = -1;
        private const int NoticeMark = -2;
        private const int InboxSize = 60;
        private const int HomeSize = 6;

        /// <summary>By deadline, then id.</summary>
        public IReadOnlyList<InboxItem> OpenDecisions =>
            State.Inbox.Where(i => i.Chosen == Unanswered).OrderBy(i => i.Deadline).ThenBy(i => i.Id).ToList();

        public InboxText Describe(InboxItem item)
        {
            EventDef def = Definition(item);
            EventOption chosen = item.Chosen >= 0 ? def.Options[item.Chosen] : null;
            return new InboxText
            {
                Sender = def.SenderName,
                Title = Fill(def.Title, item),
                Body = Fill(def.Body, item),
                Options = def.Options.Select(o => o.Label).ToList(),
                Reply = chosen == null ? null : Fill(chosen.Outcomes[item.Outcome].Reply, item),
                Default = Array.FindIndex(def.Options, o => o.IsDefault),
                Notebook = NotebookLine(item),
            };
        }

        /// <summary>The outcome comes from the item's own seed: the same option from the same save answers the same.</summary>
        public DecisionResult Decide(int itemId, int option)
        {
            InboxItem item = Item(itemId);
            if (item.Chosen != Unanswered)
            {
                throw new InvalidOperationException("Decision already closed: " + itemId);
            }
            if (option < 0 || option >= Definition(item).Options.Length)
            {
                throw new ArgumentOutOfRangeException(nameof(option));
            }
            item.Read = true;
            // the only medal that comes from an answer: the parking space goes to Ventania
            Award(Medal.Parking, item.EventId == "vaga" && option == 0);
            return Apply(item, option);
        }

        public void MarkRead(int itemId) => Item(itemId).Read = true;

        /// <summary>0 to 6: one player for each reason, then starters juggling with no balloon.</summary>
        public IReadOnlyList<HomeLine> HomeLines()
        {
            var lines = new List<HomeLine>();
            if (State.ClubId < 0)
            {
                return lines;
            }
            var used = new HashSet<int>();
            // starters first: they are the ones the player knows
            List<int> starters = StarterIds();
            List<PlayerState> squad = starters.Concat(Squad(State.ClubId).Except(starters)).Select(Player).ToList();

            HomeLine Add(int playerId, string text, string action, string clip, HomeTarget target)
            {
                var line = new HomeLine { PlayerId = playerId, Text = text, Action = action, Clip = clip, Target = target };
                lines.Add(line);
                used.Add(playerId);
                return line;
            }

            HomeLine Say(Func<PlayerState, bool> who, string text, string action, string clip)
            {
                PlayerState p = lines.Count < HomeSize ? squad.FirstOrDefault(s => !used.Contains(s.Id) && who(s)) : null;
                return p == null ? null : Add(p.Id, text, action, clip, HomeTarget.Squad);
            }

            InboxItem decision = OpenDecisions.FirstOrDefault(i => i.PlayerId >= 0 && squad.Any(p => p.Id == i.PlayerId));
            if (decision != null)
            {
                Add(decision.PlayerId, "Chefe, tem um minuto?", "Ver recado", "talk", HomeTarget.Inbox).ItemId = decision.Id;
            }
            Say(p => p.Suspended > 0, "Estou suspenso", "Trocar na escalação", "sit");
            HomeLine hurt = Say(s => Injured(s) && !s.OnLeave, "Machuquei, chefe", null, "sit");
            if (hurt != null)
            {
                int back = Player(hurt.PlayerId).InjuredUntil;
                hurt.Action = "Volto dia " + new DateTime(1970, 1, 1).AddDays(back).ToString("dd/MM", CultureInfo.InvariantCulture);
                hurt.MedBag = true;
            }
            Say(p => p.Yellows >= Content.Tuning.YellowsToSuspend - 1, "Tenho dois amarelos", "Ver elenco", "talk");
            Say(p => p.LastGoals > 0, "Viu o meu gol?", "Ver elenco", "celebrate");
            Say(p => !Injured(p) && p.Condition < Content.Tuning.TiredCondition, "Estou sem perna", "Poupar na escalação", "breathe");
            Say(p => p.Morale < Content.Tuning.HomeLowMorale, "Ando meio pra baixo", "Ver elenco", "sit");
            Say(p => !Injured(p) && p.UnusedInRow >= Content.Tuning.BenchedMatches, "E eu, não jogo?", "Escalar", "idle");
            int best = squad.Max(p => p.LastRating);
            Say(p => best > 0 && p.LastRating == best, "Joguei bem, hein?", "Ver elenco", "clap");

            foreach (PlayerState p in squad.Where(p => !Injured(p) && !used.Contains(p.Id)).Take(HomeSize - lines.Count).ToList())
            {
                Add(p.Id, null, null, "juggle", HomeTarget.None);
            }
            return lines;
        }

        /// <summary>Expires, chains, draws; Decision, Notice or None.</summary>
        internal AdvanceStop RunInboxDay()
        {
            ExpireDecisions();
            if (DeliverDecision())
            {
                return AdvanceStop.Decision;
            }
            // only the board's warnings, the protest and the monthly talk stop the calendar; injuries wait in the box.
            // The talk is posted when the round closes, so it stops the day that follows.
            bool stops = State.Inbox.Any(i => i.Chosen == NoticeMark
                && (i.Created == State.Date
                    && (i.EventId == "alerta" || i.EventId == "ultimato" || i.EventId == "protesto")
                    || i.EventId == "conversa-mes" && !i.Read && i.Created >= State.Date - 1));
            return stops ? AdvanceStop.Notice : AdvanceStop.None;
        }

        /// <param name="number">Goes to InboxItem.Outcome: days, the option applied or the goal.</param>
        internal void PostNotice(string eventId, int playerId = -1, int number = 0, int opponent = -1)
        {
            if (Content.FindEvent(eventId)?.Notice != true)
            {
                throw new ArgumentException("Not a notice: " + eventId, nameof(eventId));
            }
            AddItem(new InboxItem { EventId = eventId, PlayerId = playerId, OpponentId = opponent, Chosen = NoticeMark, Outcome = number });
        }

        /// <summary>Closes the open ones without effect.</summary>
        internal void DropDecisions()
        {
            State.Inbox.RemoveAll(i => i.Chosen == Unanswered);
            // the follow-ups talk about players of the club being left
            State.Scheduled.RemoveAll(s => s.EventId.Length > 0);
        }

        private void AddItem(InboxItem item)
        {
            item.Id = State.NextItemId++;
            item.Created = State.Date;
            State.Inbox.Add(item);
            while (State.Inbox.Count > InboxSize)
            {
                InboxItem old = State.Inbox.First(i => i.Chosen != Unanswered);
                State.Inbox.Remove(old);
                // a "prazo" notice points at the decision it closed (OpponentId) and cannot be read without it
                State.Inbox.RemoveAll(i => i.EventId == "prazo" && i.OpponentId == old.Id);
            }
        }

        private void ExpireDecisions()
        {
            // an event dropped from events.json by an update must not lock an old save
            State.Inbox.RemoveAll(i => Content.FindEvent(i.EventId) == null);
            foreach (InboxItem item in State.Inbox.Where(i => i.Chosen == Unanswered && i.Deadline < State.Date).ToList())
            {
                int option = Array.FindIndex(Definition(item).Options, o => o.IsDefault);
                Apply(item, option);
                AddItem(new InboxItem
                {
                    EventId = "prazo", PlayerId = item.PlayerId, OpponentId = item.Id, Chosen = NoticeMark, Outcome = option,
                });
            }
        }

        private DecisionResult Apply(InboxItem item, int option)
        {
            EventOutcome[] outcomes = Definition(item).Options[option].Outcomes;
            var rng = SeedTree.Stream(State.Seed, InboxTag, OutcomePurpose, item.Created, (uint)item.Id, null);
            int roll = (int)rng.Below(100);
            int outcome = 0;
            while (roll >= outcomes[outcome].Chance)
            {
                roll -= outcomes[outcome].Chance;
                outcome++;
            }
            item.Chosen = option;
            item.Outcome = outcome;

            var result = new DecisionResult { Reply = Fill(outcomes[outcome].Reply, item) };
            Tuning t = Content.Tuning;
            // after a change of club the subject is not ours any more and nothing of theirs moves
            List<PlayerState> squad = Squad(State.ClubId).Select(Player).ToList();
            List<PlayerState> subject = squad.Where(p => p.Id == item.PlayerId).ToList();
            // who was out before this answer: condition does nothing for them, but "Out:2, Fit+6" is a rest that pays
            var wasOut = new HashSet<int>(squad.Where(Injured).Select(p => p.Id));
            foreach (EventEffect effect in outcomes[outcome].Effects)
            {
                int n = effect.Amount;
                switch (effect.Kind)
                {
                    case "Board":
                        result.Board += Move(ref State.Board, n, 0, 100);
                        break;
                    case "Crowd":
                        result.Crowd += Move(ref State.Crowd, n, 0, 100);
                        break;
                    case "Squad":
                        result.Squad += MoveAll(squad,
                            p => Move(ref p.Morale, TraitMorale(p.Id, n, MoraleCause.Event), t.MoraleMin, t.MoraleMax));
                        break;
                    case "Player":
                        result.Player += MoveAll(subject,
                            p => Move(ref p.Morale, TraitMorale(p.Id, n, MoraleCause.Event), t.MoraleMin, t.MoraleMax));
                        break;
                    case "FitAll":
                        result.Condition += MoveAll(squad, p => wasOut.Contains(p.Id) ? 0 : Move(ref p.Condition, n, 0, 100));
                        break;
                    case "Fit":
                        result.Condition += MoveAll(subject, p => wasOut.Contains(p.Id) ? 0 : Move(ref p.Condition, n, 0, 100));
                        break;
                    case "Team":
                        ClubState club = State.Clubs.First(c => c.Id == State.ClubId);
                        result.Cohesion += Move(ref club.Cohesion, n, t.CohesionMin, t.CohesionMax);
                        break;
                    case "Out":
                        foreach (PlayerState p in subject)
                        {
                            // who is already hurt stays hurt
                            p.OnLeave |= !Injured(p);
                            p.InjuredUntil = Math.Max(p.InjuredUntil, State.Date + n);
                        }
                        break;
                    case "Next":
                        State.Scheduled.Add(new Scheduled { EventId = effect.Event, Date = State.Date + n, PlayerId = item.PlayerId });
                        break;
                    case "Drill":
                        // of the way the team plays now
                        if (Data.Plan != null && State.Lineup != null)
                        {
                            Approach now = State.Lineup.Approach;
                            int before = Rehearsal(now);
                            Rehearse(now, n);
                            State.RehearsedWeek |= n > 0 ? 1 << (int)now : 0;
                            result.Drill += Rehearsal(now) - before;
                        }
                        break;
                    case "Cash":
                        // never below zero: it takes what there is
                        if (Market != null && State.ClubId >= 0)
                        {
                            int amount = n < 0 ? -Math.Min(-n, Math.Max(0, Cash)) : n;
                            Spend(State.ClubId, -amount);
                            result.Cash += amount;
                        }
                        break;
                    case "Works":
                        // plus brings the delivery closer, never below one round; a job waiting for money has none left
                        ClubBook book = Book;
                        if (book != null && book.Building != 0 && book.RoundsLeft > 0)
                        {
                            int left = book.RoundsLeft;
                            book.RoundsLeft = Math.Max(1, Math.Min(byte.MaxValue, left - n));
                            result.Works += left - book.RoundsLeft;
                        }
                        break;
                    case "Youth":
                        if (State.House.Count > 0)
                        {
                            Youngster kid = State.House[(int)rng.Below((uint)State.House.Count)];
                            result.Youth += Move(ref kid.Bonus, n, -GrowthLimit, GrowthLimit);
                        }
                        break;
                    case "Promise":
                        PromiseKind kind = KindOf(effect.Event);
                        if (CanPromise(item.PlayerId, kind))
                        {
                            AddPromise(item.PlayerId, kind);
                            result.Promise = kind;
                        }
                        break;
                }
            }
            return result;
        }

        private static int Move(ref int value, int amount, int min, int max)
        {
            int before = value;
            value = Math.Max(min, Math.Min(max, value + amount));
            return value - before;
        }

        /// <summary>The change of who moved most: the arrow shows what happened, not what was asked.</summary>
        private static int MoveAll(List<PlayerState> players, Func<PlayerState, int> move)
        {
            int most = 0;
            foreach (PlayerState p in players)
            {
                int moved = move(p);
                if (Math.Abs(moved) > Math.Abs(most))
                {
                    most = moved;
                }
            }
            return most;
        }

        private bool Injured(PlayerState p) => p.InjuredUntil > State.Date;

        private InboxItem Item(int itemId) =>
            State.Inbox.Find(i => i.Id == itemId) ?? throw new ArgumentException("No such item: " + itemId, nameof(itemId));

        private EventDef Definition(InboxItem item) =>
            Content.FindEvent(item.EventId) ?? throw new InvalidOperationException("Unknown event: " + item.EventId);

        private string Fill(string text, InboxItem item)
        {
            if (text.IndexOf('{') < 0)
            {
                return text;
            }
            // of the memory: the names of that day, whoever owns the file now
            if (item.Past != null)
            {
                Memory past = item.Past;
                text = text.Replace("{year}", past.Year.ToString(CultureInfo.InvariantCulture))
                    .Replace("{who}", past.PlayerName ?? "");
                if (past.ClubId >= 0)
                {
                    text = text.Replace("{was}", Data.GetClub(past.ClubId).Name);
                }
                if (past.OtherClubId >= 0)
                {
                    text = text.Replace("{them}", Data.GetClub(past.OtherClubId).Name);
                }
            }
            if (item.PlayerId >= 0)
            {
                text = text.Replace("{p}", Data.GetPlayer(item.PlayerId).Name);
            }
            if (item.OpponentId >= 0 && text.Contains("{opp}"))
            {
                text = text.Replace("{opp}", Data.GetClub(item.OpponentId).Name);
            }
            if (State.ClubId >= 0)
            {
                text = text.Replace("{club}", Data.GetClub(State.ClubId).Name);
            }
            if (text.Contains("{goal}"))
            {
                text = text.Replace("{goal}", GoalText(item.Outcome > 0 ? item.Outcome : State.Goal));
            }
            if (text.Contains("{option}"))
            {
                InboxItem closed = State.Inbox.Find(i => i.Id == item.OpponentId);
                string label = closed == null ? "" : Definition(closed).Options[item.Outcome].Label;
                text = text.Replace("{option}", label);
            }
            return text.Replace("{days}", item.Outcome.ToString(CultureInfo.InvariantCulture));
        }

        private string GoalText(int position)
        {
            if (position >= Content.Tuning.GoalLowPosition)
            {
                return "não cair";
            }
            return State.ClubId >= 0 && LevelOf(State.ClubId) == 1 && position <= Content.Tuning.GoalTopPosition
                ? "brigar pelo título"
                : "terminar até o " + position.ToString(CultureInfo.InvariantCulture) + "º";
        }
    }
}
