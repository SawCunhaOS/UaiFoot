// What is known of an opponent before the match: one strength, one weakness (docs/design/tactics.md).
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const int SuggestFirstGames = 3;
        private const int SuggestAfterDefeats = 2;

        /// <param name="clubId">Any club of the data: a cup brings some from outside the divisions.</param>
        public ScoutReport Scout(int clubId)
        {
            // from outside, the sectors are compared with the last division
            int level = LevelOf(clubId) == 0 ? State.Divisions.Length : LevelOf(clubId);
            var report = new ScoutReport { ClubId = clubId, Weak = Array.Empty<Approach>(), Gap = GapOf(clubId) };
            if (Data.Plan == null)
            {
                return report;
            }
            (report.Main, report.Second) = PlanRules.Preferred(UsualFits(clubId));
            report.Weak = Approaches.LosesTo(report.Main);
            report.Weakest = WeakestSector(clubId, level);
            report.SuggestedPosture = Data.Plan.AiPosture(-report.Gap);
            Approach? habit = KnownWay();
            report.KnowsYourWay = habit.HasValue
                && (Approaches.Duel(report.Main, habit.Value) == DuelResult.Won
                    || Approaches.Duel(report.Second, habit.Value) == DuelResult.Won);
            if (State.GamesInCharge < SuggestFirstGames || State.ResultStreak <= -SuggestAfterDefeats)
            {
                // of the two that beat them, the one the team knows better
                Approach best = report.Weak[0];
                report.Suggestion = Rehearsal(report.Weak[1]) > Rehearsal(best) ? report.Weak[1] : best;
            }
            return report;
        }

        /// <summary>The user's next ones, league and cup, not played yet, by date.</summary>
        public IReadOnlyList<Fixture> NextFixtures(int count)
        {
            var next = new List<Fixture>();
            int level = LevelOf(State.ClubId);
            if (level == 0)
            {
                return next;
            }
            foreach (Fixture f in State.Divisions[level - 1].Fixtures)
            {
                if (!f.Played && (f.Home == State.ClubId || f.Away == State.ClubId))
                {
                    next.Add(f);
                }
            }
            foreach (CupState cup in State.Cups)
            {
                foreach (Fixture f in cup.Ties)
                {
                    if (!f.Played && (f.Home == State.ClubId || f.Away == State.ClubId))
                    {
                        next.Add(f);
                    }
                }
            }
            next.Sort((a, b) => a.Date != b.Date ? a.Date.CompareTo(b.Date) : a.Id.CompareTo(b.Id));
            if (next.Count > count)
            {
                next.RemoveRange(count, next.Count - count);
            }
            return next;
        }

        /// <summary>Percent, against its main approach and its kick-off posture.</summary>
        public (int Ours, int Theirs) PreviewChances(int clubId, Approach mine, Posture posture)
        {
            PlanRules plan = Data.Plan;
            if (plan == null || State.Lineup == null)
            {
                return (100, 100);
            }
            int[] usual = UsualFits(clubId);
            Approach main = PlanRules.Preferred(usual).Main;
            var me = new SidePlan { Approach = mine, Rehearsal = Rehearsal(mine), FitBps = LineupFits()[(int)mine] };
            var them = new SidePlan { Approach = main, Rehearsal = plan.RehearsalAi[0], FitBps = usual[(int)main] };
            foreach (Fixture f in NextFixtures(int.MaxValue))
            {
                if (f.Home == clubId || f.Away == clubId)
                {
                    DivisionEdge(f, State.ClubId, me);
                    DivisionEdge(f, clubId, them);
                    break;
                }
            }
            return plan.Percent(posture, me, plan.AiPosture(GapOf(clubId)), them);
        }

        /// <summary>The kick-off posture of an AI club, by the strength and who plays at home.</summary>
        private Posture KickOffPosture(int clubId, int opponentId, bool home) =>
            Data.Plan.AiPosture(Strength(clubId) - Strength(opponentId)
                + (home ? Data.Plan.AiHomeGap : -Data.Plan.AiHomeGap));

        /// <summary>Their strength less the user's, with home and away of the next meeting when there is one.</summary>
        private int GapOf(int clubId)
        {
            if (LevelOf(State.ClubId) == 0)
            {
                return 0;
            }
            int gap = Strength(clubId) - Strength(State.ClubId);
            foreach (Fixture f in NextFixtures(int.MaxValue))
            {
                if (f.Home == clubId || f.Away == clubId)
                {
                    return gap + (Data.Plan == null ? 0 : f.Home == clubId ? Data.Plan.AiHomeGap : -Data.Plan.AiHomeGap);
                }
            }
            return gap;
        }

        /// <summary>The sector furthest below the mean of the division.</summary>
        private Sector WeakestSector(int clubId, int level)
        {
            int[] own = SectorStrengths(clubId);
            var mean = new int[own.Length];
            int[] clubs = State.Divisions[level - 1].ClubIds;
            foreach (int id in clubs)
            {
                int[] their = SectorStrengths(id);
                for (int s = 0; s < mean.Length; s++)
                {
                    mean[s] += their[s];
                }
            }
            int weakest = 0;
            for (int s = 1; s < own.Length; s++)
            {
                weakest = own[s] * clubs.Length - mean[s] < own[weakest] * clubs.Length - mean[weakest] ? s : weakest;
            }
            return (Sector)weakest;
        }

        /// <summary>Mean strength of the usual eleven by sector, in the order of <see cref="Sector"/>.</summary>
        private int[] SectorStrengths(int clubId)
        {
            var sum = new int[4];
            var count = new int[4];
            foreach (Starter s in Data.GetClub(clubId).DefaultLineup.Starters)
            {
                Sector sector = s.Position == Core.Position.Gol ? Sector.Goalkeeper
                    : s.Position <= Core.Position.Ala ? Sector.Defence
                    : s.Position <= Core.Position.Mei ? Sector.Midfield
                    : Sector.Attack;
                sum[(int)sector] += Positions.Strength(Data.GetPlayer(s.PlayerId), s.Position, Data.PlayerRules) / 100;
                count[(int)sector]++;
            }
            for (int s = 0; s < sum.Length; s++)
            {
                // a sector nobody plays is not a weakness
                sum[s] = count[s] == 0 ? 100 : sum[s] / count[s];
            }
            return sum;
        }
    }
}
