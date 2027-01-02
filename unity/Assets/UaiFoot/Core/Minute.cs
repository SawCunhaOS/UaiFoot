// From crates/core/src/match_sim/minute.rs: one step of the match. Midfield takes the ball, attack against
// defence makes the chance, finishing against the goalkeeper ends it. The order of the draws is the contract.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    internal sealed partial class MatchState
    {
        // engine weights, in basis points
        private const uint ChanceBase = 2600;
        private const uint TackleShare = 1500;
        private const uint FoulShare = 2500;
        private const uint OffsideShare = 400;
        private const int DirectFreeKick = 800;
        private const uint FreeKickBase = 600;
        private const int FoulInBox = 150;
        private const int TackleInBox = 150;
        private const int IrregularGoal = 600;
        private const uint PenaltyBase = 7600;
        private const int PenaltySaved = 7000;
        private const int OwnGoalChance = 150;
        private const int WithAssist = 7000;
        private const int Deflection = 800;
        private const uint DeflectionBonus = 13000;
        private const int OnTargetChance = 5500;
        private const int WoodworkChance = 600;
        private const uint ConversionBase = 2450;
        private const int HardSave = 4000;
        private const int CornerFromSave = 4000;
        private const int CornerFromWoodwork = 5000;
        private const int CornerFromWide = 1500;

        private const int FirstWindow = 15;
        private const int LastWindow = 30;

        /// <summary>
        /// Plays the next step (a minute, a break or one shootout kick) and appends its events.
        /// Does nothing after the final whistle.
        /// </summary>
        public void Step(List<EngineEvent> events)
        {
            PossessionSide = -1;
            // a team that already starts below the minimum does not even kick off
            if (Phase == MatchPhase.Finished || CheckWalkover(events))
            {
                return;
            }
            int half;
            switch (Phase)
            {
                case MatchPhase.FirstHalf:
                    half = 0;
                    break;
                case MatchPhase.HalfTime:
                    Break(events);
                    Phase = MatchPhase.SecondHalf;
                    return;
                case MatchPhase.ExtraFirstHalf:
                    // the break before extra time comes with its first minute
                    if (MinuteOfHalf == 0)
                    {
                        Break(events);
                    }
                    half = 2;
                    break;
                case MatchPhase.ExtraHalfTime:
                    Break(events);
                    Phase = MatchPhase.ExtraSecondHalf;
                    return;
                case MatchPhase.ExtraSecondHalf:
                    half = 3;
                    break;
                case MatchPhase.PenaltyShootout:
                    ShootoutKick(events);
                    return;
                default:
                    half = 1;
                    break;
            }
            MinuteOfHalf++;
            int played = MinuteOfHalf;
            TickApproaches(events);
            ComeBack(false);
            foreach (Team team in Teams)
            {
                team.WindowOpen = false;
            }
            foreach (Team team in Teams)
            {
                foreach (FieldPlayer j in team.Players)
                {
                    if (Performances.TryGetValue(j.Id, out Performance p))
                    {
                        p.Minutes = Math.Min(255, p.Minutes + 1);
                    }
                }
            }

            var whistle = new Whistle(this);
            PlayMinute(whistle, events);
            AddCheckTime(half, whistle.Seconds);
            // each part only runs if a walkover did not end the match
            if (Phase != MatchPhase.Finished)
            {
                StaffDiscipline(events);
                NonContactInjury(events);
            }
            if (Phase != MatchPhase.Finished)
            {
                Countdown(events);
                bool window = half == 1 ? played == FirstWindow || played == LastWindow
                    // halfway through the second extra half
                    : half == 3 && played == (HalfLength + 1) / 2;
                if (window)
                {
                    TiredSubstitutions(events);
                }
                ReactToScore(events);
            }
            if (Phase != MatchPhase.Finished && played >= Math.Min(255, HalfLength + Stoppage[half]))
            {
                MinuteOfHalf = 0;
                foreach (Team team in Teams)
                {
                    team.WindowOpen = false;
                    // a change asked too late waits for the first minute of the next half
                    team.ChangeIn = 1;
                }
                if (half == 0)
                {
                    Phase = MatchPhase.HalfTime;
                }
                else if (half == 2)
                {
                    Phase = MatchPhase.ExtraHalfTime;
                }
                else
                {
                    DecideTie(events);
                }
            }
        }

        /// <summary>A break: everyone returns to the pitch and a substitution window opens.</summary>
        private void Break(List<EngineEvent> events)
        {
            ComeBack(true);
            TiredSubstitutions(events);
            foreach (Team team in Teams)
            {
                team.WindowOpen = false;
            }
        }

        /// <summary>Returns who has waited enough (all: in a break).</summary>
        private void ComeBack(bool everyone)
        {
            foreach (Team team in Teams)
            {
                var waiting = new List<(FieldPlayer, int)>();
                foreach ((FieldPlayer player, int left) in team.Outside)
                {
                    if (everyone || left == 0)
                    {
                        team.Players.Add(player);
                    }
                    else
                    {
                        waiting.Add((player, left - 1));
                    }
                }
                team.Outside = waiting;
                team.Recalculate(Laws.PlayersOnPitch);
            }
        }

        /// <summary>The events of the current play.</summary>
        private sealed class Plays
        {
            public MatchState State;
            public Whistle Whistle;
            public List<EngineEvent> Events = new List<EngineEvent>();
            public int Minute;
            public int Stoppage;

            public void Push(MatchEventKind kind, Team team, int player) =>
                Events.Add(new EngineEvent(kind, Minute, Stoppage, team.Club, player));

            // The Shot (and Goal) events also carry how it went, for the staging: nothing here draws.
            private int _shot;
            private ShotOrigin _origin;
            public bool Deflected;

            public void Shoot(ShotOrigin origin, Team team, int player)
            {
                _origin = origin;
                _shot = Events.Count;
                Push(MatchEventKind.Shot, team, player);
                End(ShotOutcome.Unknown);
            }

            /// <summary>Writes the outcome on the shot.</summary>
            public void End(ShotOutcome outcome) => Describe(_shot, outcome);

            public void Score(Team team, int player)
            {
                Push(MatchEventKind.Goal, team, player);
                Describe(Events.Count - 1, ShotOutcome.Goal);
                End(ShotOutcome.Goal);
            }

            public void Describe(int index, ShotOutcome outcome)
            {
                EngineEvent e = Events[index];
                e.A = (int)_origin;
                e.B = (int)outcome;
                e.C = Deflected ? 1 : 0;
                Events[index] = e;
            }

            public void ScoreOwnGoal(Team team, int player)
            {
                _origin = ShotOrigin.OpenPlay;
                Push(MatchEventKind.OwnGoal, team, player);
                Describe(Events.Count - 1, ShotOutcome.Goal);
            }

            /// <summary>The referee's whistle and the VAR on a play of `player`.</summary>
            public PlayCall Judge(ReviewablePlay play, PlayCall truth, PlayCall mistake, Bias bias, Team team, int player)
            {
                var about = new EngineEvent(MatchEventKind.DecisionReviewed, Minute, Stoppage, team.Club, player);
                PlayCall field = Whistle.Blow(truth, mistake, bias);
                return Whistle.Review(State.Laws, play, truth, field, about, Events);
            }

            /// <summary>The ball went in: true if the goal stands. A null attacker is an own goal.</summary>
            public bool ValidateGoal(Team attack, int? attacker)
            {
                if (!Whistle.Active)
                {
                    return true;
                }
                int who = attacker ?? Draw(Whistle.Field, attack, Weights.Attack, -1);
                uint reason = Whistle.Field.Below(5);
                var motive = new PlayCall(reason == 0 ? Call.BallOut : reason == 1 ? Call.AttackingFoul : Call.Offside);
                var goal = new PlayCall(Call.Goal);
                bool irregular = Whistle.Field.Chance(IrregularGoal);
                PlayCall truth = irregular ? motive : goal;
                PlayCall mistake = irregular ? goal : motive;
                Bias bias = motive.Kind != Call.AttackingFoul ? Bias.None : irregular ? Bias.Ease : Bias.Punish;
                PlayCall decision = Judge(ReviewablePlay.Gol, truth, mistake, bias, attack, who);
                if (decision.Kind == Call.Offside)
                {
                    Push(MatchEventKind.Offside, attack, who);
                }
                return decision.Kind == Call.Goal;
            }
        }

        /// <summary>The play of the minute and what its foul causes.</summary>
        private void PlayMinute(Whistle whistle, List<EngineEvent> events)
        {
            int tick = Tick;
            int maxOnPitch = Laws.PlayersOnPitch;
            Team[] teams = { Marked(Teams[0], Teams[1], maxOnPitch), Marked(Teams[1], Teams[0], maxOnPitch) };
            bool homeHasBall = Stream(PossessionStream, tick).Chance(Duel(teams[0].Midfield, teams[1].Midfield));
            int attacker = homeHasBall ? 0 : 1;
            int defender = 1 - attacker;
            PossessionSide = attacker;
            (int minute, int stoppage) = Clock;
            var plays = new Plays { State = this, Whistle = whistle, Minute = minute, Stoppage = stoppage };
            ChaCha8Rng rng = Stream(PlayStream, tick);
            ChaCha8Rng conclusion = Stream(ConclusionStream, tick);
            ChaCha8Rng discipline = Stream(DisciplineStream, tick);
            Team attack = teams[attacker], defence = teams[defender];

            bool goal;
            int? foulBy = null, fouled = null, advantage = null;
            int chance = ScaleLinear(ChanceBase, attack.Attack, defence.Defence);
            if (Data.Plan != null)
            {
                // only the odds change: the draws stay in the same order
                chance = Data.Plan.Chance(chance, attack, defence);
            }
            if (rng.Chance(chance))
            {
                if (DrawAdvantage(discipline))
                {
                    int offender = Draw(discipline, defence, Weights.Defence, -1);
                    plays.Push(MatchEventKind.Advantage, defence, offender);
                    advantage = offender;
                }
                goal = Finish(plays, attack, defence, rng, conclusion);
            }
            else
            {
                (goal, foulBy) = NoChance(plays, attack, defence, rng, conclusion);
                if (foulBy.HasValue)
                {
                    fouled = Draw(discipline, attack, Weights.Attack, -1);
                }
            }
            Possession[attacker]++;
            Record(plays.Events, defender, goal, fouled);
            events.AddRange(plays.Events);
            if (goal)
            {
                Teams[attacker].Goals = Math.Min(255, Teams[attacker].Goals + 1);
            }
            if (advantage.HasValue)
            {
                EndAdvantage(discipline, whistle, defender, advantage.Value, goal, events);
            }
            if (foulBy.HasValue && fouled.HasValue)
            {
                bool deservedCard = PunishFoul(discipline, whistle, defender, foulBy.Value, events);
                if (Phase != MatchPhase.Finished)
                {
                    Tackle tackle = deservedCard ? Tackle.HardFoul : Tackle.Foul;
                    ChaCha8Rng injury = Stream(InjuryStream, tick);
                    MaybeInjure(injury, attacker, fouled.Value, tackle, events);
                }
            }
        }

        /// <summary>The individual counters of the play.</summary>
        private void Record(List<EngineEvent> plays, int defender, bool goal, int? fouled)
        {
            int? penaltyTaker = null, shooter = null;
            bool scored = false, saved = false;
            foreach (EngineEvent e in plays)
            {
                Performances.TryGetValue(e.Player, out Performance p);
                switch (e.Kind)
                {
                    case MatchEventKind.Goal:
                        scored = true;
                        if (p != null) p.Goals++;
                        break;
                    case MatchEventKind.Assist:
                        if (p != null) p.Assists++;
                        break;
                    case MatchEventKind.OwnGoal:
                        if (p != null) p.OwnGoals++;
                        break;
                    case MatchEventKind.DifficultSave:
                        saved = true;
                        if (p != null) p.Saves++;
                        break;
                    case MatchEventKind.Tackle:
                        if (p != null) p.Tackles++;
                        break;
                    case MatchEventKind.Foul:
                        if (p != null) p.Fouls++;
                        break;
                    case MatchEventKind.PenaltyAwarded:
                        penaltyTaker = e.Player;
                        break;
                    case MatchEventKind.Shot:
                        shooter = e.Player;
                        break;
                }
            }
            if (penaltyTaker.HasValue && !scored && Performances.TryGetValue(penaltyTaker.Value, out Performance missed))
            {
                missed.PenaltiesMissed++;
            }
            if (saved && !penaltyTaker.HasValue && shooter.HasValue && Performances.TryGetValue(shooter.Value, out Performance onTarget))
            {
                onTarget.ShotsOnTarget++;
            }
            if (fouled.HasValue && Performances.TryGetValue(fouled.Value, out Performance victim))
            {
                if (penaltyTaker.HasValue)
                {
                    victim.PenaltiesWon++;
                }
                else
                {
                    victim.FoulsWon++;
                }
            }
            if (goal)
            {
                foreach (FieldPlayer j in Teams[defender].Players)
                {
                    if (Performances.TryGetValue(j.Id, out Performance p))
                    {
                        p.Conceded++;
                    }
                }
            }
        }

        /// <summary>`team` as it plays against the markers of `marker`. The goalkeeper is never marked.</summary>
        private static Team Marked(Team team, Team marker, int maxOnPitch)
        {
            HashSet<int> targets = marker.Tactic.Marked(marker.Players);
            bool Markable(FieldPlayer j) => j.Position != Position.Gol && targets.Contains(j.Id);
            if (!team.Players.Exists(Markable))
            {
                return team;
            }
            uint factor = Sectors.Neutral - Math.Min(Sectors.Neutral, marker.Tactic.MarkingBps);
            Team copy = team.Clone();
            foreach (FieldPlayer j in copy.Players)
            {
                if (Markable(j))
                {
                    j.Strength = Sectors.Scale(j.Strength, factor);
                    j.Finishing = Sectors.Scale(j.Finishing, factor);
                    j.Crossing = Sectors.Scale(j.Crossing, factor);
                }
            }
            copy.Recalculate(maxOnPitch);
            return copy;
        }

        /// <summary>The first designated penalty taker on the pitch; without one, the best finisher.</summary>
        private static FieldPlayer PenaltyTaker(Team team)
        {
            foreach (int id in team.Tactic.Penalties)
            {
                FieldPlayer j = team.Find(id);
                if (j != null)
                {
                    return j;
                }
            }
            return BestOutfield(team, false);
        }

        private static FieldPlayer FreeKickTaker(Team team) => team.Find(team.Tactic.FreeKick) ?? BestOutfield(team, false);

        private static FieldPlayer CornerTaker(Team team) => team.Find(team.Tactic.Corner) ?? BestOutfield(team, true);

        /// <summary>The outfield player with the highest rating; on a tie the first of the lineup.</summary>
        private static FieldPlayer BestOutfield(Team team, bool crossing)
        {
            FieldPlayer best = null;
            uint rating = 0;
            foreach (FieldPlayer j in team.Players)
            {
                if (j.Position == Position.Gol)
                {
                    continue;
                }
                uint value = crossing ? j.Crossing : j.Finishing;
                if (best == null || value > rating)
                {
                    best = j;
                    rating = value;
                }
            }
            return best ?? throw new InvalidOperationException("No outfield player.");
        }

        private static int Keeper(Team team) =>
            (team.Players.Find(j => j.Position == Position.Gol) ?? throw new InvalidOperationException("No goalkeeper.")).Id;

        /// <summary>Takes the penalty; true = goal.</summary>
        private bool Penalty(Plays plays, Team attack, Team defence, FieldPlayer taker, ChaCha8Rng conclusion)
        {
            plays.Push(MatchEventKind.PenaltyAwarded, attack, taker.Id);
            plays.Shoot(ShotOrigin.Penalty, attack, taker.Id);
            int chance = Scale(PenaltyBase, taker.Finishing, defence.Goalkeeper);
            if (conclusion.Chance(Math.Min(chance, 9500)))
            {
                plays.Score(attack, taker.Id);
                return true;
            }
            if (conclusion.Chance(PenaltySaved))
            {
                plays.End(ShotOutcome.HardSave);
                plays.Push(MatchEventKind.DifficultSave, defence, Keeper(defence));
            }
            else
            {
                plays.End(ShotOutcome.OffTarget);
            }
            return false;
        }

        private static bool DirectKick(Plays plays, Team attack, Team defence, ChaCha8Rng conclusion)
        {
            FieldPlayer taker = FreeKickTaker(attack);
            plays.Shoot(ShotOrigin.DirectFreeKick, attack, taker.Id);
            if (!conclusion.Chance(ScaleLinear(FreeKickBase, taker.Finishing, defence.Goalkeeper)))
            {
                return false;
            }
            // a direct set piece has no offside: like the penalty, no goal validation
            plays.Score(attack, taker.Id);
            return true;
        }

        /// <summary>Foul (maybe a penalty), tackle, offside or nothing: (goal of the attack, who fouled).</summary>
        private (bool, int?) NoChance(Plays plays, Team attack, Team defence, ChaCha8Rng rng, ChaCha8Rng conclusion)
        {
            uint draw = rng.Below(10000);
            // neutral weather: no extra foul chance
            if (draw < TackleShare)
            {
                int thief = Draw(rng, defence, Weights.Defence, -1);
                if (plays.Whistle.Active && plays.Whistle.Field.Chance(TackleInBox))
                {
                    FieldPlayer taker = PenaltyTaker(attack);
                    PlayCall decision = plays.Judge(ReviewablePlay.Penalti, new PlayCall(Call.NoPenalty), new PlayCall(Call.Penalty), Bias.Punish, attack, taker.Id);
                    if (decision.Kind == Call.Penalty)
                    {
                        plays.Push(MatchEventKind.Foul, defence, thief);
                        // the foul did not exist: no card nor injury
                        return (Penalty(plays, attack, defence, taker, conclusion), null);
                    }
                }
                plays.Push(MatchEventKind.Tackle, defence, thief);
            }
            else if (draw < TackleShare + FoulShare)
            {
                int offender = Draw(rng, defence, Weights.Defence, -1);
                if (rng.Chance(FoulInBox))
                {
                    FieldPlayer taker = PenaltyTaker(attack);
                    PlayCall decision = plays.Judge(ReviewablePlay.Penalti, new PlayCall(Call.Penalty), new PlayCall(Call.NoPenalty), Bias.Ease, attack, taker.Id);
                    // penalty ignored: play goes on, there was no foul
                    if (decision.Kind != Call.Penalty)
                    {
                        return (false, null);
                    }
                    plays.Push(MatchEventKind.Foul, defence, offender);
                    return (Penalty(plays, attack, defence, taker, conclusion), offender);
                }
                plays.Push(MatchEventKind.Foul, defence, offender);
                bool goal = conclusion.Chance(DirectFreeKick) && DirectKick(plays, attack, defence, conclusion);
                return (goal, offender);
            }
            else if (draw < TackleShare + FoulShare + OffsideShare)
            {
                int ahead = Draw(rng, attack, Weights.Attack, -1);
                // without a goal the VAR does not review offside: the field whistle stands
                if (plays.Whistle.Blow(new PlayCall(Call.Offside), new PlayCall(Call.NoOffside), Bias.None).Kind == Call.Offside)
                {
                    plays.Push(MatchEventKind.Offside, attack, ahead);
                }
            }
            return (false, null);
        }

        private static void CornerCall(Plays plays, Team attack, ChaCha8Rng rng, int bps)
        {
            bool given = rng.Chance(bps);
            var corner = new PlayCall(Call.Corner);
            var goalKick = new PlayCall(Call.GoalKick);
            int taker = CornerTaker(attack).Id;
            PlayCall decision = plays.Judge(ReviewablePlay.Escanteio, given ? corner : goalKick, given ? goalKick : corner, Bias.None, attack, taker);
            if (decision.Kind == Call.Corner)
            {
                plays.Push(MatchEventKind.Corner, attack, taker);
            }
        }

        /// <summary>A goal chance; true = goal of the attack.</summary>
        private static bool Finish(Plays plays, Team attack, Team defence, ChaCha8Rng rng, ChaCha8Rng conclusion)
        {
            if (conclusion.Chance(OwnGoalChance))
            {
                int unlucky = Draw(rng, defence, Weights.Defence, -1);
                bool stands = plays.ValidateGoal(attack, null);
                if (stands)
                {
                    plays.ScoreOwnGoal(defence, unlucky);
                }
                return stands;
            }
            int author = Draw(rng, attack, Weights.Attack, -1);
            uint finishing = attack.Find(author)?.Finishing ?? 0;
            int? assistant = rng.Chance(WithAssist) ? Draw(rng, attack, Weights.Midfield, author) : (int?)null;
            plays.Shoot(ShotOrigin.OpenPlay, attack, author);

            uint conversion = (uint)ScaleLinear(ConversionBase, finishing, defence.Goalkeeper);
            if (conclusion.Chance(Deflection))
            {
                plays.Deflected = true;
                if (conclusion.Chance(5000))
                {
                    plays.End(ShotOutcome.Blocked);
                    CornerCall(plays, attack, conclusion, 10000);
                    return false;
                }
                conversion = Math.Min(conversion * DeflectionBonus / 10000, 10000);
            }
            if (!conclusion.Chance(OnTargetChance))
            {
                plays.End(ShotOutcome.OffTarget);
                CornerCall(plays, attack, conclusion, CornerFromWide);
            }
            else if (conclusion.Chance(WoodworkChance))
            {
                plays.End(ShotOutcome.Woodwork);
                CornerCall(plays, attack, conclusion, CornerFromWoodwork);
            }
            else if (conclusion.Chance((int)conversion))
            {
                bool stands = plays.ValidateGoal(attack, author);
                if (stands)
                {
                    plays.Score(attack, author);
                    if (assistant.HasValue)
                    {
                        plays.Push(MatchEventKind.Assist, attack, assistant.Value);
                    }
                }
                else
                {
                    plays.End(ShotOutcome.Disallowed);
                }
                return stands;
            }
            else
            {
                // on target and not in: the keeper's, hard or routine
                plays.End(ShotOutcome.Saved);
                if (conclusion.Chance(HardSave))
                {
                    plays.End(ShotOutcome.HardSave);
                    plays.Push(MatchEventKind.DifficultSave, defence, Keeper(defence));
                }
                CornerCall(plays, attack, conclusion, CornerFromSave);
            }
            return false;
        }

        /// <summary>The share of `a` in a duel with `b`, in basis points; the squares widen the gap.</summary>
        private static int Duel(uint a, uint b)
        {
            ulong x = (ulong)a * a, y = (ulong)b * b;
            return x + y == 0 ? 5000 : (int)(x * 10000 / (x + y));
        }

        /// <summary>`base` when a == b; up to double when `a` dominates.</summary>
        private static int Scale(uint baseBps, uint a, uint b) => (int)Math.Min(baseBps * (uint)Duel(a, b) / 5000, 10000);

        /// <summary>The linear version, for open play.</summary>
        private static int ScaleLinear(uint baseBps, uint a, uint b)
        {
            ulong part = (ulong)a + b == 0 ? 5000 : (ulong)a * 10000 / ((ulong)a + b);
            return (int)Math.Min(baseBps * part / 5000, 10000);
        }

        /// <summary>Draws a player weighted by `role in the play x strength`.</summary>
        private static int Draw(ChaCha8Rng rng, Team team, Func<Position, uint> weight, int without)
        {
            // every outfield player has some chance; the goalkeeper none
            uint total = 0;
            foreach (FieldPlayer j in team.Players)
            {
                if (j.Id != without)
                {
                    total += weight(j.Position) * Math.Max(j.Strength / 100, 1);
                }
            }
            uint rest = rng.Below(total);
            foreach (FieldPlayer j in team.Players)
            {
                if (j.Id == without)
                {
                    continue;
                }
                uint w = weight(j.Position) * Math.Max(j.Strength / 100, 1);
                if (rest < w)
                {
                    return j.Id;
                }
                rest -= w;
            }
            throw new InvalidOperationException("Nobody to draw.");
        }
    }
}
