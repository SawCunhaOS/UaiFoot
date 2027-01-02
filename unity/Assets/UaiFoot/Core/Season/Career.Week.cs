// The week between two matches: focus, rehearsal of the approaches and what each side takes to the pitch
// (docs/design/tactics.md). Without tactics.json none of this moves.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const int AiDraw = 1;
        private const int TacticsTag = 42;

        public int Rehearsal(Approach approach) =>
            State.Rehearsal.Length == 0 ? 0 : State.Rehearsal[(int)approach];

        /// <summary>With the lineup in State.Lineup.</summary>
        public ApproachFit Fit(Approach approach) =>
            Data.Plan == null || State.Lineup == null
                ? ApproachFit.Manages
                : Data.Plan.FitOf(LineupFits()[(int)approach]);

        public Approach BestFit =>
            Data.Plan == null || State.Lineup == null ? Approach.ShortPassing : PlanRules.Preferred(LineupFits()).Main;

        /// <summary>Any day. Another focus starts its count of days; another approach to drill does not.</summary>
        public void SetFocus(Focus focus, Approach approach)
        {
            if (State.Focus != focus)
            {
                State.Focus = focus;
                State.FocusDays = 0;
            }
            State.FocusApproach = approach;
        }

        /// <summary>Too many days of the same: the next ones are worth half.</summary>
        public bool FocusTired =>
            Data.Plan != null && (State.WornFocus == (int)State.Focus + 1 || State.FocusDays >= Data.Plan.FocusTiredDays);

        /// <summary>A new club: rehearsal by what suits the eleven, drills on the best one.</summary>
        internal void StartWeeks()
        {
            State.Rehearsal = new int[Approaches.Count];
            ClearWeeks();
            State.Focus = Focus.Tactical;
            State.FocusApproach = Approach.ShortPassing;
            if (Data.Plan == null || State.Lineup == null)
            {
                return;
            }
            (Approach main, Approach second) = PlanRules.Preferred(LineupFits());
            for (int a = 0; a < State.Rehearsal.Length; a++)
            {
                State.Rehearsal[a] = Data.Plan.RehearsalStart[a == (int)main ? 0 : a == (int)second ? 1 : 2];
            }
            State.FocusApproach = State.Lineup.Approach = main;
        }

        /// <summary>A new season at the same club.</summary>
        internal void AgeRehearsal()
        {
            ClearWeeks();
            if (Data.Plan == null)
            {
                return;
            }
            for (int a = 0; a < State.Rehearsal.Length; a++)
            {
                int now = State.Rehearsal[a];
                State.Rehearsal[a] = Math.Max(Data.Plan.RehearsalYearMin, now - now * Data.Plan.RehearsalYearLossPercent / 100);
            }
        }

        private void ClearWeeks()
        {
            State.RecentApproaches = new[] { -1, -1, -1, -1 };
            State.FocusDays = State.PhysicalDays = State.LastDuel = State.LastDuelDate = State.RehearsedWeek = 0;
            State.WornFocus = 0;
        }

        /// <summary>Monday: what was not used or drilled in the week goes rusty.</summary>
        private void RustWeek()
        {
            if (Data.Plan == null || LevelOf(State.ClubId) == 0)
            {
                return;
            }
            for (int a = 0; a < State.Rehearsal.Length; a++)
            {
                if ((State.RehearsedWeek & 1 << a) == 0)
                {
                    Rehearse((Approach)a, Data.Plan.RehearsalIdle);
                }
            }
            State.RehearsedWeek = 0;
        }

        private void Rehearse(Approach approach, int amount) =>
            State.Rehearsal[(int)approach] = Math.Max(Data.Plan.RehearsalMin,
                Math.Min(Data.Plan.RehearsalMax, State.Rehearsal[(int)approach] + amount));

        /// <summary>One day of the focus, after the natural recovery. The injured neither gain nor lose.</summary>
        internal void TrainDay()
        {
            PlanRules plan = Data.Plan;
            if (plan == null || LevelOf(State.ClubId) == 0)
            {
                return;
            }
            int focus = (int)State.Focus + 1;
            State.FocusDays++;
            if (State.FocusDays > plan.FocusTiredDays)
            {
                State.WornFocus = focus;
            }
            else if (State.WornFocus != focus && State.FocusDays >= plan.FocusFreshDays)
            {
                State.WornFocus = 0;
            }
            bool tired = State.WornFocus == focus;
            // half of one is one every other day
            int Worth(int amount) =>
                !tired ? amount : (amount + (State.FocusDays % 2 == 0 ? Math.Sign(amount) : 0)) / 2;
            bool Every(int days) => State.FocusDays % (tired ? days * 2 : days) == 0;

            var squad = new List<PlayerState>();
            foreach (int id in Squad(State.ClubId))
            {
                PlayerState p = Player(id);
                if (p.InjuredUntil == 0)
                {
                    squad.Add(p);
                }
            }
            switch (State.Focus)
            {
                case Focus.Physical:
                    State.PhysicalDays++;
                    foreach (PlayerState p in squad)
                    {
                        p.Condition = Bar(p.Condition + Worth(plan.FocusConditionPhysical));
                    }
                    break;
                case Focus.Tactical:
                    Rehearse(State.FocusApproach, Worth(plan.RehearsalTraining) + DrillBonusToday());
                    State.RehearsedWeek |= 1 << (int)State.FocusApproach;
                    if (Every(plan.FocusCohesionEveryDays))
                    {
                        ClubState club = Array.Find(State.Clubs, c => c.Id == State.ClubId);
                        club.Cohesion = Math.Max(Tuning.CohesionMin, Math.Min(Tuning.CohesionMax, club.Cohesion + 1));
                    }
                    foreach (PlayerState p in squad)
                    {
                        if (TraitOf(p.Id) != Trait.Hardworker)
                        {
                            p.Condition = Bar(p.Condition + Worth(plan.FocusConditionTactical));
                        }
                    }
                    break;
                default:
                    foreach (PlayerState p in squad)
                    {
                        int times = TraitOf(p.Id) == Trait.Homebody ? 2 : 1;
                        p.Condition = Bar(p.Condition + Worth(plan.FocusConditionRest) * times);
                        if (Every(plan.FocusMoraleEveryDays))
                        {
                            int gain = (p.Morale < plan.LowMorale ? 2 : 1) * times;
                            p.Morale = Morale(p.Morale + TraitMorale(p.Id, gain, MoraleCause.Focus));
                        }
                    }
                    if (Every(plan.RehearsalRestEveryDays))
                    {
                        // what the team knows best is what has the most to forget
                        int best = 0;
                        for (int a = 1; a < State.Rehearsal.Length; a++)
                        {
                            best = State.Rehearsal[a] > State.Rehearsal[best] ? a : best;
                        }
                        Rehearse((Approach)best, -1);
                    }
                    break;
            }
            int extra = UserFixtureToday() == null ? ConditionBonus() : 0;
            foreach (PlayerState p in squad)
            {
                p.Condition = Bar(p.Condition + extra);
            }
        }

        // ---- the match ----

        private int[] LineupFits()
        {
            var outfield = new List<int>(Eleven);
            foreach (SlotChoice s in State.Lineup.Starters)
            {
                if (s.Row >= 0)
                {
                    outfield.Add(s.PlayerId);
                }
            }
            return Data.Plan.Fits(Data, outfield);
        }

        /// <summary>An AI club plays what suits its usual eleven.</summary>
        private int[] UsualFits(int clubId) =>
            Data.Plan.Fits(Data, PlanRules.OutfieldOf(Data.GetClub(clubId).DefaultLineup));

        /// <summary>The user's four last matches all with the same approach; null if not.</summary>
        private Approach? KnownWay()
        {
            int last = State.RecentApproaches[State.RecentApproaches.Length - 1];
            return last >= 0 && Array.TrueForAll(State.RecentApproaches, a => a == last) ? (Approach?)last : null;
        }

        internal SidePlan PlanFor(Fixture fixture, int clubId)
        {
            PlanRules plan = Data.Plan;
            if (plan == null)
            {
                return null;
            }
            if (clubId == State.ClubId)
            {
                int[] fits = LineupFits();
                var mine = new SidePlan
                {
                    Main = State.Lineup.Approach,
                    Rehearsals = (int[])State.Rehearsal.Clone(),
                    Fits = fits,
                    InjuryBps = (State.PhysicalDays >= plan.PhysicalDaysForInjury ? plan.PhysicalInjuryBps : 10000)
                        * InjuryPercent(fixture, clubId) / 100,
                };
                mine.Use(State.Lineup.Approach);
                CupAdjust(fixture, clubId, mine);
                return mine;
            }
            int[] usual = UsualFits(clubId);
            (Approach main, Approach second) = PlanRules.Preferred(usual);
            Approach chosen = SeedTree.Stream(State.Seed, TacticsTag, AiDraw, fixture.Date, (uint)clubId, null).Below(100)
                < (uint)plan.AiMainPercent ? main : second;
            // who plays the user reads their habit: it beats the draw
            bool meetsUser = fixture.Home == State.ClubId || fixture.Away == State.ClubId;
            Approach? habit = meetsUser ? KnownWay() : null;
            // a former player of the user needs only the last match to know what is coming
            int lastWay = State.RecentApproaches[State.RecentApproaches.Length - 1];
            if (meetsUser && lastWay >= 0 && CoachOf(clubId) != null)
            {
                habit = (Approach)lastWay;
            }
            if (habit.HasValue)
            {
                chosen = Approaches.Duel(main, habit.Value) == DuelResult.Won ? main
                    : Approaches.Duel(second, habit.Value) == DuelResult.Won ? second
                    : chosen;
            }
            var theirs = new SidePlan
            {
                Approach = chosen,
                Main = main,
                Rehearsal = plan.RehearsalAi[chosen == main ? 0 : 1],
                FitBps = usual[(int)chosen],
            };
            CupAdjust(fixture, clubId, theirs);
            return theirs;
        }

        // with cups: fewer injuries everywhere; and in a cup, each division of difference helps the side above and costs the one below (docs/design/cups.md)
        private void CupAdjust(Fixture fixture, int clubId, SidePlan side)
        {
            if (Rules == null)
            {
                return;
            }
            // more matches in the year, so each one hurts less: the season keeps its number of injuries
            side.InjuryBps = side.InjuryBps * Rules.InjuryPercent / 100;
            if (fixture.Cup == Cup.None)
            {
                return;
            }
            int other = fixture.Home == clubId ? fixture.Away : fixture.Home;
            int edge = (Depth(other) - Depth(clubId)) * Rules.StepBps;
            side.FitBps += edge;
            if (side.Fits != null)
            {
                // a copy: the fits of the lineup are not this match's
                var fits = (int[])side.Fits.Clone();
                for (int i = 0; i < fits.Length; i++)
                {
                    fits[i] += edge;
                }
                side.Fits = fits;
            }
        }

        /// <summary>What the user's match leaves: rehearsal, habit, the duel and the crowd.</summary>
        internal void ApplyPlan(Fixture fixture, FriendlyMatch match, RoundReport report)
        {
            if (Data.Plan == null)
            {
                return;
            }
            int side = fixture.Home == State.ClubId ? 0 : 1;
            SidePlan played = match.Live.State.Teams[side].Plan;
            if (played == null)
            {
                return;
            }
            // what was on the pitch from the first whistle, and every change after it
            Approach first = State.Lineup.Approach;
            var used = new HashSet<Approach> { first, played.Approach };
            foreach (MatchEvent e in match.Events)
            {
                if (e.Kind == MatchEventKind.ApproachChanged && e.ClubId == State.ClubId)
                {
                    used.Add((Approach)e.Detail);
                }
            }
            report.Approach = first;
            report.Duel = match.DuelFor(side);
            report.RehearsalBefore = Rehearsal(first);
            foreach (Approach a in used)
            {
                Rehearse(a, Data.Plan.RehearsalMatch);
                State.RehearsedWeek |= 1 << (int)a;
            }
            report.RehearsalAfter = Rehearsal(first);

            int[] recent = State.RecentApproaches;
            Array.Copy(recent, 1, recent, 0, recent.Length - 1);
            recent[recent.Length - 1] = (int)first;
            State.LastDuel = (int)report.Duel;
            State.LastDuelDate = fixture.Date;
            State.PhysicalDays = 0;

            int other = side == 0 ? fixture.Away : fixture.Home;
            if (side == 0 && Strength(State.ClubId) - Strength(other) >= Data.Plan.ParkedBusGap
                && match.Posture(side) == Posture.Retranca)
            {
                State.Crowd = Bar(State.Crowd + Data.Plan.ParkedBusCrowd);
            }
        }
    }
}
