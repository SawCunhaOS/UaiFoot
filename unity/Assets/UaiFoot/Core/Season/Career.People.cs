// The people of the season: condition, injuries, cards, morale, cohesion, lineups and the two confidence bars.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const int Eleven = 11;

        public PlayerState Player(int playerId) =>
            FindPlayer(playerId) ?? throw new KeyNotFoundException("Not a player of the divisions: " + playerId);

        public bool IsAvailable(int playerId) => IsAvailable(Player(playerId));

        public IReadOnlyList<string> Formations => Content.Base.Tactics.Formations.ConvertAll(f => f.Id);

        /// <summary>11 cells, PlayerId -1, goalkeeper first.</summary>
        public IReadOnlyList<SlotChoice> Slots(string formation)
        {
            Formation found = FindFormation(formation) ?? throw new ArgumentException("Unknown formation: " + formation);
            var slots = new SlotChoice[found.Cells.Length + 1];
            slots[0] = new SlotChoice { PlayerId = -1, Row = -1, Col = -1 };
            for (int i = 0; i < found.Cells.Length; i++)
            {
                slots[i + 1] = new SlotChoice { PlayerId = -1, Row = found.Cells[i].Row, Col = found.Cells[i].Col };
            }
            return slots;
        }

        public Position SlotPosition(int row, int col) =>
            Data.Tactics.PositionAt(row < 0 ? (Cell?)null : new Cell(col, row))
            ?? throw new ArgumentOutOfRangeException(nameof(row), "Off the grid.");

        /// <summary>0..100, without condition.</summary>
        public int StrengthAt(int playerId, Position position) =>
            Math.Min(100, (Positions.Strength(Data.GetPlayer(playerId), position, Data.PlayerRules) + 50) / 100);

        public LineupChoice AutoLineup(string formation, Posture posture)
        {
            if (LevelOf(State.ClubId) == 0)
            {
                throw new InvalidOperationException("No club.");
            }
            return KeepApproach(BuildLineup(State.ClubId, formation, posture));
        }

        /// <summary>The assistant picks the players, not how they play.</summary>
        private LineupChoice KeepApproach(LineupChoice choice)
        {
            choice.Approach = State.Lineup?.Approach ?? Approach.ShortPassing;
            return choice;
        }

        public LineupCheck CheckLineup(LineupChoice choice)
        {
            var problems = new List<string>();
            var culprits = new List<int>();
            void Problem(string text, int player = -1)
            {
                problems.Add(text);
                if (player >= 0 && !culprits.Contains(player))
                {
                    culprits.Add(player);
                }
            }
            LineupCheck Result() => new LineupCheck { Ok = problems.Count == 0, Problems = problems, PlayerIds = culprits };

            if (choice?.Starters == null || choice.Bench == null)
            {
                Problem("Escalação vazia.");
                return Result();
            }
            if (LevelOf(State.ClubId) == 0)
            {
                Problem("Você está sem clube.");
                return Result();
            }
            if (choice.Starters.Length != Eleven)
            {
                Problem("São precisos 11 titulares.");
            }
            Formation formation = FindFormation(choice.Formation);
            if (formation == null)
            {
                Problem("Formação desconhecida.");
            }
            else
            {
                int keepers = 0;
                var cells = new HashSet<Cell>();
                bool shape = true;
                foreach (SlotChoice s in choice.Starters)
                {
                    if (s.Row == -1 && s.Col == -1)
                    {
                        keepers++;
                    }
                    else
                    {
                        var cell = new Cell(s.Col, s.Row);
                        shape &= Array.IndexOf(formation.Cells, cell) >= 0 && cells.Add(cell);
                    }
                }
                if (keepers != 1)
                {
                    Problem("É preciso exatamente um goleiro.");
                }
                if (!shape)
                {
                    Problem($"As posições não são as do {formation.Id}.");
                }
            }
            if (choice.Bench.Length > Tuning.BenchSize)
            {
                Problem($"O banco leva no máximo {Tuning.BenchSize}.");
            }

            var ids = new List<int>();
            foreach (SlotChoice s in choice.Starters)
            {
                ids.Add(s.PlayerId);
            }
            ids.AddRange(choice.Bench);
            var seen = new HashSet<int>();
            IReadOnlyList<int> squad = Squad(State.ClubId);
            foreach (int id in ids)
            {
                if (!Data.TryPlayer(id, out Player p))
                {
                    Problem("Há uma vaga sem jogador.");
                }
                else if (!seen.Add(id))
                {
                    Problem($"{p.Name} aparece mais de uma vez.", id);
                }
                else if (!Contains(squad, id))
                {
                    Problem($"{p.Name} não é do seu elenco.", id);
                }
                else if (Player(id).Suspended > 0)
                {
                    Problem($"{p.Name} está suspenso.", id);
                }
                else if (Player(id).InjuredUntil > State.Date)
                {
                    Problem($"{p.Name} está machucado.", id);
                }
            }
            return Result();
        }

        /// <summary>Stores only when Ok.</summary>
        public LineupCheck SetLineup(LineupChoice choice)
        {
            LineupCheck check = CheckLineup(choice);
            if (check.Ok)
            {
                // a copy: what the screen changes later is not in the state
                State.Lineup = new LineupChoice
                {
                    Formation = choice.Formation,
                    Posture = choice.Posture,
                    Starters = (SlotChoice[])choice.Starters.Clone(),
                    Bench = (int[])choice.Bench.Clone(),
                    Approach = choice.Approach,
                };
                // the goalkeeper comes first
                Array.Sort(State.Lineup.Starters, (a, b) => a.Row != b.Row ? a.Row.CompareTo(b.Row) : a.Col.CompareTo(b.Col));
            }
            return check;
        }

        /// <summary>
        /// The state of the clubs now in the divisions and of their players, by id: who was already there stays as he
        /// was, who arrives starts fresh.
        /// </summary>
        private void EnrolClubs()
        {
            var clubIds = new List<int>();
            foreach (DivisionState division in State.Divisions)
            {
                clubIds.AddRange(division.ClubIds);
            }
            clubIds.Sort();
            var clubs = new ClubState[clubIds.Count];
            var players = new SortedDictionary<int, PlayerState>();
            // who stays: the free agents and who plays for a club that was and still is in the divisions
            foreach (PlayerState p in State.Players ?? Array.Empty<PlayerState>()) // by id
            {
                if (p.ClubId < 0 || clubIds.Contains(p.ClubId))
                {
                    players.Add(p.Id, p);
                }
                else if (!Contains(Content.Squad(p.ClubId), p.Id))
                {
                    p.ClubId = p.OwnerId = -1;
                    p.Wage = 0;
                    players.Add(p.Id, p);
                }
            }
            var arrivals = new List<int>();
            for (int i = 0; i < clubs.Length; i++)
            {
                int id = clubIds[i];
                clubs[i] = State.Clubs == null ? null : Array.Find(State.Clubs, c => c.Id == id);
                if (clubs[i] == null)
                {
                    clubs[i] = new ClubState { Id = id, Cohesion = Tuning.CohesionStart, LastEleven = Array.Empty<int>() };
                    arrivals.Add(id);
                }
            }
            // who comes up brings the squad of the data, less who already plays elsewhere
            foreach (int club in arrivals)
            {
                foreach (int id in Content.Squad(club))
                {
                    if (!players.ContainsKey(id))
                    {
                        players.Add(id, new PlayerState { Id = id, ClubId = club, OwnerId = club });
                    }
                }
            }
            State.Clubs = clubs;
            State.Players = new PlayerState[players.Count];
            players.Values.CopyTo(State.Players, 0);
            ForgetSquads();
        }

        /// <summary>Start and StartNextSeason: condition, morale, cards, cohesion, first lineup, goal.</summary>
        internal void ResetPeople(bool newCareer)
        {
            foreach (PlayerState p in State.Players)
            {
                p.Condition = Tuning.StartCondition;
                p.Morale = Tuning.MoraleStart;
                // injuries go on into the next season
                p.InjuredUntil = p.InjuredUntil > State.Date ? p.InjuredUntil : 0;
                p.Suspended = p.Yellows = p.Streak = p.LastPlayed = 0;
                p.UncountedApps = p.UncountedGoals = p.Apps = p.Goals = p.CupGoals = p.Assists = p.RatingSum = p.RatingCount = p.UnusedInRow = 0;
                p.LastGoals = p.LastRating = 0;
                p.OnLeave = p.OnLeave && p.InjuredUntil != 0;
            }
            foreach (ClubState club in State.Clubs)
            {
                club.Cohesion = Tuning.CohesionStart;
                club.LastEleven = Array.Empty<int>();
            }
            State.Pressure = BoardPressure.None;
            State.PressurePoints = State.PressureGames = State.ResultStreak = 0;
            State.Goal = Confidence.Goal(Tuning, StrengthRank(State.Divisions, State.ClubId));
            if (newCareer)
            {
                int level = LevelOf(State.ClubId);
                State.Reputation = level == 1 ? Tuning.ReputationA : level == 2 ? Tuning.ReputationB : Tuning.ReputationC;
                State.Board = Tuning.BoardStart;
                State.Crowd = Tuning.CrowdStart;
                State.GamesInCharge = 0;
            }
            State.Lineup = DefaultChoice();
        }

        /// <summary>Condition, return from injury, Monday morale, then the day of training.</summary>
        internal void RecoverDay()
        {
            bool monday = Schedule.DayOfWeek(State.Date) == DayOfWeek.Monday;
            IReadOnlyList<int> mine = LevelOf(State.ClubId) == 0 ? Array.Empty<int>() : Squad(State.ClubId);
            int myTarget = mine.Count == 0 ? Tuning.MoraleTarget : MoraleTargetFor(State.ClubId);
            foreach (PlayerState p in State.Players)
            {
                bool user = Contains(mine, p.Id);
                // the condition of who got hurt was set then; who was only on leave recovers and keeps what it gave
                bool hurt = p.InjuredUntil != 0 && !p.OnLeave;
                if (p.InjuredUntil != 0 && p.InjuredUntil <= State.Date)
                {
                    p.InjuredUntil = 0;
                    p.OnLeave = false;
                    if (hurt && user)
                    {
                        PostNotice("volta", p.Id);
                    }
                }
                // who plays today gets nothing back
                if (!PlaysToday(p.ClubId) && !hurt)
                {
                    int gain = Tuning.RecoveryBase + Stamina(p.Id) / Tuning.RecoveryStaminaDivisor;
                    if (Age(p.Id) >= Tuning.VeteranAge)
                    {
                        gain -= Tuning.VeteranRecoveryPenalty;
                    }
                    p.Condition = Math.Min(100, p.Condition + gain);
                }
                if (monday)
                {
                    // rounded away from zero, so that it does get back to the usual
                    int gap = (user ? myTarget : Tuning.MoraleTarget) - p.Morale;
                    p.Morale = Morale(p.Morale + (gap + Math.Sign(gap) * (Tuning.MoraleDivisor - 1)) / Tuning.MoraleDivisor);
                }
            }
            if (monday)
            {
                RustWeek();
            }
            if (!PlaysToday(State.ClubId))
            {
                TrainDay();
            }
        }

        /// <summary>Both sides: condition, injuries, cards, morale, cohesion, season numbers; the report gets only the user's players.</summary>
        internal void ApplyMatch(Fixture fixture, FriendlyMatch match, RoundReport report)
        {
            var ratings = new SortedDictionary<int, int>();
            foreach (PlayerRating r in match.Ratings())
            {
                ratings[r.PlayerId] = r.HalfStars;
            }
            for (int side = 0; side < 2; side++)
            {
                ApplyClub(fixture, match, side, ratings, report);
            }
        }

        private void ApplyClub(Fixture fixture, FriendlyMatch match, int side, SortedDictionary<int, int> ratings, RoundReport report)
        {
            int clubId = side == 0 ? fixture.Home : fixture.Away;
            int goalDiff = side == 0 ? match.Score(0) - match.Score(1) : match.Score(1) - match.Score(0);
            int result = goalDiff > 0 ? Tuning.MoraleWin : goalDiff == 0 ? Tuning.MoraleDraw : Tuning.MoraleLoss;
            if (-goalDiff >= Tuning.BigLossGoals)
            {
                result += Tuning.MoraleBigLoss;
            }
            // who is outside the divisions has no file: nothing of theirs is kept
            if (LevelOf(clubId) == 0)
            {
                return;
            }
            bool mine = clubId == State.ClubId;
            var eleven = new List<int>();
            // ascending ids
            foreach (int id in Squad(clubId))
            {
                PlayerState p = Player(id);
                match.Live.State.Performances.TryGetValue(id, out Performance perf);
                // who came on in the last instant has no minute yet, and still played
                bool played = perf != null;
                bool available = p.Suspended == 0 && p.InjuredUntil <= fixture.Date;
                if (played)
                {
                    int streak = StreakToday(p);
                    p.Condition = Math.Max(0, p.Condition - Data.ConditionDrop(perf.Minutes, Stamina(id)));
                    p.Streak = streak + 1;
                    p.LastPlayed = fixture.Date;
                }
                // an old ban is served before a new one is created
                if (p.Suspended > 0)
                {
                    p.Suspended--;
                }
                if (perf != null)
                {
                    ApplyInjury(fixture, p, perf, mine, report);
                    ApplyCards(p, perf, mine, report, fixture.Cup == Cup.None || Rules.CountYellows);
                }

                int morale = p.Morale + TraitMorale(id, result, MoraleCause.Result);
                if (perf != null && perf.Starter)
                {
                    eleven.Add(id);
                    morale += TraitMorale(id, Tuning.MoraleStarter, MoraleCause.Bench);
                }
                else if (!played && available)
                {
                    morale += TraitMorale(id, Tuning.MoraleUnused, MoraleCause.Bench);
                }
                if (perf != null && perf.Goals > 0)
                {
                    morale += TraitMorale(id, Tuning.MoraleGoal, MoraleCause.Goal);
                }
                p.Morale = Morale(morale);

                p.UnusedInRow = !played && available ? p.UnusedInRow + 1 : 0;
                if (played)
                {
                    p.Apps++;
                    if (mine)
                    {
                        RememberDebut(p);
                    }
                    if (fixture.Cup == Cup.None)
                    {
                        p.Goals += perf.Goals;
                    }
                    else
                    {
                        p.CupGoals += perf.Goals;
                    }
                    p.Assists += perf.Assists;
                }
                // of the club's last match: zero for who sat it out
                p.LastGoals = perf?.Goals ?? 0;
                ratings.TryGetValue(id, out int halfStars);
                p.LastRating = halfStars;
                if (halfStars > 0)
                {
                    p.RatingSum += halfStars;
                    p.RatingCount++;
                }
            }
            ApplyCohesion(Array.Find(State.Clubs, c => c.Id == clubId), eleven.ToArray());
        }

        private void ApplyInjury(Fixture fixture, PlayerState p, Performance perf, bool mine, RoundReport report)
        {
            // the days already come scaled by the match
            if (perf.InjuryDays <= 0)
            {
                return;
            }
            p.InjuredUntil = Math.Max(p.InjuredUntil, fixture.Date + perf.InjuryDays);
            p.OnLeave = false;
            p.Condition = Tuning.ReturnCondition;
            if (mine)
            {
                ((List<int>)report.NewlyInjured).Add(p.Id);
                if (perf.InjuryDays >= Tuning.InjuryNoticeDays)
                {
                    PostNotice("lesao", p.Id, perf.InjuryDays);
                }
            }
        }

        private void ApplyCards(PlayerState p, Performance perf, bool mine, RoundReport report, bool countYellows)
        {
            int ban = perf.SentOff ? Tuning.RedBan : 0;
            // the two yellows that send off do not count towards the accumulation
            int yellows = !countYellows || (perf.SentOff && perf.Yellows >= 2) ? 0 : perf.Yellows;
            p.Yellows += yellows;
            if (p.Yellows >= Tuning.YellowsToSuspend)
            {
                p.Yellows = 0;
                ban++;
            }
            if (ban == 0)
            {
                return;
            }
            p.Suspended += ban;
            if (mine)
            {
                ((List<int>)report.NewlySuspended).Add(p.Id);
                PostNotice("suspenso", p.Id);
            }
        }

        private void ApplyCohesion(ClubState club, int[] eleven)
        {
            if (club.LastEleven.Length > 0)
            {
                int repeated = 0;
                foreach (int id in eleven)
                {
                    repeated += Array.IndexOf(club.LastEleven, id) >= 0 ? 1 : 0;
                }
                int delta = repeated >= 9 ? Tuning.CohesionKeep9
                    : repeated >= 7 ? Tuning.CohesionKeep7
                    : repeated >= 5 ? Tuning.CohesionKeep5
                    : Tuning.CohesionKeepFew;
                club.Cohesion = Math.Max(Tuning.CohesionMin, Math.Min(Tuning.CohesionMax, club.Cohesion + delta));
            }
            club.LastEleven = eleven;
        }

        /// <summary>Both bars, streak, alert, ultimatum.</summary>
        internal void ApplyConfidence(Fixture userFixture)
        {
            bool home = userFixture.Home == State.ClubId;
            int goalsFor = home ? userFixture.HomeGoals : userFixture.AwayGoals;
            int goalsAgainst = home ? userFixture.AwayGoals : userFixture.HomeGoals;
            int other = home ? userFixture.Away : userFixture.Home;
            int favour = Confidence.Favour(Tuning, Strength(State.ClubId), Strength(other), home);
            bool derby = Content.IsDerby(State.ClubId, other);
            State.ResultStreak = Confidence.Streak(State.ResultStreak, goalsFor, goalsAgainst);
            State.Board = Bar(State.Board
                + Confidence.Board(Tuning, favour, goalsFor, goalsAgainst, State.ResultStreak, derby, State.ClubId));
            State.Crowd = Bar(State.Crowd + Confidence.Crowd(Tuning, favour, goalsFor, goalsAgainst, State.ResultStreak, derby));
            State.GamesInCharge++;

            if (State.Pressure == BoardPressure.Ultimatum)
            {
                State.PressurePoints -= goalsFor > goalsAgainst ? 3 : goalsFor == goalsAgainst ? 1 : 0;
                State.PressureGames--;
                if (State.PressurePoints <= 0)
                {
                    State.Pressure = BoardPressure.None;
                    State.PressurePoints = State.PressureGames = 0;
                    State.Board = Math.Max(State.Board, Tuning.UltimatumRecovery);
                    PostNotice("ultimato-ok");
                }
            }
            else if (State.Board < Tuning.UltimatumBoard && State.GamesInCharge >= Tuning.UltimatumMinGames)
            {
                State.Pressure = BoardPressure.Ultimatum;
                State.PressurePoints = Tuning.UltimatumPoints;
                State.PressureGames = Tuning.UltimatumGames;
                PostNotice("ultimato");
            }
            else if (State.Board < Tuning.AlertBoard)
            {
                if (State.Pressure != BoardPressure.Alert)
                {
                    State.Pressure = BoardPressure.Alert;
                    PostNotice("alerta");
                }
            }
            else
            {
                State.Pressure = BoardPressure.None;
            }
        }

        internal void SundayProtest()
        {
            if (LevelOf(State.ClubId) != 0 && State.Crowd < Tuning.ProtestCrowd)
            {
                State.Board = Bar(State.Board - Tuning.ProtestBoard);
                PostNotice("protesto");
            }
        }

        /// <summary>The ultimatum failed.</summary>
        internal bool MustSack =>
            State.Pressure == BoardPressure.Ultimatum && State.PressureGames <= 0 && State.PressurePoints > 0;

        /// <summary>The user's choice, or AutoLineup for the others; applies the emergency release.</summary>
        internal Lineup EngineLineup(int clubId, Posture? kickOff = null)
        {
            ReleaseEmergency(clubId);
            LineupChoice choice = State.Lineup;
            if (LevelOf(clubId) == 0)
            {
                choice = OutsideChoice(clubId);
                kickOff = kickOff ?? Data.GetClub(clubId).DefaultLineup.Posture;
                choice.Posture = kickOff.Value;
            }
            else if (clubId != State.ClubId)
            {
                Lineup usual = Data.GetClub(clubId).DefaultLineup;
                choice = BuildLineup(clubId, usual.Formation, kickOff ?? usual.Posture);
            }
            var tactic = new Tactic { Formation = choice.Formation, Posture = choice.Posture };
            var starters = new List<Starter>(choice.Starters.Length);
            int leadership = -1;
            foreach (SlotChoice s in choice.Starters)
            {
                starters.Add(new Starter(s.PlayerId, SlotPosition(s.Row, s.Col), s.Row, s.Col));
                tactic.Slots.Add(new TacticSlot { Player = s.PlayerId, Cell = s.Row < 0 ? (Cell?)null : new Cell(s.Col, s.Row) });
                // the captain leads the most; takers stay automatic
                int own = Data.GetPlayer(s.PlayerId).Attributes[(int)Attr.Lideranca];
                if (own > leadership || (own == leadership && s.PlayerId < tactic.Captain))
                {
                    leadership = own;
                    tactic.Captain = s.PlayerId;
                }
            }
            return new Lineup
            {
                ClubId = clubId,
                Formation = choice.Formation,
                Posture = choice.Posture,
                Starters = starters,
                Bench = (int[])choice.Bench.Clone(),
                Tactic = tactic,
            };
        }

        private const int OutsideSquad = 18;

        // The usual eleven of the data. A club of the reserve may have lost players to the divisions: then it picks
        // among who is left, and borrows from the rest of the reserve if that is not enough.
        private LineupChoice OutsideChoice(int clubId)
        {
            Lineup usual = Data.GetClub(clubId).DefaultLineup;
            bool whole = true;
            foreach (Starter s in usual.Starters)
            {
                whole &= FindPlayer(s.PlayerId) == null;
            }
            var ids = new List<int>();
            if (whole)
            {
                foreach (Starter s in usual.Starters)
                {
                    ids.Add(s.PlayerId);
                }
                ids.AddRange(usual.Bench);
            }
            else
            {
                AddFree(ids, clubId);
                for (int i = 0; i < State.Pool.Length && (ids.Count < OutsideSquad || Keepers(ids) < 2); i++)
                {
                    AddFree(ids, State.Pool[i]);
                }
            }
            // as the data has them: the copy may remember a time in the divisions
            foreach (int id in ids)
            {
                if (FindPlayer(id) == null)
                {
                    Player copy = Data.GetPlayer(id), origin = Content.Base.GetPlayer(id);
                    copy.Condition = origin.Condition;
                    copy.Morale = origin.Morale;
                    copy.Streak = origin.Streak;
                    copy.Attributes = ForeignAttributes(clubId, origin.Attributes);
                    copy.Strength = origin.Strength;
                    copy.Name = origin.Name;
                }
            }
            if (!whole)
            {
                var players = new List<Player>();
                foreach (int id in ids)
                {
                    players.Add(Data.GetPlayer(id));
                }
                return LineupBuilder.Build(Data, FindFormation(usual.Formation) ?? Data.Tactics.Formations[0], usual.Posture,
                    players, _ => 100, Tuning.BenchSize);
            }
            var slots = new SlotChoice[usual.Starters.Count];
            for (int i = 0; i < slots.Length; i++)
            {
                Starter s = usual.Starters[i];
                slots[i] = new SlotChoice { PlayerId = s.PlayerId, Row = s.Row, Col = s.Col };
            }
            var bench = new List<int>(usual.Bench);
            return new LineupChoice
            {
                Formation = usual.Formation, Posture = usual.Posture, Starters = slots, Bench = bench.ToArray(),
            };
        }

        private void AddFree(List<int> ids, int clubId)
        {
            foreach (int id in Content.Squad(clubId))
            {
                if (FindPlayer(id) == null && !ids.Contains(id))
                {
                    ids.Add(id);
                }
            }
        }

        /// <summary>
        /// With fewer than the minimum available, or no goalkeeper, the doctor lets the injured closest to return
        /// play, in bad shape. Never a suspended one.
        /// </summary>
        private void ReleaseEmergency(int clubId)
        {
            if (LevelOf(clubId) == 0)
            {
                return;
            }
            int available = 0;
            bool keeper = false;
            var injured = new List<PlayerState>();
            foreach (int id in Squad(clubId))
            {
                PlayerState p = Player(id);
                if (IsAvailable(p))
                {
                    available++;
                    keeper |= Positions.IsGoalkeeper(Data.GetPlayer(id));
                }
                else if (p.Suspended == 0)
                {
                    injured.Add(p);
                }
            }
            injured.Sort((a, b) => a.InjuredUntil != b.InjuredUntil ? a.InjuredUntil.CompareTo(b.InjuredUntil) : a.Id.CompareTo(b.Id));
            void Release(PlayerState p)
            {
                injured.Remove(p);
                p.InjuredUntil = 0;
                // who was only on leave comes back as he is
                p.Condition = p.OnLeave ? p.Condition : Tuning.EmergencyCondition;
                p.OnLeave = false;
                // the copy may already be written for today
                Data.GetPlayer(p.Id).Condition = p.Condition;
                available++;
                if (clubId == State.ClubId)
                {
                    PostNotice("emergencia", p.Id);
                }
            }
            if (!keeper)
            {
                PlayerState back = injured.Find(p => Positions.IsGoalkeeper(Data.GetPlayer(p.Id)));
                if (back != null)
                {
                    Release(back);
                }
            }
            while (available < Tuning.MinAvailable && injured.Count > 0)
            {
                Release(injured[0]);
            }
        }

        private LineupChoice BuildLineup(int clubId, string formation, Posture posture)
        {
            Formation found = FindFormation(formation) ?? throw new ArgumentException("Unknown formation: " + formation);
            var available = new List<Player>();
            foreach (int id in Squad(clubId))
            {
                if (IsAvailable(Player(id)))
                {
                    available.Add(Data.GetPlayer(id));
                }
            }
            return LineupBuilder.Build(Data, found, posture, available, id => Player(id).Condition, Tuning.BenchSize);
        }

        /// <summary>The assistant's lineup in the club's usual formation.</summary>
        private LineupChoice DefaultChoice()
        {
            Lineup usual = Data.GetClub(State.ClubId).DefaultLineup;
            return KeepApproach(BuildLineup(State.ClubId, usual.Formation, usual.Posture));
        }

        private Formation FindFormation(string id) => Data.Tactics.Formations.Find(f => f.Id == id);

        /// <summary>Null when the player is not in the divisions.</summary>
        private PlayerState FindPlayer(int id)
        {
            PlayerState[] players = State.Players;
            int low = 0, high = players == null ? -1 : players.Length - 1;
            while (low <= high)
            {
                int middle = (low + high) / 2;
                if (players[middle].Id == id)
                {
                    return players[middle];
                }
                if (players[middle].Id < id)
                {
                    low = middle + 1;
                }
                else
                {
                    high = middle - 1;
                }
            }
            return null;
        }

        private bool IsAvailable(PlayerState p) => p.Suspended == 0 && p.InjuredUntil <= State.Date;

        /// <summary>Matches in a row, if the last one was few days ago.</summary>
        private int StreakToday(PlayerState p) =>
            p.LastPlayed != 0 && State.Date - p.LastPlayed <= Tuning.ShortRestDays ? p.Streak : 0;

        private int Stamina(int playerId) => Data.GetPlayer(playerId).Attributes[(int)Attr.Resistencia];

        private int Morale(int value) => Math.Max(Tuning.MoraleMin, Math.Min(Tuning.MoraleMax, value));

        private static int Bar(int value) => Math.Max(0, Math.Min(100, value));

        private static bool Contains(IReadOnlyList<int> ids, int id)
        {
            for (int i = 0; i < ids.Count; i++)
            {
                if (ids[i] == id)
                {
                    return true;
                }
            }
            return false;
        }
    }
}
