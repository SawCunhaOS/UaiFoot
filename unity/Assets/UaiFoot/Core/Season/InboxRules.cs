// Which decision arrives, and when: the days of the week, the triggers and the subjects of inbox-events.md (T008-P1).
using System;
using System.Collections.Generic;
using System.Linq;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const int InboxTag = 41;
        private const uint DrawPurpose = 1;
        private const uint OutcomePurpose = 2;
        // a drawn day sits in State.Scheduled with no event: PlayerId 0 while waiting, -1 once spent
        private const int SlotWaiting = 0;
        private const int SlotSpent = -1;

        /// <summary>At most one decision a day: a follow-up due today, or the event of a drawn day.</summary>
        private bool DeliverDecision()
        {
            if (State.ClubId < 0 || (State.Phase != CareerPhase.Preseason && State.Phase != CareerPhase.InSeason))
            {
                return false;
            }
            int today = State.Date;
            DivisionState division = State.Divisions[LevelOf(State.ClubId) - 1];
            // the days the user's club plays, cups included, and the league's
            List<int> matchDays = division.Fixtures.Select(f => f.Date)
                .Concat(State.Cups.SelectMany(c => c.Ties)
                    .Where(f => f.Home == State.ClubId || f.Away == State.ClubId).Select(f => f.Date))
                .Distinct().OrderBy(d => d).ToList();
            if (matchDays.Contains(today))
            {
                return false;
            }
            // day 0 (01/01/1970) was a Thursday
            int monday = today - (today + 3) % 7;
            DrawWeek(monday, matchDays);
            // the chase of a broken promise has a term: it comes even with the box full
            bool full = State.Inbox.Count(i => i.Chosen == Unanswered) >= Content.Tuning.MaxOpenDecisions;
            Scheduled follow = State.Scheduled.Find(s => s.EventId == PromiseChaseEvent && s.Date <= today);
            if (full && follow == null)
            {
                return false;
            }

            var rng = SeedTree.Stream(State.Seed, InboxTag, DrawPurpose, today, 0, 0);
            follow = follow ?? State.Scheduled.Find(s => s.EventId.Length > 0 && s.Date <= today);
            if (follow != null)
            {
                State.Scheduled.Remove(follow);
                EventDef def = Content.FindEvent(follow.EventId);
                // gone if the event left the file, or the player left the squad
                if (def != null && (follow.PlayerId < 0 || Squad(State.ClubId).Contains(follow.PlayerId)))
                {
                    // a follow-up takes the place of a drawn one, so the week keeps its two or three
                    Scheduled next = State.Scheduled.Find(s => s.EventId.Length == 0 && s.PlayerId == SlotWaiting && s.Date >= today);
                    if (next != null)
                    {
                        next.PlayerId = SlotSpent;
                    }
                    Deliver(def, follow.PlayerId, matchDays);
                    return true;
                }
            }

            if (full)
            {
                return false;
            }
            Scheduled slot = State.Scheduled.Find(s => s.EventId.Length == 0 && s.PlayerId == SlotWaiting && s.Date == today);
            if (slot == null)
            {
                return false;
            }
            slot.PlayerId = SlotSpent;
            return DrawEvent(rng, matchDays);
        }

        private void DrawWeek(int monday, List<int> matchDays)
        {
            if (State.Scheduled.Any(s => s.EventId.Length == 0 && s.Date >= monday))
            {
                return;
            }
            State.Scheduled.RemoveAll(s => s.EventId.Length == 0);
            // Monday to Saturday, from today on: the first week starts after its Monday
            var days = new List<int>();
            for (int day = State.Date; day < monday + 6; day++)
            {
                if (!matchDays.Contains(day))
                {
                    days.Add(day);
                }
            }
            var rng = SeedTree.Stream(State.Seed, InboxTag, DrawPurpose, monday, 0, null);
            int count = Content.Tuning.DecisionsPerWeek + (rng.Below(100) < Content.Tuning.ExtraDecisionChance ? 1 : 0);
            // a week with a cup tie of ours has less talk
            count = !CupWeekFrom(monday) ? count
                : ContinentalWeekFrom(monday) ? Content.ContinentalRules.WeekDecisions : Rules.WeekDecisions;
            var drawn = new List<int>();
            while (drawn.Count < count && days.Count > 0)
            {
                int at = (int)rng.Below((uint)days.Count);
                drawn.Add(days[at]);
                days.RemoveAt(at);
            }
            drawn.Sort();
            State.Scheduled.AddRange(drawn.Select(d => new Scheduled { EventId = "", Date = d, PlayerId = SlotWaiting }));
        }

        /// <summary>By weight, first among those not seen this season, then among those old enough to come back.</summary>
        internal bool DrawEvent(ChaCha8Rng rng, List<int> matchDays)
        {
            ChaCha8Rng back = Recalls();
            if (back != null && DrawPastEvent(back, matchDays))
            {
                return true;
            }
            int seasonStart = State.SeasonStart;
            var fresh = new List<(EventDef Def, List<int> Who)>();
            var again = new List<(EventDef Def, List<int> Who)>();
            foreach (EventDef def in Content.Events)
            {
                if (def.Notice || def.Weight <= 0 || (def.NeedsTactics && Data.Plan == null)
                    || (def.NeedsMarket && Market == null) || (def.NeedsClub && ClubData == null) || !Triggered(def.When)
                    || State.Inbox.Any(i => i.Chosen == Unanswered && i.EventId == def.Id))
                {
                    continue;
                }
                List<int> who = def.Subject == "None" ? null : Subjects(def.Subject);
                // the news of who went up is about him, not about any other of the house
                if (who != null && def.When == "YouthUp")
                {
                    who = who.Where(JustUp).ToList();
                }
                // no room for the word: the whole event stays out
                foreach (EventEffect effect in def.Options.SelectMany(o => o.Outcomes).SelectMany(o => o.Effects))
                {
                    if (effect.Kind == "Promise")
                    {
                        who = who.Where(id => CanPromise(id, KindOf(effect.Event))).ToList();
                    }
                }
                if (who != null && who.Count == 0)
                {
                    continue;
                }
                Seen seen = State.Seen.Find(s => s.EventId == def.Id);
                if (seen == null || seen.Date < seasonStart)
                {
                    fresh.Add((def, who));
                }
                else if (State.Date - seen.Date >= Content.Tuning.RepeatMinDays)
                {
                    again.Add((def, who));
                }
            }
            List<(EventDef Def, List<int> Who)> pool = fresh.Count > 0 ? fresh : again;
            // in a week of a cup tie the talk of the cup comes first, new or not
            if (CupWeekFrom(State.Date - (State.Date + 3) % 7))
            {
                List<(EventDef Def, List<int> Who)> cup = fresh.Where(c => c.Def.AboutCups).ToList();
                cup = cup.Count > 0 ? cup : again.Where(c => c.Def.AboutCups).ToList();
                pool = cup.Count > 0 ? cup : pool;
            }
            if (pool.Count == 0)
            {
                return false;
            }
            int roll = (int)rng.Below((uint)pool.Sum(c => c.Def.Weight));
            int pick = 0;
            while (roll >= pool[pick].Def.Weight)
            {
                roll -= pool[pick].Def.Weight;
                pick++;
            }
            List<int> subjects = pool[pick].Who;
            InboxItem item = Deliver(pool[pick].Def, subjects == null ? -1 : subjects[(int)rng.Below((uint)subjects.Count)],
                matchDays);
            if (back != null)
            {
                Recall(item, back);
            }
            return true;
        }

        private InboxItem Deliver(EventDef def, int playerId, List<int> matchDays)
        {
            // the deadline is some days ahead, and never past the eve of the next match
            int deadline = State.Date + Content.Tuning.DecisionDays;
            int next = matchDays.FirstOrDefault(d => d > State.Date);
            if (next > 0)
            {
                deadline = Math.Min(deadline, next - 1);
            }
            var item = new InboxItem
            {
                EventId = def.Id,
                PlayerId = playerId,
                OpponentId = NextOpponent(),
                Deadline = deadline,
                Chosen = Unanswered,
            };
            AddItem(item);
            Seen seen = State.Seen.Find(s => s.EventId == def.Id);
            if (seen == null)
            {
                State.Seen.Add(new Seen { EventId = def.Id, Date = State.Date });
            }
            else
            {
                seen.Date = State.Date;
            }
            return item;
        }

        private int NextOpponent()
        {
            Fixture next = NextFixture;
            if (next == null)
            {
                return -1;
            }
            return next.Home == State.ClubId ? next.Away : next.Home;
        }

        internal bool Triggered(string when)
        {
            Tuning t = Content.Tuning;
            Fixture[] fixtures = State.Divisions[LevelOf(State.ClubId) - 1].Fixtures;
            List<Fixture> mine = fixtures.Where(f => f.Home == State.ClubId || f.Away == State.ClubId).ToList();
            Fixture last = mine.LastOrDefault(f => f.Played && f.Date <= State.Date);
            int margin = 0;
            bool recent = last != null && State.Date - last.Date <= t.RecentResultDays;
            if (recent)
            {
                margin = (last.HomeGoals - last.AwayGoals) * (last.Home == State.ClubId ? 1 : -1);
            }
            switch (when)
            {
                case "Any": return true;
                case "Preseason": return State.Date < fixtures.Min(f => f.Date);
                case "AfterWin": return margin > 0;
                case "AfterLoss": return margin < 0;
                case "AfterBigLoss": return margin <= -t.BigLossGoals;
                case "WinStreak": return State.ResultStreak >= t.StreakFrom;
                case "LossStreak": return State.ResultStreak <= -t.StreakFrom;
                case "DerbyWeek": return NextOpponent() >= 0 && Content.IsDerby(State.ClubId, NextOpponent());
                case "TopFour": return mine.Count(f => f.Played) >= t.TableTriggerRound && Position() <= 4;
                case "BottomFour":
                    return mine.Count(f => f.Played) >= t.TableTriggerRound
                        && Position() > State.Divisions[LevelOf(State.ClubId) - 1].ClubIds.Length - 4;
                case "LowBoard": return State.Board < t.LowBoard;
                case "LowCrowd": return State.Crowd < t.LowCrowd;
                case "HighCrowd": return State.Crowd > t.HighCrowd;
                case "FocusPhysical": return State.Focus == Focus.Physical;
                case "FocusTactical": return State.Focus == Focus.Tactical;
                case "FocusRest": return State.Focus == Focus.Rest;
                case "SameStyle": return KnownWay().HasValue;
                case "StyleWon": return margin > 0 && State.LastDuel == (int)DuelResult.Won && State.LastDuelDate == last.Date;
                case "StyleLost": return margin < 0 && State.LastDuel == (int)DuelResult.Lost && State.LastDuelDate == last.Date;
                case "WindowOpen": return Window.Open;
                case "WindowClosing": return Window.Open && Window.DaysLeft <= Market.LastDays;
                case "BoughtRecently": return Recent(d => d.To == State.ClubId);
                case "SoldRecently": return Recent(d => d.From == State.ClubId && d.Kind == DealKind.Transfer);
                case "CashLow": return Cash < Market.LowCashRounds * WageBill(State.ClubId);
                case "CashHigh": return Cash > Market.HighCashRounds * WageBill(State.ClubId);
                case "FacingFormer": return FacingFormer();
                case "CupDraw": return AliveIn(Cup.National) && State.Date - NationalDrawDate() <= CupNewsDays;
                case "CupWeek": return CupTieAhead() is Fixture soon && soon.Date - State.Date <= CupWeekDays;
                case "GiantWeek": return CupTieAhead() is Fixture big && StepsAbove(Other(big)) > 0;
                case "CupWon": return CupTieBehind(CupNewsDays) is Fixture won && won.Winner == State.ClubId;
                case "CupLost": return CupTieBehind(CupNewsDays) is Fixture lost && lost.Winner != State.ClubId;
                case "CupFinal": return CupTieAhead() is Fixture end && end.Cup == Cup.National && IsFinal(end);
                case "CupDerby": return CupTieAhead() is Fixture near && Content.IsDerby(State.ClubId, Other(near));
                case "AwayTrip":
                    return CupTieAhead() is Fixture trip && trip.Away == State.ClubId
                        && Data.GetClub(trip.Home).State != Data.GetClub(State.ClubId).State;
                case "StateWeek": return NextFixture?.Cup == Cup.State;
                case "StateFinal": return NextFixture is Fixture last8 && last8.Cup == Cup.State && IsFinal(last8);
                case "AfterExtraTime": return CupTieBehind(ExtraTimeDays) is Fixture longer && longer.ExtraTime;
                case "Building": return Book != null && Book.Building != 0;
                case "BuildDone": return Book != null && Book.Delivered > 0 && State.Date - Book.Delivered <= ClubNewsDays;
                case "SponsorOn": return State.Sponsor != null;
                case "NoSponsor": return ClubData != null && State.Sponsor == null;
                case "YouthTrial": return State.Candidates.Count > 0;
                case "YouthUp": return Squad(State.ClubId).Any(JustUp);
                // the week after a round the board talks about
                case "MonthReview":
                    return ClubData != null && last != null && last.Round % ClubData.TalkEveryRounds == 0
                        && State.Date - last.Date <= ClubNewsDays;
                case "ContinentSoon":
                    return MyContinental().Any(f => !f.Played && f.Date - State.Date <= ContinentSoonDays);
                case "ContinentWon": return ContinentalBehind() is Fixture abroad && abroad.Winner == State.ClubId;
                // a drawn group game is neither
                case "ContinentLost":
                    return ContinentalBehind() is Fixture beaten && beaten.Winner >= 0 && beaten.Winner != State.ClubId;
                case "Chain": return false;
                default:
                    // those that look back come out through the memory alone
                    return PastTriggers.ContainsKey(when)
                        ? false
                        : throw new InvalidOperationException("Unknown trigger: " + when);
            }
        }

        private const int ClubNewsDays = 7;

        // promoted from the house a few days ago: what a promotion leaves is the date he joined
        private bool JustUp(int playerId)
        {
            PlayerState p = Player(playerId);
            return p.Homegrown && p.Joined > 0 && State.Date - p.Joined <= ClubNewsDays;
        }

        private const int CupNewsDays = 3;
        private const int ExtraTimeDays = 2;
        private const int CupWeekDays = 6;
        private const int ContinentSoonDays = 13;
        private const int ContinentNewsDays = 6;

        private int Other(Fixture f) => f.Home == State.ClubId ? f.Away : f.Home;

        private static bool IsFinal(Fixture f) => (f.Cup == Cup.State ? 8 : 64) >> f.Round == 1;

        private bool Mine(Fixture f) => f.Home == State.ClubId || f.Away == State.ClubId;

        private IEnumerable<Fixture> MyTies() => State.Cups.SelectMany(c => c.Ties).Where(Mine);

        // what is said of "the cup" is not about the continental one, which has triggers of its own
        private Fixture CupTieAhead() => MyTies().Where(f => f.Cup != Cup.Continental && !f.Played).OrderBy(f => f.Date).FirstOrDefault();

        private Fixture CupTieBehind(int days) =>
            MyTies().Where(f => f.Cup != Cup.Continental && f.Played && State.Date - f.Date <= days).OrderBy(f => f.Date).LastOrDefault();

        private IEnumerable<Fixture> MyContinental() => MyTies().Where(f => f.Cup == Cup.Continental);

        private Fixture ContinentalBehind() =>
            MyContinental().Where(f => f.Played && State.Date - f.Date <= ContinentNewsDays).OrderBy(f => f.Date).LastOrDefault();

        // the day the phase being played was drawn: the first at the first league round, the others when one ends
        private int NationalDrawDate()
        {
            CupState cup = FindCup(Cup.National);
            if (cup.Phase <= 1)
            {
                return State.Divisions[0].Fixtures.Min(f => f.Date);
            }
            return cup.Ties.Where(f => f.Round == cup.Phase - 1).Max(f => f.Date);
        }

        // whether the week that begins on this day has a cup tie of ours
        private bool CupWeekFrom(int monday) => MyTies().Any(f => f.Date >= monday && f.Date < monday + 7);

        private bool ContinentalWeekFrom(int monday) =>
            MyTies().Any(f => f.Cup == Cup.Continental && f.Date >= monday && f.Date < monday + 7);

        // a signing or a sale of the last days; renewals and the year turning are not one
        private bool Recent(Func<Deal, bool> which) =>
            State.Deals.Any(d => State.Date - d.Date <= Market.RecentDays && which(d)
                && (d.Kind == DealKind.Transfer || d.Kind == DealKind.Loan || d.Kind == DealKind.Free));

        private bool FacingFormer()
        {
            int next = NextOpponent();
            return next >= 0 && State.Deals.Any(d => d.From == State.ClubId && d.To == next
                && d.Kind == DealKind.Transfer && ClubOf(d.PlayerId) == next);
        }

        private int Position() => Table(LevelOf(State.ClubId)).First(r => r.ClubId == State.ClubId).Position;

        /// <summary>The user's starters, goalkeeper first; empty before there is a lineup.</summary>
        private List<int> StarterIds() =>
            State.Lineup?.Starters?.Select(s => s.PlayerId).Where(id => Squad(State.ClubId).Contains(id)).ToList()
            ?? new List<int>();

        internal List<int> Subjects(string subject)
        {
            Tuning t = Content.Tuning;
            // only "Injured" talks about someone who cannot play
            if (subject == "Injured")
            {
                return Squad(State.ClubId).Where(id => Injured(Player(id))).ToList();
            }
            IEnumerable<int> fit = Squad(State.ClubId).Where(id => !Injured(Player(id)));
            int age(int id) => Age(id);
            switch (subject)
            {
                case "Any": return fit.ToList();
                case "Starter": return fit.Intersect(StarterIds()).ToList();
                case "Keeper": return fit.Intersect(StarterIds().Take(1)).ToList();
                case "Tired": return fit.Where(id => Player(id).Condition < t.TiredCondition).ToList();
                case "Booked": return fit.Where(id => Player(id).Yellows >= t.YellowsToSuspend - 1).ToList();
                case "Benched": return fit.Where(id => Player(id).UnusedInRow >= t.BenchedMatches).ToList();
                case "Scorer": return fit.Where(id => Player(id).LastGoals > 0).ToList();
                case "LowMorale": return fit.Where(id => Player(id).Morale < t.LowMorale).ToList();
                case "Veteran": return fit.Where(id => age(id) >= t.VeteranAge).ToList();
                case "Youngster": return fit.Where(id => age(id) <= t.YoungsterAge).ToList();
                case "Newcomer":
                    return fit.Where(id => Player(id).Joined >= YearStart && Player(id).Joined > 0
                        && State.Date - Player(id).Joined <= Market.NewcomerDays).ToList();
                case "Academy": return fit.Where(id => Player(id).Homegrown).ToList();
                case "OnLoan": return fit.Where(id => Player(id).OwnerId != State.ClubId).ToList();
                case "Expiring":
                    return fit.Where(id => Player(id).ContractYear <= State.Year && Player(id).OwnerId == State.ClubId)
                        .ToList();
                default:
                    return Enum.TryParse(subject, out Trait trait)
                        ? fit.Where(id => TraitOf(id) == trait).ToList()
                        : throw new InvalidOperationException("Unknown subject: " + subject);
            }
        }
    }
}
