// The public types of the season: the saved state and what the facade answers (docs/technical/season.md).
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed class DivisionInfo
    {
        public int Level;
        public string Name;
        public int[] ClubIds;
    }

    // ---- state: everything below is saved ----

    public enum CareerPhase { Preseason, InSeason, SeasonOver, Unemployed }

    public enum BoardPressure { None, Alert, Ultimatum }

    public sealed class CareerState
    {
        public ulong Seed;
        public string CoachName;
        public int Reputation;
        public int Year, Date;
        public CareerPhase Phase;
        /// <summary>-1 when Unemployed.</summary>
        public int ClubId;
        public int Board, Crowd;
        public BoardPressure Pressure;
        /// <summary>Still missing, only in Ultimatum.</summary>
        public int PressurePoints, PressureGames;
        public int GamesInCharge;
        /// <summary>Worst accepted position.</summary>
        public int Goal;
        /// <summary>+3 = three wins in a row, -2 = two defeats.</summary>
        public int ResultStreak;
        public LineupChoice Lineup;
        /// <summary>Index = level - 1.</summary>
        public DivisionState[] Divisions;
        /// <summary>Ascending.</summary>
        public int[] Pool;
        /// <summary>The 60 in the divisions, by Id.</summary>
        public ClubState[] Clubs;
        /// <summary>Their 1380 players, by Id.</summary>
        public PlayerState[] Players;
        /// <summary>Newest last, at most 60: the oldest closed one leaves.</summary>
        public List<InboxItem> Inbox;
        public List<Scheduled> Scheduled;
        public List<Seen> Seen;
        public List<SeasonRecord> History;
        public int NextItemId;
        /// <summary>Open offers; empty when none.</summary>
        public int[] OfferClubIds;
    }

    public sealed class DivisionState
    {
        public int Level;
        public int[] ClubIds;
        /// <summary>By round, then index: 190.</summary>
        public Fixture[] Fixtures;
    }

    public sealed class Fixture
    {
        public int Id, Level, Round, Date, Home, Away;
        public int HomeGoals = -1, AwayGoals = -1;
        public int HomeYellows, AwayYellows, HomeReds, AwayReds;
        public bool Played => HomeGoals >= 0;
    }

    public sealed class ClubState
    {
        public int Id;
        public int Cohesion;
        /// <summary>Empty before the first match.</summary>
        public int[] LastEleven;
    }

    public sealed class PlayerState
    {
        public int Id, Condition, Morale;
        /// <summary>First day available again; 0 = fit.</summary>
        public int InjuredUntil;
        /// <summary>Matches still to miss.</summary>
        public int Suspended;
        /// <summary>Towards the next suspension: 0..2.</summary>
        public int Yellows;
        /// <summary>Matches in a row with short rest; date of the last one, 0 = never.</summary>
        public int Streak, LastPlayed;
        /// <summary>Of the season; ratings in half stars.</summary>
        public int Apps, Goals, Assists, RatingSum, RatingCount;
        public int UnusedInRow;
        /// <summary>In the club's last match: goals and rating in half stars; 0 for who did not play.</summary>
        public int LastGoals, LastRating;
    }

    public sealed class LineupChoice
    {
        public string Formation;
        public Posture Posture;
        public SlotChoice[] Starters;
        public int[] Bench;
    }

    /// <summary>-1,-1 for the goalkeeper; a lineup always has 11, goalkeeper first.</summary>
    public struct SlotChoice
    {
        public int PlayerId, Row, Col;
    }

    public sealed class InboxItem
    {
        public int Id;
        public string EventId;
        public int PlayerId, OpponentId;
        /// <summary>Deadline is 0 in notices.</summary>
        public int Created, Deadline;
        /// <summary>-1 open, -2 notice.</summary>
        public int Chosen;
        public int Outcome;
        public bool Read;
    }

    public sealed class Scheduled
    {
        public string EventId;
        public int Date, PlayerId;
    }

    public sealed class Seen
    {
        public string EventId;
        public int Date;
    }

    public sealed class SeasonRecord
    {
        public int Year, Level, ClubId, Position, Points, Goal;
        public bool Champion, Promoted, Relegated, Sacked;
        public int ScorerId, ScorerGoals;
    }

    // ---- what the facade answers ----

    public enum AdvanceStop { None, MatchDay, Decision, Notice, Sacked, SeasonOver }

    public sealed class TableRow
    {
        public int Position, ClubId, Points, Played, Wins, Draws, Losses, GoalsFor, GoalsAgainst;
        public bool ByLot;
    }

    public sealed class ScorerRow
    {
        public int PlayerId, ClubId, Goals;
    }

    public sealed class LineupCheck
    {
        public bool Ok;
        /// <summary>In Portuguese.</summary>
        public IReadOnlyList<string> Problems;
        /// <summary>Who causes them.</summary>
        public IReadOnlyList<int> PlayerIds;
    }

    public sealed class JobOffer
    {
        public int ClubId, Level, Goal, StrengthRank;
    }

    public sealed class RoundReport
    {
        public Fixture UserFixture;
        public int BoardBefore, BoardAfter, CrowdBefore, CrowdAfter, PositionBefore, PositionAfter;
        public IReadOnlyList<int> NewlyInjured, NewlySuspended;
        public AdvanceStop Stop;
    }

    public sealed class SeasonSummary
    {
        public SeasonRecord Record;
        /// <summary>Champions by level.</summary>
        public int[] Champions, Promoted, Relegated;
        public int BestPlayerId;
        public int CoachOfYearClubId;
        public int ReputationChange;
        public bool Sacked;
    }

    public sealed class InboxText
    {
        public string Sender, Title, Body;
        public IReadOnlyList<string> Options;
        /// <summary>Null while open.</summary>
        public string Reply;
        public int Default;
    }

    /// <summary>What moved, for the arrows.</summary>
    public sealed class DecisionResult
    {
        public string Reply;
        public int Board, Crowd, Squad, Player, Condition, Cohesion;
    }

    public enum HomeTarget { None, Inbox, Squad }

    public sealed class HomeLine
    {
        public int PlayerId;
        /// <summary>Text up to 22 letters, Action up to 20.</summary>
        public string Text, Action, Clip;
        public HomeTarget Target;
        public int ItemId;
        public bool MedBag;
    }

    // ---- events.json ----

    public sealed class EventDef
    {
        public string Id, Sender, Title, Body, When, Subject;
        /// <summary>Who signs, as the player reads it: "Dona Cida" for CIDA.</summary>
        public string SenderName;
        public int Weight;
        public bool Notice;
        /// <summary>Empty in notices.</summary>
        public EventOption[] Options;
    }

    public sealed class EventOption
    {
        public string Label;
        public bool IsDefault;
        public EventOutcome[] Outcomes;
    }

    public sealed class EventOutcome
    {
        public int Chance;
        public string Reply;
        public EventEffect[] Effects;
    }

    /// <summary>Kind as in inbox-events.md; Event only for Next.</summary>
    public struct EventEffect
    {
        public string Kind;
        public int Amount;
        public string Event;
    }

    // ---- save ----

    public enum LoadError { None, Empty, Damaged, TooNew }

    public sealed class SaveSummary
    {
        public string CoachName;
        public int ClubId, Level, Position, Year, Date, Round;
    }
}
