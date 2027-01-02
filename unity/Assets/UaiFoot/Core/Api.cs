// Public types of the engine. Rust sources: crates/rules/src/player_rules.rs (Position, Posture),
// crates/core/src/match_sim/state.rs (MatchPhase), crates/core/src/events.rs (MatchEvent).
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    /// <summary>Same order as the Rust enum: from the defence to the attack.</summary>
    public enum Position { Gol, Zag, Ld, Le, Ala, Vol, Mc, Mei, Pd, Pe, Sa, Ca }

    /// <summary>Same five as the Rust, same order.</summary>
    public enum Posture { Retranca, Defensiva, Equilibrada, Ofensiva, TudoAoAtaque }

    /// <summary>Half-time talk: Elogiar, Cobrar intensidade, Pedir calma.</summary>
    public enum TeamTalk { Praise, DemandIntensity, AskCalm }

    public enum MatchPhase { FirstHalf, HalfTime, SecondHalf, ExtraFirstHalf, ExtraHalfTime, ExtraSecondHalf, PenaltyShootout, Finished }

    /// <summary>
    /// PlayerId / OtherPlayerId / ClubId are -1 when the event has none. Detail is 0 except where said.
    /// </summary>
    public enum MatchEventKind
    {
        Goal,
        Assist,
        /// <summary>A shot, including the penalty and the direct free kick.</summary>
        Shot,
        Tackle,
        /// <summary>PlayerId is the corner taker.</summary>
        Corner,
        Foul,
        /// <summary>PlayerId is the goalkeeper (club of the goalkeeper).</summary>
        DifficultSave,
        /// <summary>ClubId/PlayerId of who scored against their own goal: the other side scores.</summary>
        OwnGoal,
        PenaltyAwarded,
        Offside,
        YellowCard,
        RedCard,
        /// <summary>PlayerId committed the foul the referee let go.</summary>
        Advantage,
        MedicalAttention,
        Injury,
        PlaysThroughInjury,
        /// <summary>PlayerId left, OtherPlayerId came in.</summary>
        Substitution,
        CountdownViolation,
        /// <summary>PlayerId gets the throw-in.</summary>
        ThrowInReversed,
        /// <summary>Coach card, PlayerId -1. Detail: 0 yellow, 1 red.</summary>
        StaffCard,
        AssistantInCharge,
        /// <summary>ClubId is the winner.</summary>
        Walkover,
        /// <summary>
        /// The VAR changed the call. Detail: the final <see cref="VarDecision"/>; PlayerId the player judged;
        /// OtherPlayerId the player of the final card, or -1.
        /// </summary>
        DecisionReviewed,
        ExtraTimeStarted,
        /// <summary>ClubId/PlayerId the taker, OtherPlayerId the goalkeeper. Detail: <see cref="ShootoutOutcome"/>.</summary>
        ShootoutKick,
        /// <summary>ClubId is the winner.</summary>
        ShootoutEnded,
        /// <summary>Detail: <see cref="TalkReaction"/> of PlayerId.</summary>
        TeamTalkHeard,
        /// <summary>ClubId changed, or is found to play, the approach in Detail (<see cref="Approach"/>).</summary>
        ApproachChanged
    }

    public enum ShootoutOutcome { Scored, Saved, Missed }

    public enum VarDecision { Goal, Offside, NoOffside, BallOut, AttackingFoul, Penalty, NoPenalty, Corner, GoalKick, NoCard, YellowCard, RedCard }

    public enum TalkReaction { Inspired, Indifferent, Shaken }

    /// <summary>How the shot was created. The engine has no shot from a corner or a rebound.</summary>
    public enum ShotOrigin { Unknown, OpenPlay, DirectFreeKick, Penalty }

    /// <summary>
    /// Where the shot ended. Unknown: a missed direct free kick, which the engine does not tell apart. OffTarget is
    /// wide, or a missed penalty the keeper did not save. Disallowed: the ball went in and the goal did not stand.
    /// </summary>
    public enum ShotOutcome { Unknown, Goal, Saved, HardSave, Woodwork, OffTarget, Blocked, Disallowed }

    /// <summary>For staging only: it comes from draws the engine already makes.</summary>
    public readonly struct ShotInfo
    {
        internal ShotInfo(ShotOrigin origin, ShotOutcome outcome, bool deflected)
        {
            Origin = origin;
            Outcome = outcome;
            Deflected = deflected;
        }

        public ShotOrigin Origin { get; }
        public ShotOutcome Outcome { get; }
        /// <summary>A defender touched it on the way.</summary>
        public bool Deflected { get; }
    }

    public sealed class Kit
    {
        internal Kit(string shirt, string shorts, string socks)
        {
            Shirt = shirt;
            Shorts = shorts;
            Socks = socks;
        }

        public string Shirt { get; }
        public string Shorts { get; }
        public string Socks { get; }
    }

    public sealed class Club
    {
        public int Id { get; internal set; }
        public string Slug { get; internal set; }
        public string Name { get; internal set; }
        public string State { get; internal set; }
        public string CoachName { get; internal set; }
        public string StadiumName { get; internal set; }
        /// <summary>"#rrggbb"</summary>
        public string PrimaryColor { get; internal set; }
        public string SecondaryColor { get; internal set; }
        public IReadOnlyList<Kit> Kits { get; internal set; }
        /// <summary>0..100, mean strength of the default eleven.</summary>
        public int Strength { get; internal set; }
        public Lineup DefaultLineup { get; internal set; }

        internal int CoachId;
        /// <summary>Team cohesion, 0..100 (50 = neutral).</summary>
        internal int Cohesion;
    }

    public sealed class Player
    {
        public int Id { get; internal set; }
        public string Name { get; internal set; }
        public Position NaturalPosition { get; internal set; }
        public int ShirtNumber { get; internal set; }
        /// <summary>0..100, at the natural position.</summary>
        public int Strength { get; internal set; }

        internal int Morale;
        internal int Condition;
        /// <summary>Matches in a row already played before this one.</summary>
        internal int Streak;
        internal int[] Attributes;
        /// <summary>Per position: -1 unknown, 0 natural, 1 adapted, 2 improvised.</summary>
        internal int[] Familiarity;
        internal bool FreeKickTrait;
        internal bool PenaltyStopperTrait;
    }

    public sealed class Lineup
    {
        public int ClubId { get; internal set; }
        public string Formation { get; internal set; }
        public Posture Posture { get; internal set; }
        public IReadOnlyList<Starter> Starters { get; internal set; }
        public IReadOnlyList<int> Bench { get; internal set; }

        /// <summary>Styles, roles, instructions and takers; null = neutral.</summary>
        internal Tactic Tactic;
    }

    /// <summary>Row 0 is nearest the own goal, Col 0 the attacker's left; -1,-1 for the goalkeeper.</summary>
    public readonly struct Starter
    {
        internal Starter(int playerId, Position position, int row, int col)
        {
            PlayerId = playerId;
            Position = position;
            Row = row;
            Col = col;
        }

        public int PlayerId { get; }
        public Position Position { get; }
        public int Row { get; }
        public int Col { get; }
    }

    public readonly struct PitchPlayer
    {
        internal PitchPlayer(int playerId, Position position, int row, int col)
        {
            PlayerId = playerId;
            Position = position;
            Row = row;
            Col = col;
        }

        public int PlayerId { get; }
        public Position Position { get; }
        public int Row { get; }
        public int Col { get; }
    }

    public readonly struct MatchClock
    {
        internal MatchClock(int minute, int stoppage)
        {
            Minute = minute;
            Stoppage = stoppage;
        }

        public int Minute { get; }
        public int Stoppage { get; }
    }

    public sealed class TeamStats
    {
        public int PossessionPercent { get; internal set; }
        public int Shots { get; internal set; }
        public int OnTarget { get; internal set; }
        public int Corners { get; internal set; }
        public int Fouls { get; internal set; }
        public int Offsides { get; internal set; }
        public int Yellows { get; internal set; }
        public int Reds { get; internal set; }
    }

    public readonly struct CommandResult
    {
        internal CommandResult(bool ok, string reason, IReadOnlyList<MatchEvent> events)
        {
            Ok = ok;
            Reason = reason;
            Events = events;
        }

        public bool Ok { get; }
        /// <summary>In Portuguese; null when Ok.</summary>
        public string Reason { get; }
        /// <summary>Never null.</summary>
        public IReadOnlyList<MatchEvent> Events { get; }
    }

    public readonly struct MatchEvent
    {
        internal MatchEvent(MatchEventKind kind, int minute, int stoppage, int clubId, int playerId, int otherPlayerId, int detail, int homeScore, int awayScore, ShotInfo shot)
        {
            Kind = kind;
            Minute = minute;
            Stoppage = stoppage;
            ClubId = clubId;
            PlayerId = playerId;
            OtherPlayerId = otherPlayerId;
            Detail = detail;
            HomeScore = homeScore;
            AwayScore = awayScore;
            Shot = shot;
        }

        public MatchEventKind Kind { get; }
        public int Minute { get; }
        public int Stoppage { get; }
        public int ClubId { get; }
        public int PlayerId { get; }
        /// <summary>Who came in, goalkeeper of a shootout kick; -1 if none.</summary>
        public int OtherPlayerId { get; }
        /// <summary>Shootout outcome, VAR decision, team-talk reaction; see <see cref="MatchEventKind"/>.</summary>
        public int Detail { get; }
        /// <summary>Goals right after the event (the shootout is not counted).</summary>
        public int HomeScore { get; }
        public int AwayScore { get; }
        /// <summary>Filled for Shot, Goal and OwnGoal; all Unknown otherwise.</summary>
        public ShotInfo Shot { get; }

        public override string ToString() => $"{Minute}+{Stoppage} {Kind} club={ClubId} player={PlayerId} other={OtherPlayerId} detail={Detail} {HomeScore}x{AwayScore}";
    }

    public sealed class PlayerRating
    {
        public int PlayerId { get; internal set; }
        public int ClubId { get; internal set; }
        /// <summary>1..20 = 0.5..10.0; 0 = no rating ("s/n").</summary>
        public int HalfStars { get; internal set; }
        public bool IsManOfTheMatch { get; internal set; }
        public int Goals { get; internal set; }
        public int Assists { get; internal set; }
    }
}
