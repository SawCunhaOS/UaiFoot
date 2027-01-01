using System;
using UaiFoot.Core;

namespace UaiFoot.Game
{
    /// <summary>Drives the engine at the pace of the staging.</summary>
    public sealed class MatchSession
    {
        private const float FinalWhistlePause = 2.5f;
        // the clock runs: a minute with nothing to show goes by faster than one with a chance
        private const float QuietTempo = 1.9f;
        private const float EventTempo = 1.45f;

        private float tempo = 1f;

        private bool halfTimeSeen;
        private float afterFinish;
        // minutes played and how many of them the home side had the ball, as far as the stats tell
        private int minutes, homeMinutes;

        public FriendlyMatch Match { get; }
        public MatchDirector Director { get; }
        public int UserSide { get; }

        public float Speed = 1f;
        public bool Paused;
        /// <summary>The user side has to press on to start the second half.</summary>
        public bool AtHalfTime { get; private set; }
        public bool Over { get; private set; }
        public int Minute { get; private set; }
        public int Stoppage { get; private set; }
        /// <summary>Phase of the play on screen.</summary>
        public MatchPhase Phase => Director.Phase;

        /// <summary>Raised when the clock or the staging moved to a new engine step.</summary>
        public event Action Stepped;

        public MatchSession(FriendlyData data, int homeClubId, int awayClubId, FriendlyMatch match, int userSide, int seed)
        {
            Match = match;
            UserSide = userSide;
            Director = new MatchDirector(seed, homeClubId, awayClubId);
            Director.SetPosture(0, data.GetClub(homeClubId).DefaultLineup.Posture);
            Director.SetPosture(1, data.GetClub(awayClubId).DefaultLineup.Posture);
            Director.SetLineups(match.OnPitch(0), match.OnPitch(1));
        }

        public void Update(float dt)
        {
            if (Paused || Over || AtHalfTime)
                return;
            Director.Update(dt * Speed * tempo);
            if (!Director.Busy)
                Advance(dt * Speed);
        }

        private void Advance(float dt)
        {
            Director.Sync(0, Match.OnPitch(0));
            Director.Sync(1, Match.OnPitch(1));

            if (Match.Finished)
            {
                if (afterFinish == 0f)
                    Stepped?.Invoke();
                afterFinish += dt;
                Over = afterFinish >= FinalWhistlePause;
                return;
            }

            if (Match.Phase == MatchPhase.HalfTime && UserSide >= 0 && !halfTimeSeen)
            {
                Director.SetPhase(MatchPhase.HalfTime);
                AtHalfTime = true;
                Stepped?.Invoke();
                return;
            }

            MatchPhase phase = Match.Phase;
            Director.SetPhase(phase);
            var events = Match.Step();
            Minute = Match.Clock.Minute;
            Stoppage = Match.Clock.Stoppage;
            var hints = new PlayHints();
            if (phase != MatchPhase.HalfTime && phase != MatchPhase.ExtraHalfTime && phase != MatchPhase.PenaltyShootout)
                hints.Possession = PossessionOf(events);
            tempo = events.Count == 0 ? QuietTempo : EventTempo;
            Director.Play(events, hints);
            Stepped?.Invoke();
        }

        // Who had the ball in the step: told by its events, otherwise by how the percentage moved.
        private int PossessionOf(System.Collections.Generic.IReadOnlyList<MatchEvent> events)
        {
            minutes++;
            int estimate = (int)Math.Round(Match.Stats(0).PossessionPercent * minutes / 100.0);
            int side = estimate > homeMinutes ? 0 : 1;
            homeMinutes = estimate;

            for (int i = 0; i < events.Count; i++)
            {
                int club = Director.SideOfClub(events[i].ClubId);
                switch (events[i].Kind)
                {
                    case MatchEventKind.Shot:
                    case MatchEventKind.Goal:
                    case MatchEventKind.Corner:
                    case MatchEventKind.Offside:
                    case MatchEventKind.PenaltyAwarded:
                        return club;
                    case MatchEventKind.Foul:
                    case MatchEventKind.Tackle:
                    case MatchEventKind.OwnGoal:
                    case MatchEventKind.Advantage:
                    case MatchEventKind.DifficultSave:
                        return 1 - club;
                }
            }
            return side;
        }

        public void StartSecondHalf()
        {
            halfTimeSeen = true;
            AtHalfTime = false;
        }

        public CommandResult Substitute(int playerOut, int playerIn) => Staged(Match.Substitute(playerOut, playerIn));

        public CommandResult TeamTalk(TeamTalk talk) => Staged(Match.TeamTalk(talk));

        public CommandResult ChangePosture(Posture posture)
        {
            CommandResult result = Match.ChangePosture(posture);
            if (result.Ok)
                Director.SetPosture(UserSide, posture);
            return Staged(result);
        }

        private CommandResult Staged(CommandResult result)
        {
            if (result.Ok && result.Events != null)
                Director.PlayCommand(result.Events);
            return result;
        }

        public void SkipToEnd()
        {
            Director.Clear();
            AtHalfTime = false;
            while (!Match.Finished)
                Match.Step();
            Minute = Match.Clock.Minute;
            Stoppage = Match.Clock.Stoppage;
            Over = true;
            Stepped?.Invoke();
        }
    }
}
