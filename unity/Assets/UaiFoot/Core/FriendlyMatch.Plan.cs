// The approaches of a match: what is known of each side, the user's change and the chances for the screens.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class FriendlyMatch
    {
        /// <summary>The user's own always; the other side's main one until the reveal, then the real one.</summary>
        public Approach? KnownApproach(int side)
        {
            SidePlan plan = State.Teams[side].Plan;
            if (plan == null)
            {
                return null;
            }
            return side == State.UserSide || State.ApproachRevealed ? plan.Approach : plan.Main;
        }

        /// <summary>With what is really on the pitch.</summary>
        public DuelResult DuelFor(int side)
        {
            SidePlan mine = State.Teams[side].Plan, theirs = State.Teams[1 - side].Plan;
            return mine == null || theirs == null ? DuelResult.Even : Approaches.Duel(mine.Approach, theirs.Approach);
        }

        /// <summary>One per half; in a break the change is free.</summary>
        public int ApproachChangesLeft
        {
            get
            {
                Team team = State.UserSide < 0 ? null : State.Teams[State.UserSide];
                if (team?.Plan == null || Finished || State.Phase == MatchPhase.PenaltyShootout)
                {
                    return 0;
                }
                return State.InBreak || (team.ChangedHalves & 1 << State.Half) == 0 ? 1 : 0;
            }
        }

        /// <summary>Takes effect some minutes later, at half time with the next half; the refusal is in Portuguese.</summary>
        public CommandResult ChangeApproach(Approach approach) => Command(() => _live.ChangeApproach(approach));

        /// <summary>100 = Equilibrada against Equilibrada with no duel. The other side counts as it is known.</summary>
        public (int Ours, int Theirs) ChancePercent(int side)
        {
            if (_data.Plan == null)
            {
                return (100, 100);
            }
            return _data.Plan.Percent(Posture(side), Known(side), Posture(1 - side), Known(1 - side));
        }

        // the screen must not give away, through its bars, the change not told yet
        private SidePlan Known(int side)
        {
            SidePlan plan = State.Teams[side].Plan;
            Approach? known = KnownApproach(side);
            if (plan == null || known == plan.Approach)
            {
                return plan;
            }
            SidePlan shown = plan.Clone();
            shown.Approach = plan.Main;
            shown.Rehearsal = _data.Plan.RehearsalAi[0];
            return shown;
        }

        /// <summary>The menu's friendly: each side plays what suits it best, equally rehearsed in all five.</summary>
        private static SidePlan FriendlyPlan(FriendlyData data, Lineup lineup)
        {
            if (data.Plan == null)
            {
                return null;
            }
            int[] fits = data.Plan.Fits(data, PlanRules.OutfieldOf(lineup));
            var rehearsals = new int[fits.Length];
            for (int a = 0; a < rehearsals.Length; a++)
            {
                rehearsals[a] = data.Plan.RehearsalFriendly;
            }
            Approach main = PlanRules.Preferred(fits).Main;
            var plan = new SidePlan { Main = main, Rehearsals = rehearsals, Fits = fits };
            plan.Use(main);
            return plan;
        }
    }

    internal sealed partial class MatchState
    {
        /// <summary>From the reveal minute on, the other side's real approach is known.</summary>
        public bool ApproachRevealed;

        public int Half =>
            Phase == MatchPhase.SecondHalf ? 1 : Phase == MatchPhase.ExtraFirstHalf ? 2 : Phase == MatchPhase.ExtraSecondHalf ? 3 : 0;

        /// <summary>Between two halves, or with the next one not begun.</summary>
        public bool InBreak =>
            Phase == MatchPhase.HalfTime || Phase == MatchPhase.ExtraHalfTime || (MinuteOfHalf == 0 && Phase != MatchPhase.FirstHalf);

        public string AskApproach(int side, Approach approach)
        {
            Team team = Teams[side];
            if (team.Plan == null)
            {
                return "Esta partida não tem jeito de jogar.";
            }
            if ((int)approach < 0 || (int)approach >= Approaches.Count)
            {
                return "Esse jeito não existe.";
            }
            if ((team.NextApproach ?? team.Plan.Approach) == approach)
            {
                return "O time já vai jogar assim.";
            }
            if (!InBreak)
            {
                if ((team.ChangedHalves & 1 << Half) != 0)
                {
                    return "Uma troca por tempo, chefe.";
                }
                team.ChangedHalves |= 1 << Half;
            }
            team.NextApproach = approach;
            team.ChangeIn = InBreak ? 1 : Data.Plan.ApproachDelayMinutes;
            return null;
        }

        /// <summary>Before each minute is played: changes that are due, and the reveal.</summary>
        private void TickApproaches(List<EngineEvent> events)
        {
            if (Data.Plan == null)
            {
                return;
            }
            bool reveal = !ApproachRevealed && (Phase != MatchPhase.FirstHalf || MinuteOfHalf >= Data.Plan.RevealMinute);
            for (int side = 0; side < 2; side++)
            {
                Team team = Teams[side];
                if (team.NextApproach.HasValue && --team.ChangeIn <= 0)
                {
                    team.Plan.Use(team.NextApproach.Value);
                    team.NextApproach = null;
                    events.Add(ApproachEvent(side));
                }
                // the user knows their own
                if (reveal && side != UserSide && team.Plan != null && team.Plan.Approach != team.Plan.Main)
                {
                    events.Add(ApproachEvent(side));
                }
            }
            ApproachRevealed |= reveal;
        }

        private EngineEvent ApproachEvent(int side)
        {
            EngineEvent e = Play(MatchEventKind.ApproachChanged, side, -1);
            e.Detail = (int)Teams[side].Plan.Approach;
            return e;
        }
    }
}
