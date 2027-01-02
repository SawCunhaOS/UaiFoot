// The match day: the user's match, the other ones, the close of the round and the tables.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const int Turns = 1;
        // SystemTag of the season's draws, and its purposes (docs/technical/season.md, "Sementes")
        private const int SeasonTag = 40;
        private const uint ScheduleDraw = 1;
        private const uint LotDraw = 2;
        private const uint PoolDraw = 3;
        private const uint OfferDraw = 4;

        // today's matches, kept until CloseRound; never saved
        private readonly SortedDictionary<int, FriendlyMatch> _results = new SortedDictionary<int, FriendlyMatch>();
        private FriendlyMatch _userMatch;
        private bool _userFinished;

        /// <summary>Test hook: simulate the other matches from last to first.</summary>
        internal bool SimulateBackwards;

        /// <summary>Throws if the lineup is not valid.</summary>
        public FriendlyMatch CreateUserMatch()
        {
            StillWorking();
            Fixture fixture = UserFixtureToday();
            if (fixture == null || _userFinished)
            {
                throw new InvalidOperationException("No match of the user to play today.");
            }
            ReleaseEmergency(State.ClubId);
            LineupCheck check = CheckLineup(State.Lineup);
            if (!check.Ok)
            {
                throw new InvalidOperationException(string.Join(" ", check.Problems));
            }
            _userMatch = BuildMatch(fixture, fixture.Home == State.ClubId ? 0 : 1);
            return _userMatch;
        }

        /// <summary>Throws if the match is not Finished or not today's.</summary>
        public void FinishUserMatch(FriendlyMatch match)
        {
            if (match == null || match != _userMatch || _userFinished)
            {
                throw new InvalidOperationException("Not the user's match of today.");
            }
            if (!match.Finished)
            {
                throw new InvalidOperationException("The match is not finished.");
            }
            _userFinished = true;
        }

        public int PendingMatches
        {
            get
            {
                int pending = 0;
                foreach (Fixture f in TodayFixtures())
                {
                    pending += f.Home != State.ClubId && f.Away != State.ClubId && !_results.ContainsKey(f.Id) ? 1 : 0;
                }
                return pending;
            }
        }

        /// <summary>Plays one other match of the day; false when none was left.</summary>
        public bool SimulateNext()
        {
            List<Fixture> today = TodayFixtures();
            if (SimulateBackwards)
            {
                today.Reverse();
            }
            Fixture next = today.Find(f => f.Home != State.ClubId && f.Away != State.ClubId && !_results.ContainsKey(f.Id));
            if (next == null)
            {
                return false;
            }
            FriendlyMatch match = BuildMatch(next, -1);
            while (!match.Finished)
            {
                match.Step();
            }
            _results.Add(next.Id, match);
            return true;
        }

        /// <summary>Throws while PendingMatches > 0 or the user's match is open.</summary>
        public RoundReport CloseRound()
        {
            List<Fixture> today = TodayFixtures();
            Fixture user = UserFixtureToday();
            if (today.Count == 0 || PendingMatches > 0 || (user != null && !_userFinished))
            {
                throw new InvalidOperationException("The round is not over.");
            }
            var injured = new List<int>();
            var suspended = new List<int>();
            var report = new RoundReport
            {
                UserFixture = user,
                BoardBefore = State.Board,
                CrowdBefore = State.Crowd,
                PositionBefore = UserPosition(),
                NewlyInjured = injured,
                NewlySuspended = suspended,
            };
            NoteSidelined();
            // today's fixtures come by id: the order of what is applied never depends on who was simulated first
            foreach (Fixture f in today)
            {
                FriendlyMatch match = f == user ? _userMatch : _results[f.Id];
                Score(f, match);
                if (f == user)
                {
                    report.DebutId = DebutIn(match);
                }
                ApplyMatch(f, match, report);
            }
            // a day is either of the league or of the cups
            bool cup = today[0].Cup != Cup.None;
            if (!cup)
            {
                PayRound(today);
                TickWorks(report);
                if (user != null)
                {
                    TickSponsor(user, _userMatch, report);
                    TickTrial(user.Round);
                }
            }
            YearChanges = Array.Empty<YearChange>();
            FriendlyMatch played = _userMatch;
            if (user != null)
            {
                ApplyPlan(user, played, report);
                CheckPromises(user, played, report);
                TraitAfterWin();
            }
            _results.Clear();
            _userMatch = null;
            _userFinished = false;
            if (cup)
            {
                CloseCupDay(today, report);
                if (user != null)
                {
                    RecordMatch(user, played, report.PositionBefore);
                    RecordTie(user, report);
                }
            }
            else
            {
                State.Phase = CareerPhase.InSeason;
                if (user != null)
                {
                    ApplyConfidence(user);
                    RecordMatch(user, played, report.PositionBefore);
                }
                if (today.Exists(f => f.Round == 1))
                {
                    DrawNational();
                }
            }
            report.BoardAfter = State.Board;
            report.CrowdAfter = State.Crowd;
            report.PositionAfter = UserPosition();
            report.Stop = AdvanceStop.None;
            // out of the cups when the league ends: what is left of them is played now
            if (LeagueOver && !UserWaits)
            {
                FinishCups();
            }
            if (SeasonPlayed)
            {
                CloseSeason();
                report.Stop = AdvanceStop.SeasonOver;
            }
            else if (MustSack && !LeagueOver)
            {
                SackUser();
                report.Stop = AdvanceStop.Sacked;
            }
            return report;
        }

        /// <summary>0 = pool.</summary>
        public int LevelOf(int clubId) => LevelIn(State.Divisions, clubId);

        public IReadOnlyList<TableRow> Table(int level)
        {
            DivisionState division = State.Divisions[level - 1];
            ChaCha8Rng lot = SeedTree.Stream(State.Seed, SeasonTag, LotDraw, Schedule.Day(State.Year, 1, 1), (uint)level, null);
            return Standings.Build(division.ClubIds, division.Fixtures, lot);
        }

        /// <param name="round">1..19</param>
        public IReadOnlyList<Fixture> Round(int level, int round) =>
            Array.FindAll(State.Divisions[level - 1].Fixtures, f => f.Round == round);

        public IReadOnlyList<ScorerRow> Scorers(int level, int count)
        {
            var rows = new List<ScorerRow>();
            foreach (int club in State.Divisions[level - 1].ClubIds)
            {
                foreach (int id in Squad(club))
                {
                    int goals = Player(id).Goals;
                    if (goals > 0)
                    {
                        rows.Add(new ScorerRow { PlayerId = id, ClubId = club, Goals = goals });
                    }
                }
            }
            rows.Sort((a, b) => a.Goals != b.Goals ? b.Goals.CompareTo(a.Goals) : a.PlayerId.CompareTo(b.PlayerId));
            if (rows.Count > count)
            {
                rows.RemoveRange(Math.Max(0, count), rows.Count - Math.Max(0, count));
            }
            return rows;
        }

        /// <summary>The fixtures of State.Year for the clubs in State.Divisions.</summary>
        internal void BuildSeason()
        {
            int[] dates = Schedule.Dates(State.Year, (State.Divisions[0].ClubIds.Length - 1) * Turns);
            foreach (DivisionState division in State.Divisions)
            {
                ChaCha8Rng rng = SeedTree.Stream(State.Seed, SeasonTag, ScheduleDraw, dates[0], (uint)division.Level, null);
                List<(int Home, int Away)[]> rounds = Schedule.Rounds(division.ClubIds, Turns, rng);
                var fixtures = new List<Fixture>();
                for (int r = 0; r < rounds.Count; r++)
                {
                    for (int i = 0; i < rounds[r].Length; i++)
                    {
                        fixtures.Add(new Fixture
                        {
                            Id = State.Year * 1000 + (division.Level - 1) * 200 + r * 10 + i,
                            Level = division.Level,
                            Round = r + 1,
                            Date = dates[r],
                            Home = rounds[r][i].Home,
                            Away = rounds[r][i].Away,
                        });
                    }
                }
                division.Fixtures = fixtures.ToArray();
            }
        }

        private static int LevelIn(DivisionState[] divisions, int clubId)
        {
            foreach (DivisionState division in divisions)
            {
                if (Array.IndexOf(division.ClubIds, clubId) >= 0)
                {
                    return division.Level;
                }
            }
            return 0;
        }

        /// <summary>Not played yet, by id.</summary>
        private List<Fixture> TodayFixtures()
        {
            var today = new List<Fixture>();
            foreach (DivisionState division in State.Divisions)
            {
                foreach (Fixture f in division.Fixtures)
                {
                    if (f.Date == State.Date && !f.Played)
                    {
                        today.Add(f);
                    }
                }
            }
            foreach (CupState cup in State.Cups)
            {
                foreach (Fixture f in cup.Ties)
                {
                    if (f.Date == State.Date && !f.Played)
                    {
                        today.Add(f);
                    }
                }
            }
            return today;
        }

        /// <summary>Of the user's club this year, played, by date.</summary>
        internal List<Fixture> MyMatches()
        {
            var mine = new List<Fixture>();
            void Take(Fixture[] fixtures)
            {
                foreach (Fixture f in fixtures)
                {
                    if (f.Played && (f.Home == State.ClubId || f.Away == State.ClubId))
                    {
                        mine.Add(f);
                    }
                }
            }
            int level = LevelOf(State.ClubId);
            if (level != 0)
            {
                Take(State.Divisions[level - 1].Fixtures);
            }
            foreach (CupState cup in State.Cups)
            {
                Take(cup.Ties);
            }
            mine.Sort((a, b) => a.Date.CompareTo(b.Date));
            return mine;
        }

        /// <summary>The round of the league, or the ties of the phase.</summary>
        internal List<Fixture> SameDay(Fixture fixture) =>
            new List<Fixture>(fixture.Cup == Cup.None ? Round(fixture.Level, fixture.Round) : Ties(fixture.Cup, fixture.Round));

        /// <summary>Played or not.</summary>
        internal bool PlaysToday(int clubId)
        {
            bool Among(Fixture[] fixtures) =>
                Array.Exists(fixtures, f => f.Date == State.Date && (f.Home == clubId || f.Away == clubId));
            foreach (DivisionState division in State.Divisions)
            {
                if (Among(division.Fixtures))
                {
                    return true;
                }
            }
            return State.Cups.Exists(c => Among(c.Ties));
        }

        private static void Score(Fixture f, FriendlyMatch match)
        {
            f.HomeGoals = match.Score(0);
            f.AwayGoals = match.Score(1);
            TeamStats home = match.Stats(0), away = match.Stats(1);
            f.HomeYellows = home.Yellows;
            f.HomeReds = home.Reds;
            f.AwayYellows = away.Yellows;
            f.AwayReds = away.Reds;
            if (f.Cup != Cup.None)
            {
                int[] shootout = match.ShootoutScore;
                f.HomePens = shootout == null ? -1 : shootout[0];
                f.AwayPens = shootout == null ? -1 : shootout[1];
                f.ExtraTime = match.HadExtraTime;
            }
        }

        private Fixture UserFixtureToday() => TodayFixtures().Find(f => f.Home == State.ClubId || f.Away == State.ClubId);

        private int UserPosition()
        {
            int level = LevelOf(State.ClubId);
            if (level == 0)
            {
                return 0;
            }
            foreach (TableRow row in Table(level))
            {
                if (row.ClubId == State.ClubId)
                {
                    return row.Position;
                }
            }
            return 0;
        }

        internal FriendlyMatch BuildMatch(Fixture fixture, int userSide)
        {
            // written once, before the first match of the day: then the copy stays and the order does not matter
            if (_results.Count == 0 && !_userFinished)
            {
                SyncData();
            }
            var input = new MatchInput
            {
                Match = fixture.Id,
                Days = fixture.Date,
                Type = Content.IsDerby(fixture.Home, fixture.Away) ? MatchType.Classico
                    : fixture.Cup == Cup.None ? MatchType.Liga : MatchType.Copa,
                Home = EngineLineup(fixture.Home, KickOff(fixture, true)),
                Away = EngineLineup(fixture.Away, KickOff(fixture, false)),
                Chaos = Data.Chaos,
                Limit = SubstitutionLimit.Oficial,
                Referee = FriendlyMatch.ChooseReferee(Data, State.Seed, fixture.Id),
                Tiebreak = fixture.Cup == Cup.None ? TiebreakMode.None
                    : fixture.Cup == Cup.State ? TiebreakMode.PenaltiesOnly
                    // a group game may end level
                    : IsGroupPhase(fixture.Cup, fixture.Round) ? TiebreakMode.None : TiebreakMode.ExtraTimeThenPenalties,
            };
            // after the lineups: the emergency release may change who is in the user's one
            input.HomePlan = PlanFor(fixture, fixture.Home);
            input.AwayPlan = PlanFor(fixture, fixture.Away);
            return new FriendlyMatch(Data, input, State.Seed, userSide);
        }

        private Posture? KickOff(Fixture fixture, bool home) =>
            Data.Plan == null ? (Posture?)null
            : KickOffPosture(home ? fixture.Home : fixture.Away, home ? fixture.Away : fixture.Home, home);
    }
}
