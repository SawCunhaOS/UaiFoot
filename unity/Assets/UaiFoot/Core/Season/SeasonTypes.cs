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

    public enum CareerPhase
    {
        Preseason, InSeason, SeasonOver, Unemployed,
        /// <summary>The career is over: it can be looked at, not played.</summary>
        Retired,
    }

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
        /// <summary>0..7, which of the coach drawings.</summary>
        public int CoachFace;
        /// <summary>Screens still to be seen: arrival at a club and sacking.</summary>
        public bool PresentationDue, FarewellDue;
        /// <summary>Oldest first; the last one is the job being done or just left.</summary>
        public List<Spell> Spells;
        public List<MedalState> Medals;
        /// <summary>Front pages kept, oldest first, at most 60.</summary>
        public List<Clipping> Clippings;
        /// <summary>How many times each front came up: its next text is another one.</summary>
        public int[] FrontUses;
        /// <summary>The user's club, by Approach.</summary>
        public int[] Rehearsal;
        /// <summary>The last four matches, newest last; -1 = none.</summary>
        public int[] RecentApproaches;
        public Focus Focus;
        public Approach FocusApproach;
        /// <summary>Days of the same focus in a row.</summary>
        public int FocusDays;
        /// <summary>Of physical work since the last match.</summary>
        public int PhysicalDays;
        /// <summary>DuelResult of the last match, and its day.</summary>
        public int LastDuel, LastDuelDate;
        /// <summary>Bit by Approach used or trained since Monday.</summary>
        public int RehearsedWeek;
        /// <summary>Open ones only.</summary>
        public List<Promise> Promises;
        public int NextPromiseId;
        /// <summary>Focus + 1 that wore the squad out and was not rested from yet; 0 = none.</summary>
        public int WornFocus;
        /// <summary>The user's money of the last round.</summary>
        public MoneyLine LastRound = new MoneyLine();
        public int RoundsInRed;
        /// <summary>Open ones, for the user's players.</summary>
        public List<Bid> Bids = new List<Bid>();
        /// <summary>Who does not talk until a date.</summary>
        public List<ClosedDoor> Doors = new List<ClosedDoor>();
        /// <summary>The user's players for sale.</summary>
        public List<Listing> Listings = new List<Listing>();
        /// <summary>Of this season, newest last, at most 200.</summary>
        public List<Deal> Deals = new List<Deal>();
        public int NextBidId = 1;
        public bool MarketOn;
        public List<CupState> Cups = new List<CupState>();
        /// <summary>The draw of a phase the user is in, not seen yet.</summary>
        public bool DrawDue;
        /// <summary>First day of the year.</summary>
        public int SeasonStart;
        public List<CupRecord> CupHistory = new List<CupRecord>();
        public List<LeagueSummary> Leagues = new List<LeagueSummary>();
        public List<Legend> Legends = new List<Legend>();
        public List<Memory> Memories = new List<Memory>();
        /// <summary>One for each club the user has coached, with club.json.</summary>
        public List<ClubBook> Books = new List<ClubBook>();
        /// <summary>Null when there is none.</summary>
        public SponsorDeal Sponsor;
        public List<SponsorDeal> SponsorOffers = new List<SponsorDeal>();
        /// <summary>Last league round the offers wait for.</summary>
        public int OffersUntilRound;
        public List<Youngster> House = new List<Youngster>();
        /// <summary>Last year with the trial done.</summary>
        public int TrialYear;
        /// <summary>Who came to the trial of this week.</summary>
        public List<Youngster> Candidates = new List<Youngster>();
        /// <summary>Former players of the user who coach other clubs.</summary>
        public List<ExCoach> Coaches = new List<ExCoach>();
    }

    // saved: new ones go at the end
    public enum Work { Stands, Pitch, Training, Academy, Lockers }

    public enum SponsorKind { Calm, Goal, Bold }

    public enum Demand
    {
        None, PositionByRound10, ThreeWinsInARow, TwentyGoalsByRound12, AttackAtHome, HomegrownFive, NoRedFiveRounds,
        CupPhaseOne,
    }

    /// <summary>The works of a club the user has coached.</summary>
    public sealed class ClubBook
    {
        public int ClubId;
        /// <summary>By Work, 0..3.</summary>
        public int[] Levels;
        /// <summary>Work + 1; 0 = nothing.</summary>
        public int Building;
        /// <summary>Owed is the half paid on delivery.</summary>
        public int RoundsLeft, Owed;
        /// <summary>Delivered but the second half could not be paid.</summary>
        public bool Stopped;
        /// <summary>Date of the last delivery; 0 = none.</summary>
        public int Delivered;
        public List<Plaque> Plaques = new List<Plaque>();
    }

    public sealed class Plaque
    {
        public Work Work;
        public int Level, Year;
    }

    public sealed class SponsorDeal
    {
        /// <summary>Index in Career.Brands.</summary>
        public int Brand;
        public int PerRound, Target, Progress, LastYear;
        public SponsorKind Kind;
        public Demand Demand;
        public bool Met, Failed;
    }

    /// <summary>A kid of the house: not in State.Players until promoted. PlayerId is a borrowed one.</summary>
    public sealed class Youngster
    {
        public int PlayerId, Growth, Talent, BornYear;
        /// <summary>0..2, what Tião says.</summary>
        public int Hint;
        public string Name;
        /// <summary>Growth points owed by what happened, paid at the turn of the year.</summary>
        public int Bonus;
    }

    public sealed class Brand
    {
        public string Name;
        /// <summary>Resources/UI16/stage2/club/sponsor-{Art}.</summary>
        public string Art;
    }

    /// <summary>A former player who coaches now: everything as it was the day he stopped.</summary>
    public sealed class ExCoach
    {
        public int ClubId, PlayerId, Generation, Since, Look, Apps, Goals;
        public string Name;
    }

    // ---- what the long career tells: facts, never sentences (not saved) ----

    public enum RecapKind
    {
        Win, Worst, Scorer, Deal, Newcomer, BiaTitle, BiaUp, BiaGood, BiaMissed, BiaDown, BiaSacked, First, Best, BestRun,
        Fall, FallGame, Star, Last, Numbers, Close,
    }

    public sealed class RecapPage
    {
        public RecapKind Kind;
        public int Year, Date, ClubId = -1, OpponentId = -1, GoalsFor, GoalsAgainst, Price, Goals, Apps;
        /// <summary>Of the player; null = none.</summary>
        public string Name;
        public int Look;
        public Cup Cup;
        public int Level, Position, Seasons, Games, Wins, Titles;
    }

    public enum MeetingKind { Coach, Sacked, Sold, Home, Giant, Beaten }

    public sealed class Meeting
    {
        public MeetingKind Kind;
        public int ClubId, Year, Look;
        public string Name;
    }

    /// <summary>One stay at a club.</summary>
    public sealed class Spell
    {
        public int ClubId, FromYear, ToYear;
        public bool Ended;
        public int Games, Wins, Draws, Losses, GoalsFor, GoalsAgainst, CleanSheets;
        public int WinRun, UnbeatenRun, BestWinRun, BestUnbeaten;
        public MatchMark BestWin = new MatchMark(), WorstLoss = new MatchMark();
        /// <summary>Who scored most for the club in one season of the spell; -1 = nobody yet.</summary>
        public int ScorerId = -1, ScorerGoals, ScorerYear;
        public string ScorerName;
    }

    public sealed class MatchMark
    {
        /// <summary>-1 = no such match.</summary>
        public int OpponentId = -1;
        public int Year, GoalsFor, GoalsAgainst;
    }

    /// <summary>docs/design/newspaper.md, "Medalhas". The values are saved: new ones go at the end.</summary>
    public enum Medal
    {
        FirstWin, Derby, BigWin, Comeback, LateWinner, CleanSheets, FiveWins, HatTrick, Survivor, Crowd, Settled, Parking,
        GoalMet, FairPlay, TopScorer, CoachOfYear, Promoted, Champion, ComebackCoach, TopChampion,
    }

    public sealed class MedalState
    {
        public Medal Medal;
        public int Date, ClubId;
    }

    public enum PageKind { Round, SeasonEnd, Presentation, Sacked, Opening, Cup, Retirement }

    /// <summary>
    /// The situations of docs/design/newspaper.md, "Situações", in the order of the table: the first one that holds
    /// makes the front. Saved: new ones go at the end.
    /// </summary>
    public enum Front
    {
        UltimatumMet, Ultimatum, DebutWin, DebutDraw, DebutLoss, DerbyWin, DerbyDraw, DerbyLoss, Leader, WinStreak5,
        LossStreak5, HatTrick, Comeback, LateWinner, OwnGoalWon, OwnGoalLost, KeeperHero, OutOfZone, Bottom,
        WinStreak3, LossStreak3, BigWin, BigLoss, RedCard, Goalless, Win, TightWin, Draw, Loss, Title, Promotion,
        Relegation, SeasonEnd, Presentation, Sacking, SeasonOpening, GiantKilled, CupTitle, StateTitle, CupOut, CupThrough,
        ContinentTitle, ContinentThrough, ContinentOut, ContinentNight, ExPlayerCoach, Retirement,
    }

    public enum Speech { Board, Crowd, Squad }

    /// <summary>A front page as facts: the words are chosen when it is read.</summary>
    public sealed class Clipping
    {
        public PageKind Kind;
        public Front Front;
        /// <summary>Counts the times this front came up, from 0.</summary>
        public int Variant;
        /// <summary>Of the decisive goal; stoppage 0 in regular time.</summary>
        public int Minute, Stoppage;
        /// <summary>Of the season, for the pages of its end.</summary>
        public int Points;
        public int Date, Year, Round, Level, ClubId, OpponentId;
        public bool Home, Derby;
        public int GoalsFor, GoalsAgainst, PositionBefore, Position, Streak;
        public int PlayerId, PlayerGoals;
        /// <summary>Of PlayerId on the day it was printed; null with no player.</summary>
        public string PlayerName;
        /// <summary>Only in Presentation.</summary>
        public int Speech;
        public int TableFrom;
        /// <summary>Pairs of club and points from TableFrom down.</summary>
        public int[] Table;
        /// <summary>Home, away, home goals, away goals.</summary>
        public int[] Scores;
        /// <summary>Only in Cup pages: which one (Round is then the phase) and divisions of the opponent above.</summary>
        public Cup Cup;
        public int Steps;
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

        /// <summary>None in the league; in a cup Level is 0 and Round is the phase, from 1.</summary>
        public Cup Cup;
        public int HomePens = -1, AwayPens = -1;
        public bool ExtraTime;

        /// <summary>Club id by goals, then penalties; -1 while not played or drawn in the league.</summary>
        public int Winner => !Played ? -1
            : HomeGoals != AwayGoals ? (HomeGoals > AwayGoals ? Home : Away)
            : HomePens != AwayPens ? (HomePens > AwayPens ? Home : Away)
            : -1;
    }

    /// <summary>Continental is for E07; new ones go at the end.</summary>
    public enum Cup { None, State, National, Continental }

    public sealed class CupState
    {
        public Cup Cup;
        /// <summary>"MG" in a state cup; empty in the others.</summary>
        public string State;
        /// <summary>Of the last ties drawn, from 1; 0 before the first draw.</summary>
        public int Phase;
        /// <summary>Ascending.</summary>
        public int[] Alive;
        /// <summary>All phases, by id.</summary>
        public Fixture[] Ties;
        /// <summary>-1 while open.</summary>
        public int ChampionId = -1;
        /// <summary>Null; E07 uses it.</summary>
        public int[] Groups;
    }

    /// <summary>The last tie of the user's club in a cup.</summary>
    public sealed class CupRecord
    {
        public Cup Cup;
        public int Year, ClubId, Phase, OpponentId, GoalsFor, GoalsAgainst;
        public bool Won, ByPens;
        public string State;
    }

    public sealed class LeagueSummary
    {
        public int Year, Level, ChampionId, Points, ScorerId, ScorerClubId, ScorerGoals;
        public string ScorerName;
    }

    public sealed class Legend
    {
        public int PlayerId, Generation, ClubId, FromYear, ToYear, Apps, Goals, Look;
        public string Name;
    }

    public enum MemoryKind
    {
        Title, CupTitle, Promotion, Relegation, Sacking, GiantKilled, BigWin, BigLoss, DerbyWin, Sold, Signed,
        PromiseBroken, YouthDebut,
    }

    public sealed class Memory
    {
        public MemoryKind Kind;
        public int Date, Year, ClubId, OtherClubId, PlayerId, A, B;
        public string PlayerName;
    }

    public sealed class ClubState
    {
        public int Id;
        public int Cohesion;
        /// <summary>Empty before the first match.</summary>
        public int[] LastEleven;
        /// <summary>Thousands of reais; TvPlus is for later.</summary>
        public int Cash, TvPlus, NextSearch;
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
        /// <summary>Out on leave given by an answer, not injured.</summary>
        public bool OnLeave;
        /// <summary>Where he plays; -1 free.</summary>
        public int ClubId = -1;
        /// <summary>Who owns him: ClubId unless on loan.</summary>
        public int OwnerId = -1;
        /// <summary>Thousands per round; a loan is split in two.</summary>
        public int Wage;
        /// <summary>Last season of the contract.</summary>
        public int ContractYear;
        /// <summary>Added to every attribute; Talent is the most it can reach.</summary>
        public int Growth, Talent;
        /// <summary>0 and 0 for who is in the data.</summary>
        public int Generation, BornYear;
        /// <summary>Null unless Generation is above 0.</summary>
        public string Name;
        /// <summary>Date of the last move and what the club paid; 0 at the start.</summary>
        public int Joined, PaidPrice;
        /// <summary>Of the season, in the cups: not in the league's scorers.</summary>
        public int CupGoals;
        /// <summary>Apps and goals of the season that are not to be counted again in the legends.</summary>
        public int UncountedApps, UncountedGoals;
        /// <summary>Came from the house; has played an official match for the user.</summary>
        public bool Homegrown, Debuted;
    }

    public sealed class MoneyLine
    {
        public int Tv, Gate, WinBonus, Wages, Other;
    }

    public sealed class Bid
    {
        public int Id, PlayerId, ClubId, Price, Created, Deadline;
        public bool Raised, Loan;
        /// <summary>Brought by the president when the money is gone; sold and waiting for the window.</summary>
        public bool Rescue, Agreed;
    }

    public sealed class ClosedDoor
    {
        public int PlayerId, Until;
    }

    public sealed class Listing
    {
        public int PlayerId, Since;
    }

    // saved: new ones go at the end
    public enum DealKind { Transfer, Loan, LoanEnd, Free, Release, Renewal, ContractEnd, Retired, Newcomer }

    public sealed class Deal
    {
        public int Date, PlayerId, From, To, Price;
        public DealKind Kind;
    }

    public sealed class LineupChoice
    {
        public string Formation;
        public Posture Posture;
        public SlotChoice[] Starters;
        public int[] Bench;
        public Approach Approach;
    }

    // saved: new ones go at the end
    public enum Focus { Physical, Tactical, Rest }

    public enum Trait { Leader, Hothead, Vain, Homebody, Partygoer, Hardworker, Quiet }

    public enum PromiseKind { Starter, Place, Rest, Renew }

    public sealed class Promise
    {
        public int Id, PlayerId, Made, Done, Needed, RoundsLeft;
        public PromiseKind Kind;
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
        /// <summary>What the message recalls; null = nothing.</summary>
        public Memory Past;
        /// <summary>-1 = the event itself tells it; else the line of Bia's notebook.</summary>
        public int PastLine = -1;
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
        public string ScorerName;
        /// <summary>For the trophy shelf.</summary>
        public bool CoachOfYear;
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
        /// <summary>Only for a cup tie of the user: prize in thousands, through, and champion.</summary>
        public int Prize;
        public bool Through, Champion;
        /// <summary>The user's approach and how it did against the other one.</summary>
        public Approach Approach;
        public DuelResult Duel;
        /// <summary>Of that approach, before and after the match.</summary>
        public int RehearsalBefore, RehearsalAfter;
        public IReadOnlyList<Promise> Kept = System.Array.Empty<Promise>(), Broken = System.Array.Empty<Promise>();
        /// <summary>Thousands the sponsor paid.</summary>
        public int Sponsor;
        /// <summary>The work delivered in this round.</summary>
        public Work? Opened;
        /// <summary>Who played for the first time; -1 when none.</summary>
        public int DebutId = -1;
        /// <summary>A group game that settled nothing for the user yet; out = a cup tie, not InGroup and not Through.</summary>
        public bool InGroup;
        public int GroupPosition;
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
        /// <summary>Bia's line under the text; null = none.</summary>
        public string Notebook;
    }

    /// <summary>What moved, for the arrows.</summary>
    public sealed class DecisionResult
    {
        public string Reply;
        public int Board, Crowd, Squad, Player, Condition, Cohesion;
        /// <summary>Rehearsal of the current approach.</summary>
        public int Drill;
        /// <summary>Thousands of reais that came in or went out.</summary>
        public int Cash;
        /// <summary>Rounds the work got closer (negative = later) and growth points owed to a kid of the house.</summary>
        public int Works, Youth;
        public PromiseKind? Promise;
    }

    public enum Sector { Midfield, Attack, Defence, Goalkeeper }

    /// <summary>What is known of an opponent.</summary>
    public sealed class ScoutReport
    {
        public int ClubId;
        public Approach Main, Second;
        /// <summary>The approaches that beat Main.</summary>
        public IReadOnlyList<Approach> Weak;
        public Sector Weakest;
        /// <summary>Their strength less the user's, as the AI sees it at home or away.</summary>
        public int Gap;
        public bool KnowsYourWay;
        public Approach? Suggestion;
        public Posture SuggestedPosture;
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
        /// <summary>Talks about focus, approach, personality or promise: out of the draw without tactics.json.</summary>
        internal bool NeedsTactics;
        internal bool NeedsMarket;
        /// <summary>Of docs/design/club.md.</summary>
        internal bool NeedsClub;
        /// <summary>Its trigger is one of docs/design/cups.md.</summary>
        internal bool AboutCups;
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
        public bool Retired;
        public int Titles, FirstYear;
    }
}
