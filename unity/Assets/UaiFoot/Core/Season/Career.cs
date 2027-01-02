// The career: the one door of the season for the screens and the balance tool. Here: start, resume and the days.
using System;
using System.Collections.Generic;
using System.Text;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const string DefaultCoachName = "Téc. Uai";
        private const int MaxCoachName = 24;

        private Career(SeasonContent content, CareerState state)
        {
            Content = content;
            State = state;
            Data = content.Base.Fork();
            SyncData();
        }

        public SeasonContent Content { get; }
        public CareerState State { get; }
        /// <summary>A private copy with today's condition, morale and cohesion.</summary>
        public FriendlyData Data { get; }

        private Tuning Tuning => Content.Tuning;

        /// <param name="clubId">Any club of the three divisions.</param>
        public static Career Start(SeasonContent content, ulong seed, string coachName, int clubId)
        {
            if (content == null)
            {
                throw new ArgumentNullException(nameof(content));
            }
            var state = new CareerState
            {
                Seed = seed,
                CoachName = CleanName(coachName),
                Year = content.SeasonYear,
                Date = Schedule.StartOf(content.SeasonYear, content.Cups),
                SeasonStart = Schedule.StartOf(content.SeasonYear, content.Cups),
                Phase = CareerPhase.Preseason,
                ClubId = clubId,
                Divisions = new DivisionState[content.Divisions.Count],
                Pool = new List<int>(content.Pool).ToArray(),
                Inbox = new List<InboxItem>(),
                Scheduled = new List<Scheduled>(),
                Seen = new List<Seen>(),
                History = new List<SeasonRecord>(),
                NextItemId = 1,
                OfferClubIds = Array.Empty<int>(),
                PresentationDue = true,
                Spells = new List<Spell>(),
                Medals = new List<MedalState>(),
                Clippings = new List<Clipping>(),
                FrontUses = new int[Enum.GetValues(typeof(Front)).Length],
                Rehearsal = new int[Approaches.Count],
                RecentApproaches = new[] { -1, -1, -1, -1 },
                Promises = new List<Promise>(),
                NextPromiseId = 1,
            };
            bool found = false;
            for (int i = 0; i < state.Divisions.Length; i++)
            {
                DivisionInfo info = content.Divisions[i];
                state.Divisions[i] = new DivisionState { Level = info.Level, ClubIds = (int[])info.ClubIds.Clone() };
                found |= Array.IndexOf(info.ClubIds, clubId) >= 0;
            }
            if (!found)
            {
                throw new ArgumentException("Not a club of the divisions: " + clubId, nameof(clubId));
            }
            var career = new Career(content, state);
            career.EnrolClubs();
            career.BuildSeason();
            state.MarketOn = content.Market != null;
            career.ResetPeople(true);
            career.StartContracts();
            career.StartMoney();
            career.BuildCups();
            career.SyncData();
            career.StartWeeks();
            career.PostNotice("bem-vindo", -1, state.Goal);
            career.StartClubYear();
            career.AnnounceStateCup();
            return career;
        }

        public static Career Resume(SeasonContent content, CareerState state)
        {
            if (content == null)
            {
                throw new ArgumentNullException(nameof(content));
            }
            if (state == null)
            {
                throw new ArgumentNullException(nameof(state));
            }
            // a newer game may have more front pages than the save knows
            if (state.FrontUses != null && state.FrontUses.Length < Enum.GetValues(typeof(Front)).Length)
            {
                Array.Resize(ref state.FrontUses, Enum.GetValues(typeof(Front)).Length);
            }
            return new Career(content, state);
        }

        /// <summary>On a match day with the match not played: returns MatchDay and changes nothing.</summary>
        public AdvanceStop AdvanceDay()
        {
            StillWorking();
            if (State.Phase == CareerPhase.SeasonOver)
            {
                return AdvanceStop.SeasonOver;
            }
            if (State.Phase == CareerPhase.Unemployed)
            {
                return AdvanceStop.Sacked;
            }
            if (TodayFixtures().Count > 0)
            {
                return AdvanceStop.MatchDay;
            }
            State.Date++;
            // ties without the user go by on their own
            if (SilentDay() && SeasonPlayed)
            {
                CloseSeason();
                return AdvanceStop.SeasonOver;
            }
            RecoverDay();
            // out of the league the works go on by the week
            if (Schedule.DayOfWeek(State.Date) == DayOfWeek.Monday && (State.Phase == CareerPhase.Preseason || LeagueOver))
            {
                TickWorks(null);
            }
            RunMarketDay();
            bool matchDay = TodayFixtures().Count > 0;
            if (!matchDay && Schedule.DayOfWeek(State.Date) == DayOfWeek.Sunday)
            {
                SundayProtest();
            }
            AdvanceStop inbox = RunInboxDay();
            if (!matchDay)
            {
                // an offer asks for an answer too: OpenBids says which
                return State.Bids.Exists(b => b.Created == State.Date && !b.Agreed) ? AdvanceStop.Decision : inbox;
            }
            ReleaseEmergency(State.ClubId);
            return AdvanceStop.MatchDay;
        }

        private void StillWorking()
        {
            if (State.Phase == CareerPhase.Retired)
            {
                throw new InvalidOperationException("The career is over.");
            }
        }

        /// <summary>League or cup, the nearest; null after the last one or without a club.</summary>
        public Fixture NextFixture
        {
            get
            {
                IReadOnlyList<Fixture> next = NextFixtures(1);
                return next.Count == 0 ? null : next[0];
            }
        }

        /// <summary>Writes today's condition, morale, streak and cohesion in the private copy the matches read.</summary>
        private void SyncData()
        {
            Data.Date = State.Date;
            // a new career has no people before ResetPeople
            if (State.Players == null)
            {
                return;
            }
            foreach (ClubState club in State.Clubs)
            {
                Data.GetClub(club.Id).Cohesion = club.Cohesion;
            }
            foreach (PlayerState state in State.Players)
            {
                Grown(state);
                Player player = Data.GetPlayer(state.Id);
                player.Condition = state.Condition;
                player.Morale = state.Morale;
                player.Streak = StreakToday(state);
            }
        }

        /// <summary>Letters, digits, space, dot, hyphen and apostrophe, 2 to 24; anything less gives the default.</summary>
        private static string CleanName(string name)
        {
            var clean = new StringBuilder();
            foreach (char c in name ?? "")
            {
                if (char.IsLetterOrDigit(c) || c == ' ' || c == '.' || c == '-' || c == '\'')
                {
                    clean.Append(c);
                }
            }
            string result = clean.ToString().Trim();
            if (result.Length > MaxCoachName)
            {
                result = result.Substring(0, MaxCoachName).TrimEnd();
            }
            return result.Length < 2 ? DefaultCoachName : result;
        }
    }
}
