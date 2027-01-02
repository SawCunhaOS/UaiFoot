// From crates/core/src/match_sim/laws.rs (cards, advantage, injuries, countdowns, substitutions, walkover)
// and crates/core/src/living_world/injuries.rs.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    internal enum Tackle { NoContact, Foul, HardFoul }

    internal sealed partial class MatchState
    {
        private const int YellowOnFoul = 1800;
        private const int SecondYellowOnFoul = 700;
        private const int DirectRed = 50;
        private const int AdvantageChance = 600;
        private const int AdvantageWithCard = 4000;
        private const int MistakeWithRed = 1000;
        private const int StaffCardChance = 60;
        private const int StaffDirectRed = 1000;
        private const int TimeWasting = 300;
        private const int WalkoverGoals = 3;
        private const int SubstitutionsPerWindow = 2;

        private static readonly int[] ScoreMinutes = { 60, 70, 75, 80, 85 };

        /// <summary>The substitution limit now: the match's, plus the extra one in extra time.</summary>
        public int MaxSubstitutions
        {
            get
            {
                int baseLimit = Input.Limit == SubstitutionLimit.Oficial ? Laws.Substitutions
                    : Input.Limit == SubstitutionLimit.AmistosoSelecao ? Laws.FriendlySubstitutions
                    : Laws.AgreedSubstitutions;
                return baseLimit + (InExtraTime ? Laws.ExtraSubstitutions : 0);
            }
        }

        private int MaxWindows => Laws.Windows + (InExtraTime ? Laws.ExtraWindows : 0);

        /// <summary>Substituting now costs no window: half time (if the Laws say so) and the extra time breaks.</summary>
        private bool FreeWindow =>
            Phase == MatchPhase.HalfTime ? !Laws.HalfTimeCountsWindow
            : Phase == MatchPhase.ExtraFirstHalf ? MinuteOfHalf == 0
            : Phase == MatchPhase.ExtraHalfTime;

        public bool CanSubstitute(Team team) =>
            Phase != MatchPhase.PenaltyShootout && Phase != MatchPhase.Finished
            && team.Substitutions < MaxSubstitutions
            && (FreeWindow || team.WindowOpen || team.Windows < MaxWindows);

        private static int Delay(ChaCha8Rng rng, int wasting)
        {
            int cap = rng.Chance(wasting) ? 20 : 5;
            return 1 + (int)rng.Below((uint)cap);
        }

        /// <summary>
        /// Replaces `playerOut` (on the pitch) with `playerIn` (on the bench). Returns the reason of the refusal, in
        /// Portuguese, or null when done.
        /// </summary>
        public string Substitute(int side, int playerOut, int playerIn, List<EngineEvent> events)
        {
            if (side < 0 || side > 1)
            {
                return "Lado inexistente.";
            }
            Team team = Teams[side];
            if (Phase == MatchPhase.Finished)
            {
                return "A partida acabou.";
            }
            int leaving = team.Players.FindIndex(j => j.Id == playerOut);
            if (leaving < 0)
            {
                return "Quem sai não está em campo.";
            }
            int bench = team.Bench.FindIndex(r => r.Id == playerIn);
            if (bench < 0)
            {
                return "Quem entra não está disponível no banco.";
            }
            if (Phase == MatchPhase.PenaltyShootout)
            {
                return "Nos pênaltis não se troca.";
            }
            if (!CanSubstitute(team))
            {
                return team.Substitutions >= MaxSubstitutions ? "O limite de substituições já foi usado." : "Não há mais paradas para substituir.";
            }
            Position old = team.Players[leaving].Position;
            Player entering = Data.GetPlayer(playerIn);
            bool noKeeper = !team.Players.Exists(j => j.Position == Position.Gol);
            Position position = noKeeper && Positions.IsGoalkeeper(entering) ? Position.Gol : old;
            FieldPlayer incoming = OnPitch(entering, position, team.Bench[bench].Factors, team.KeeperDay, false);
            bool injured = Performances.TryGetValue(playerOut, out Performance perf) && perf.InjuryDays > 0;
            bool timed = !injured && !FreeWindow;
            // the stream is the substitute's, who only comes in once
            bool late = position != Position.Gol && timed
                && Delay(Stream(ExitStream, playerIn & 0xFFFF), TimeWasting) > Laws.ExitSeconds;
            if (late)
            {
                events.Add(Play(MatchEventKind.CountdownViolation, side, playerOut));
            }
            EngineEvent change = Play(MatchEventKind.Substitution, side, playerOut);
            change.Other = playerIn;
            events.Add(change);
            bool free = FreeWindow;
            Enter(playerIn, team.Club, position, RoundedStrength(entering, position), false);
            team.Bench.RemoveAt(bench);
            team.Players.RemoveAt(leaving);
            if (late)
            {
                team.Outside.Add((incoming, Laws.MinutesOut));
            }
            else
            {
                team.Players.Insert(leaving, incoming);
            }
            team.Substitutions++;
            if (!free && !team.WindowOpen)
            {
                team.Windows++;
                team.WindowOpen = true;
            }
            team.Recalculate(Laws.PlayersOnPitch);
            return null;
        }

        private void SubstituteOrFail(int side, int playerOut, int playerIn, List<EngineEvent> events)
        {
            string refusal = Substitute(side, playerOut, playerIn, events);
            if (refusal != null)
            {
                throw new InvalidOperationException("Illegal substitution: " + refusal);
            }
        }

        /// <summary>A yellow (the second sends off) or a straight red to a player on the pitch.</summary>
        private void Card(int side, int id, bool direct, List<EngineEvent> events)
        {
            FieldPlayer player = Teams[side].Find(id);
            if (player == null)
            {
                return;
            }
            EngineEvent yellow = Play(MatchEventKind.YellowCard, side, id);
            EngineEvent red = Play(MatchEventKind.RedCard, side, id);
            if (!Performances.TryGetValue(id, out Performance perf))
            {
                perf = new Performance { Player = id, Position = Position.Mc, Strength = 72 };
                Performances.Add(id, perf);
            }
            bool sentOff = direct;
            if (!direct)
            {
                perf.Yellows++;
                events.Add(yellow);
                sentOff = perf.Yellows >= 2;
            }
            perf.SentOff |= sentOff;
            if (sentOff)
            {
                events.Add(red);
                Position vacated = player.Position;
                Remove(side, id, events);
                if (vacated != Position.Gol)
                {
                    Rebuild(side, vacated, events);
                }
            }
        }

        /// <summary>The card for the foul; true = the tackle deserved one, whatever the decision.</summary>
        private bool PunishFoul(ChaCha8Rng rng, Whistle whistle, int side, int offender, List<EngineEvent> events)
        {
            int yellow = Booked(offender) ? SecondYellowOnFoul : YellowOnFoul;
            PlayCall truth = rng.Chance(DirectRed) ? new PlayCall(Call.Red, offender)
                : rng.Chance(yellow) ? new PlayCall(Call.Yellow, offender)
                : new PlayCall(Call.NoCard);
            JudgeCard(whistle, side, offender, truth, events);
            return truth.Kind != Call.NoCard;
        }

        private bool Booked(int id) => Performances.TryGetValue(id, out Performance p) && p.Yellows > 0;

        /// <summary>Whistle and VAR over the deserved card; only the final decision is applied.</summary>
        private void JudgeCard(Whistle whistle, int side, int offender, PlayCall truth, List<EngineEvent> events)
        {
            PlayCall decision = truth;
            // who already left (injury, expulsion) gets no card
            if (whistle.Active && Teams[side].Find(offender) != null)
            {
                (PlayCall mistake, Bias bias) = CardMistake(whistle, side, offender, truth);
                decision = whistle.Blow(truth, mistake, bias);
                ReviewablePlay? play = ReviewableCard(truth, decision);
                if (play.HasValue)
                {
                    int target = truth.Carded >= 0 ? truth.Carded : decision.Carded >= 0 ? decision.Carded : offender;
                    EngineEvent about = Play(MatchEventKind.DecisionReviewed, side, target);
                    decision = whistle.Review(Laws, play.Value, truth, decision, about, events);
                }
            }
            if (decision.Kind == Call.Yellow)
            {
                Card(side, decision.Player, false, events);
            }
            else if (decision.Kind == Call.Red)
            {
                Card(side, decision.Player, true, events);
            }
        }

        /// <summary>The mistake the referee would make: a card too many, too few or for the wrong player.</summary>
        private (PlayCall, Bias) CardMistake(Whistle whistle, int side, int offender, PlayCall truth)
        {
            var others = new List<int>();
            foreach (FieldPlayer j in Teams[side].Players)
            {
                if (j.Id != offender)
                {
                    others.Add(j.Id);
                }
            }
            int other = others[(int)whistle.Field.Below((uint)others.Count)];
            if (truth.Kind == Call.Yellow)
            {
                uint n = whistle.Field.Below(3);
                return n == 0 ? (new PlayCall(Call.Yellow, other), Bias.None)
                    : n == 1 ? (new PlayCall(Call.NoCard), Bias.Ease)
                    : (new PlayCall(Call.Red, offender), Bias.Punish);
            }
            if (truth.Kind == Call.Red)
            {
                uint n = whistle.Field.Below(4);
                return n == 0 ? (new PlayCall(Call.Red, other), Bias.None)
                    : n == 1 ? (new PlayCall(Call.NoCard), Bias.Ease)
                    : (new PlayCall(Call.Yellow, offender), Bias.Ease);
            }
            return whistle.Field.Chance(MistakeWithRed)
                ? (new PlayCall(Call.Red, offender), Bias.Punish)
                : (new PlayCall(Call.Yellow, offender), Bias.Punish);
        }

        /// <summary>The protocol play, if the VAR may check this card.</summary>
        private ReviewablePlay? ReviewableCard(PlayCall truth, PlayCall field)
        {
            if (truth.Carded >= 0 && field.Carded >= 0 && truth.Carded != field.Carded)
            {
                return ReviewablePlay.IdentidadeErrada;
            }
            if (truth.Kind == Call.Red || field.Kind == Call.Red)
            {
                return ReviewablePlay.VermelhoDireto;
            }
            if (field.Kind == Call.Yellow && Booked(field.Player))
            {
                return ReviewablePlay.SegundoAmareloErrado;
            }
            return null;
        }

        private static bool DrawAdvantage(ChaCha8Rng rng) => rng.Chance(AdvantageChance);

        /// <summary>After the advantage: with the goal there is no card.</summary>
        private void EndAdvantage(ChaCha8Rng rng, Whistle whistle, int side, int offender, bool goal, List<EngineEvent> events)
        {
            if (goal)
            {
                return;
            }
            PlayCall truth = rng.Chance(AdvantageWithCard) ? new PlayCall(Call.Yellow, offender) : new PlayCall(Call.NoCard);
            JudgeCard(whistle, side, offender, truth, events);
        }

        private void StaffDiscipline(List<EngineEvent> events)
        {
            ChaCha8Rng rng = Stream(DisciplineStream, Tick + 1000);
            if (!rng.Chance(StaffCardChance))
            {
                return;
            }
            int side = (int)rng.Below(2);
            bool direct = rng.Chance(StaffDirectRed);
            Team team = Teams[side];
            if (team.AssistantInCharge)
            {
                return;
            }
            (int minute, int stoppage) = Clock;
            var card = new EngineEvent(MatchEventKind.StaffCard, minute, stoppage, team.Club) { Detail = direct ? 1 : 0 };
            if (!direct)
            {
                team.CoachYellows++;
                events.Add(card);
                if (team.CoachYellows < 2)
                {
                    return;
                }
                card.Detail = 1;
            }
            events.Add(card);
            team.AssistantInCharge = true;
            events.Add(new EngineEvent(MatchEventKind.AssistantInCharge, club: team.Club));
        }

        /// <summary>Draws the injury of a player on the pitch and applies it.</summary>
        private void MaybeInjure(ChaCha8Rng rng, int side, int id, Tackle tackle, List<EngineEvent> events)
        {
            int streak = Data.TryPlayer(id, out Player p) ? p.Streak : 0;
            uint extra = (uint)Math.Min(streak, Data.PlayerRules.StreakCap) * (uint)Data.PlayerRules.StreakBps;
            int? days = DrawInjury(rng, ConditionNow(id), tackle, extra, Teams[side].Plan?.InjuryBps ?? (int)Sectors.Neutral);
            if (days.HasValue)
            {
                Injure(side, id, Data.InjuryDays(days.Value), events);
            }
        }

        /// <summary>Null: no injury; 0 days: only the treatment on the pitch.</summary>
        private static int? DrawInjury(ChaCha8Rng rng, int condition, Tackle tackle, uint extraBps, int teamBps)
        {
            uint tiredness = (uint)Math.Max(0, 100 - condition);
            uint chance = tackle == Tackle.NoContact ? 30u : tackle == Tackle.Foul ? 500u : 1200u;
            uint serious = tackle == Tackle.HardFoul ? 5000u : 3500u;
            chance = Math.Min(chance * (100 + tiredness) / 100 * (10000 + Math.Min(extraBps, 100000)) / 10000, 10000);
            if (!rng.Chance((int)(chance * (long)teamBps / Sectors.Neutral)))
            {
                return null;
            }
            if (!rng.Chance((int)Math.Min(serious + tiredness * 30, 10000)))
            {
                return 0;
            }
            uint band = rng.Below(10000);
            if (band < 7000)
            {
                return Math.Abs(rng.RangeInclusive(3, 14));
            }
            return band < 9500 ? Math.Abs(rng.RangeInclusive(15, 45)) : Math.Abs(rng.RangeInclusive(46, 180));
        }

        /// <summary>
        /// Light (0 days): treatment, and an outfield player waits outside. Serious: the default policy substitutes,
        /// keeps him hurt or leaves the team with one less.
        /// </summary>
        private void Injure(int side, int id, int days, List<EngineEvent> events)
        {
            Team team = Teams[side];
            int index = team.Players.FindIndex(j => j.Id == id && !j.Sacrificed);
            if (index < 0)
            {
                return;
            }
            if (days == 0)
            {
                events.Add(Play(MatchEventKind.MedicalAttention, side, id));
                // the goalkeeper is treated without leaving
                if (team.Players[index].Position != Position.Gol)
                {
                    FieldPlayer treated = team.Players[index];
                    team.Players.RemoveAt(index);
                    team.Outside.Add((treated, Laws.MinutesOut));
                    team.Recalculate(Laws.PlayersOnPitch);
                }
                return;
            }
            EngineEvent hurt = Play(MatchEventKind.Injury, side, id);
            events.Add(hurt);
            if (!Performances.TryGetValue(id, out Performance perf))
            {
                perf = new Performance { Player = id, Position = Position.Mc, Strength = 72 };
                Performances.Add(id, perf);
            }
            perf.InjuryDays = days;
            Response response = InjuryResponse(side, id, days);
            switch (response.Kind)
            {
                case ResponseKind.Substitute:
                    SubstituteOrFail(side, response.Out, response.In, events);
                    break;
                case ResponseKind.PlayShort:
                    Remove(side, id, events);
                    break;
                default:
                    team.Players[index].Sacrifice();
                    team.Recalculate(Laws.PlayersOnPitch);
                    hurt.Kind = MatchEventKind.PlaysThroughInjury;
                    events.Add(hurt);
                    break;
            }
        }

        /// <summary>Applies the policy's answer if it is a substitution; true if it substituted.</summary>
        private bool ApplySubstitution(int side, Response response, List<EngineEvent> events)
        {
            if (response.Kind != ResponseKind.Substitute)
            {
                return false;
            }
            SubstituteOrFail(side, response.Out, response.In, events);
            if (response.Position.HasValue)
            {
                Move(side, response.In, response.Position.Value);
            }
            return true;
        }

        /// <summary>Puts who is on the pitch (or waiting) in another position, with its strength.</summary>
        private void Move(int side, int id, Position position)
        {
            Team team = Teams[side];
            Player p = Data.GetPlayer(id);
            for (int i = 0; i < team.Players.Count; i++)
            {
                FieldPlayer j = team.Players[i];
                if (j.Id == id)
                {
                    team.Players[i] = OnPitch(p, position, j.Factors, team.KeeperDay, j.Sacrificed);
                }
            }
            for (int i = 0; i < team.Outside.Count; i++)
            {
                (FieldPlayer j, int left) = team.Outside[i];
                if (j.Id == id)
                {
                    team.Outside[i] = (OnPitch(p, position, j.Factors, team.KeeperDay, j.Sacrificed), left);
                }
            }
            team.Recalculate(Laws.PlayersOnPitch);
            if (Performances.TryGetValue(id, out Performance perf))
            {
                perf.Position = position;
            }
        }

        private bool UserInCharge(int side) => UserTookOver && UserSide == side;

        /// <summary>After an outfield expulsion the AI rebuilds the sector.</summary>
        private void Rebuild(int side, Position vacated, List<EngineEvent> events)
        {
            if (Phase == MatchPhase.Finished || UserInCharge(side))
            {
                return;
            }
            int? moved = WhoDrops(side, vacated);
            if (!moved.HasValue)
            {
                return;
            }
            Move(side, moved.Value, vacated);
            ApplySubstitution(side, ExpulsionResponse(side, moved.Value, vacated), events);
        }

        /// <summary>The AI reacts to the score: posture every minute, a substitution at the review minutes.</summary>
        private void ReactToScore(List<EngineEvent> events)
        {
            for (int side = 0; side < 2; side++)
            {
                if (Phase == MatchPhase.Finished || UserInCharge(side))
                {
                    continue;
                }
                Posture? posture = AiPosture(side);
                if (posture.HasValue && Teams[side].Tactic.Posture != posture)
                {
                    Teams[side].Tactic.ChangePosture(posture.Value);
                    Teams[side].Recalculate(Laws.PlayersOnPitch);
                }
                bool review = Phase == MatchPhase.SecondHalf && Array.IndexOf(ScoreMinutes, ClockMinute) >= 0 && MinuteOfHalf > 0;
                if (review)
                {
                    ApplySubstitution(side, ScoreResponse(side), events);
                }
            }
        }

        /// <summary>Removes a player without replacement, checks the walkover and guarantees a goalkeeper.</summary>
        private void Remove(int side, int id, List<EngineEvent> events)
        {
            Teams[side].Players.RemoveAll(j => j.Id == id);
            Teams[side].Recalculate(Laws.PlayersOnPitch);
            if (CheckWalkover(events))
            {
                return;
            }
            GuaranteeKeeper(side, events);
        }

        private void GuaranteeKeeper(int side, List<EngineEvent> events)
        {
            Team team = Teams[side];
            if (team.Players.Exists(j => j.Position == Position.Gol))
            {
                return;
            }
            ApplySubstitution(side, NoKeeperResponse(side), events);
            if (team.Players.Exists(j => j.Position == Position.Gol))
            {
                return;
            }
            int best = -1;
            FieldPlayer inGoal = null;
            bool bestFit = false;
            for (int i = 0; i < team.Players.Count; i++)
            {
                FieldPlayer j = team.Players[i];
                FieldPlayer candidate = OnPitch(Data.GetPlayer(j.Id), Position.Gol, j.Factors, team.KeeperDay, j.Sacrificed);
                bool fit = !j.Sacrificed;
                if (inGoal == null || (fit && !bestFit) || (fit == bestFit && candidate.Strength > inGoal.Strength))
                {
                    best = i;
                    inGoal = candidate;
                    bestFit = fit;
                }
            }
            if (best >= 0)
            {
                team.Players[best] = inGoal;
                team.Recalculate(Laws.PlayersOnPitch);
            }
        }

        /// <summary>Below the minimum of the Laws the match ends: 3 x 0, or the current score if better.</summary>
        private bool CheckWalkover(List<EngineEvent> events)
        {
            if (Phase == MatchPhase.Finished)
            {
                return true;
            }
            int loser = Teams[0].Total < Laws.MinOnPitch ? 0 : Teams[1].Total < Laws.MinOnPitch ? 1 : -1;
            if (loser < 0)
            {
                return false;
            }
            int winner = 1 - loser;
            int pro = Teams[winner].Goals, margin = pro - Teams[loser].Goals;
            if (margin < WalkoverGoals || (margin == WalkoverGoals && pro <= WalkoverGoals))
            {
                Teams[winner].Goals = WalkoverGoals;
                Teams[loser].Goals = 0;
            }
            // in the deciding leg the winner goes through even if the other side leads on aggregate
            if (Input.Tiebreak != TiebreakMode.None)
            {
                TiebreakWinner = Teams[winner].Club;
            }
            Phase = MatchPhase.Finished;
            events.Add(new EngineEvent(MatchEventKind.Walkover, club: Teams[winner].Club));
            return true;
        }

        /// <summary>The countdown of a restart: over the limit, the ball goes to the other side.</summary>
        private void Countdown(List<EngineEvent> events)
        {
            ChaCha8Rng rng = Stream(CountdownStream, Tick);
            int side = (int)rng.Below(2);
            uint restart = rng.Below(5); // 0 goal kick, 1 keeper's hands, otherwise throw-in
            int seconds = Delay(rng, TimeWasting);
            int Outfield(Team team)
            {
                var ids = new List<int>();
                foreach (FieldPlayer j in team.Players)
                {
                    if (j.Position != Position.Gol)
                    {
                        ids.Add(j.Id);
                    }
                }
                return ids[(int)rng.Below((uint)ids.Count)];
            }

            int? offender = restart == 0 || restart == 1
                ? Teams[side].Players.Find(j => j.Position == Position.Gol)?.Id
                : Outfield(Teams[side]);
            int beneficiary = Outfield(Teams[1 - side]);
            if (!offender.HasValue)
            {
                return;
            }
            int limit = restart == 1 ? Laws.KeeperSeconds : Laws.RestartSeconds;
            if (seconds <= limit)
            {
                return;
            }
            events.Add(Play(MatchEventKind.CountdownViolation, side, offender.Value));
            bool throwIn = restart != 0 && restart != 1;
            events.Add(Play(throwIn ? MatchEventKind.ThrowInReversed : MatchEventKind.Corner, 1 - side, beneficiary));
        }

        /// <summary>A non-contact injury, at most one a minute.</summary>
        private void NonContactInjury(List<EngineEvent> events)
        {
            ChaCha8Rng rng = Stream(InjuryStream, Tick + 1000);
            int side = (int)rng.Below(2);
            List<FieldPlayer> players = Teams[side].Players;
            int n = (int)rng.Below((uint)players.Count);
            MaybeInjure(rng, side, players[n].Id, Tackle.NoContact, events);
        }

        /// <summary>A window of tiredness substitutions, by the default policy.</summary>
        private void TiredSubstitutions(List<EngineEvent> events)
        {
            for (int side = 0; side < 2; side++)
            {
                // who already touched the team takes care of it
                if (UserInCharge(side))
                {
                    continue;
                }
                // tiredness first; with a substitution left in the window, the booked one
                int made = 0;
                for (int motive = 0; motive < 2; motive++)
                {
                    while (made < SubstitutionsPerWindow)
                    {
                        Response response = motive == 0 ? TiredResponse(side) : BookedResponse(side);
                        if (!ApplySubstitution(side, response, events))
                        {
                            break;
                        }
                        made++;
                    }
                }
            }
        }
    }
}
