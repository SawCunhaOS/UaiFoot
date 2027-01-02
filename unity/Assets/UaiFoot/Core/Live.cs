// From crates/core/src/match_sim/live.rs: the commands of the user during a match.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    /// <summary>A match with its events and the user's commands; a command answers with the refusal or null.</summary>
    internal sealed class LiveMatch
    {
        private const uint Inspired = 10400;
        private const uint Shaken = 9600;

        public readonly MatchState State;
        public readonly List<EngineEvent> Events = new List<EngineEvent>();
        private int _steps;
        private bool _talked;

        public LiveMatch(FriendlyData data, MatchInput input, ulong seed, int userSide)
        {
            State = new MatchState(data, input, seed) { UserSide = userSide };
        }

        /// <summary>Returns the index in <see cref="Events"/> of the first new event.</summary>
        public int Step()
        {
            int first = Events.Count;
            if (State.Phase != MatchPhase.Finished)
            {
                State.Step(Events);
                _steps++;
            }
            return first;
        }

        /// <summary>The refusals every command shares; then who came in takes the slot of who left.</summary>
        private string Begin()
        {
            if (State.UserSide < 0)
            {
                return "Não há time do usuário nesta partida.";
            }
            if (State.Phase == MatchPhase.Finished)
            {
                return "A partida acabou.";
            }
            if (_steps == 0)
            {
                return "A bola ainda não rolou.";
            }
            Tactic tactic = UserLineup.Tactic;
            if (tactic != null)
            {
                int club = State.Teams[State.UserSide].Club;
                foreach (EngineEvent e in Events)
                {
                    if (e.Kind == MatchEventKind.Substitution && e.Club == club)
                    {
                        tactic.Inherit(e.Player, e.Other);
                    }
                }
            }
            return null;
        }

        private Lineup UserLineup => State.UserSide == 0 ? State.Input.Home : State.Input.Away;

        public string Substitute(int playerOut, int playerIn)
        {
            string refusal = Begin()
                ?? Positions.SubstitutionLock(State, State.UserSide, playerOut, playerIn)
                ?? State.Substitute(State.UserSide, playerOut, playerIn, Events);
            if (refusal == null)
            {
                State.UserTookOver = true;
            }
            return refusal;
        }

        public string ChangePosture(Posture posture)
        {
            string refusal = Begin();
            if (refusal != null)
            {
                return refusal;
            }
            if (State.Phase == MatchPhase.PenaltyShootout)
            {
                return "Nos pênaltis não se muda a tática.";
            }
            Tactic tactic = UserLineup.Tactic;
            if (tactic == null)
            {
                return "O time não tem escalação tática.";
            }
            tactic.Posture = posture;
            Lineup[] lineups = { State.Input.Home, State.Input.Away };
            for (int side = 0; side < 2; side++)
            {
                Team team = State.Teams[side];
                // the posture the AI of the other side already changed in the match stays
                Posture? previous = team.Tactic.Posture;
                team.Tactic = MatchTactic.Create(State.Data, lineups[side], lineups[1 - side]);
                if (side != State.UserSide && previous.HasValue)
                {
                    team.Tactic.ChangePosture(previous.Value);
                }
                team.Recalculate(State.Data.Laws.PlayersOnPitch);
            }
            State.UserTookOver = true;
            return null;
        }

        public string ChangeApproach(Approach approach)
        {
            string refusal = Begin();
            if (refusal != null)
            {
                return refusal;
            }
            if (State.Phase == MatchPhase.PenaltyShootout)
            {
                return "Nos pênaltis não se muda a tática.";
            }
            return State.AskApproach(State.UserSide, approach);
        }

        public string Talk(TeamTalk talk)
        {
            string refusal = Begin();
            if (refusal != null)
            {
                return refusal;
            }
            if (State.Phase != MatchPhase.HalfTime)
            {
                return "A preleção é só no intervalo.";
            }
            if (_talked)
            {
                return "A preleção já foi feita.";
            }
            _talked = true;
            int side = State.UserSide;
            Team team = State.Teams[side];
            int diff = team.Goals - State.Teams[1 - side].Goals;
            ChaCha8Rng rng = State.TalkRng();
            var ids = new List<int>();
            foreach (FieldPlayer j in team.Players)
            {
                ids.Add(j.Id);
            }
            foreach ((FieldPlayer j, int _) in team.Outside)
            {
                ids.Add(j.Id);
            }
            var reactions = new Dictionary<int, TalkReaction>();
            foreach (int id in ids)
            {
                bool right = talk == TeamTalk.Praise ? diff >= 0
                    : talk == TeamTalk.DemandIntensity ? diff <= 0
                    : diff > 0 || (State.Performances.TryGetValue(id, out Performance p) && p.Yellows > 0);
                uint inspired = right ? 6000u : 1500u, shaken = right ? 500u : 4000u;
                uint draw = rng.Below(10000);
                TalkReaction reaction = draw < inspired ? TalkReaction.Inspired
                    : draw < inspired + shaken ? TalkReaction.Shaken
                    : TalkReaction.Indifferent;
                reactions[id] = reaction;
                Events.Add(State.TalkEvent(side, id, reaction));
            }
            void React(FieldPlayer j)
            {
                if (reactions.TryGetValue(j.Id, out TalkReaction r) && r != TalkReaction.Indifferent)
                {
                    j.Encourage(r == TalkReaction.Inspired ? Inspired : Shaken);
                }
            }
            foreach (FieldPlayer j in team.Players)
            {
                React(j);
            }
            foreach ((FieldPlayer j, int _) in team.Outside)
            {
                React(j);
            }
            team.Recalculate(State.Data.Laws.PlayersOnPitch);
            return null;
        }
    }

    internal sealed partial class MatchState
    {
        public ChaCha8Rng TalkRng() => Stream(TalkStream, null);

        public EngineEvent TalkEvent(int side, int player, TalkReaction reaction)
        {
            EngineEvent e = Play(MatchEventKind.TeamTalkHeard, side, player);
            e.Detail = (int)reaction;
            return e;
        }
    }
}
