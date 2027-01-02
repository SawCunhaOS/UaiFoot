// The match as the game sees it: a friendly between two clubs, step by step.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class FriendlyMatch
    {
        // SystemTag::Partida streams of the referee choice
        private const uint RefereeSeedStream = 1;
        private const uint RefereeStream = 2;
        /// <summary>Redmean distance from which two shirts do not clash.</summary>
        private const int KitClashDistance = 250;

        private readonly FriendlyData _data;
        private readonly LiveMatch _live;
        private readonly List<MatchEvent> _events = new List<MatchEvent>();
        private readonly int[] _goals = new int[2];
        private readonly Dictionary<int, Cell>[] _cells = { new Dictionary<int, Cell>(), new Dictionary<int, Cell>() };
        private MatchClock _clock;

        /// <param name="userSide">0 home, 1 away, -1 nobody: the assistant decides for both.</param>
        /// <param name="knockout">A draw goes to extra time and penalties.</param>
        public FriendlyMatch(FriendlyData data, int homeClubId, int awayClubId, ulong seed, int userSide = -1, bool knockout = false)
            : this(data, Friendly(data, homeClubId, awayClubId, seed, knockout), seed, userSide)
        {
        }

        internal FriendlyMatch(FriendlyData data, MatchInput input, ulong seed, int userSide)
        {
            if (userSide < -1 || userSide > 1)
            {
                throw new ArgumentOutOfRangeException(nameof(userSide));
            }
            _data = data;
            _live = new LiveMatch(data, input, seed, userSide);
            Lineup[] lineups = { input.Home, input.Away };
            for (int side = 0; side < 2; side++)
            {
                foreach (Starter s in lineups[side].Starters)
                {
                    if (s.Row >= 0)
                    {
                        _cells[side][s.PlayerId] = new Cell(s.Col, s.Row);
                    }
                }
            }
        }

        private MatchState State => _live.State;

        /// <summary>The engine behind the facade, for the parity tests.</summary>
        internal LiveMatch Live => _live;

        private static MatchInput Friendly(FriendlyData data, int homeClubId, int awayClubId, ulong seed, bool knockout)
        {
            if (data == null)
            {
                throw new ArgumentNullException(nameof(data));
            }
            // the commands change the lineups: the club's default stays untouched
            Lineup Copy(int club)
            {
                Lineup l = data.GetClub(club).DefaultLineup;
                return new Lineup
                {
                    ClubId = l.ClubId,
                    Formation = l.Formation,
                    Posture = l.Posture,
                    Starters = l.Starters,
                    Bench = l.Bench,
                    Tactic = l.Tactic?.Clone(),
                };
            }

            Lineup home = Copy(homeClubId), away = Copy(awayClubId);
            return new MatchInput
            {
                HomePlan = FriendlyPlan(data, home),
                AwayPlan = FriendlyPlan(data, away),
                Match = data.NextMatchId,
                Days = data.Date,
                Type = MatchType.Amistoso,
                Home = home,
                Away = away,
                Chaos = data.Chaos,
                Limit = SubstitutionLimit.Oficial,
                Referee = ChooseReferee(data, seed, data.NextMatchId),
                Tiebreak = knockout ? TiebreakMode.ExtraTimeThenPenalties : TiebreakMode.None,
            };
        }

        /// <summary>The referee of a match with no competition (`escalar_arbitro`).</summary>
        internal static Referee ChooseReferee(FriendlyData data, ulong seed, int match)
        {
            if (data.Referees.Count == 0)
            {
                return null;
            }
            ulong derived = SeedTree.Stream(seed, SeedTree.MatchTag, RefereeSeedStream, data.Date, uint.MaxValue, null).NextU64();
            ChaCha8Rng rng = SeedTree.Stream(derived, SeedTree.MatchTag, RefereeStream, data.Date, (uint)match, null);
            return data.Referees[(int)rng.Below((uint)data.Referees.Count)];
        }

        public MatchPhase Phase => State.Phase;

        /// <summary>Who had the ball in the last step; -1 in a break, a shootout kick and before the first.</summary>
        public int PossessionSide => State.PossessionSide;

        /// <summary>The posture now, after the AI's and the user's changes.</summary>
        public Posture Posture(int side) => State.Teams[side].Tactic.Posture ?? Core.Posture.Equilibrada;

        /// <summary>The formation of the lineup; null for a team without tactic.</summary>
        public string Formation(int side) =>
            (side == 0 ? State.Input.Home : side == 1 ? State.Input.Away : throw new ArgumentOutOfRangeException(nameof(side))).Formation;

        public bool Finished => State.Phase == MatchPhase.Finished;

        /// <summary>The last minute played; 0+0 before the first step.</summary>
        public MatchClock Clock => _clock;

        public int Score(int side) => State.Teams[side].Goals;

        public bool HadExtraTime => State.WentToExtra;

        /// <summary>Null without shootout.</summary>
        public int[] ShootoutScore => State.Shootout == null ? null : (int[])State.Shootout.Score.Clone();

        /// <summary>
        /// Who is on the pitch now (not who waits outside), with a formation cell for drawing: who comes in takes the
        /// cell of who left.
        /// </summary>
        public IReadOnlyList<PitchPlayer> OnPitch(int side)
        {
            List<FieldPlayer> players = State.Teams[side].Players;
            Dictionary<int, Cell> cells = _cells[side];
            var result = new PitchPlayer[players.Count];
            var taken = new HashSet<Cell>();
            var waiting = new List<int>();
            for (int i = 0; i < players.Count; i++)
            {
                FieldPlayer j = players[i];
                if (j.Position == Position.Gol)
                {
                    result[i] = new PitchPlayer(j.Id, j.Position, -1, -1);
                }
                else if (cells.TryGetValue(j.Id, out Cell cell) && _data.Tactics.PositionAt(cell) == j.Position && taken.Add(cell))
                {
                    result[i] = new PitchPlayer(j.Id, j.Position, cell.Row, cell.Col);
                }
                else
                {
                    waiting.Add(i);
                }
            }
            foreach (int i in waiting)
            {
                FieldPlayer j = players[i];
                Cell cell = FreeCell(side, j.Position, taken);
                taken.Add(cell);
                cells[j.Id] = cell;
                result[i] = new PitchPlayer(j.Id, j.Position, cell.Row, cell.Col);
            }
            return result;
        }

        /// <summary>A free cell of the formation for the position, else of the grid, else any.</summary>
        private Cell FreeCell(int side, Position position, HashSet<Cell> taken)
        {
            Lineup lineup = side == 0 ? State.Input.Home : State.Input.Away;
            Formation formation = _data.Tactics.Formations.Find(f => f.Id == lineup.Formation);
            if (formation != null)
            {
                foreach (Cell c in formation.Cells)
                {
                    if (!taken.Contains(c) && _data.Tactics.PositionAt(c) == position)
                    {
                        return c;
                    }
                }
            }
            Cell? any = null;
            Position[][] grid = _data.Tactics.Grid;
            for (int row = 0; row < grid.Length; row++)
            {
                for (int col = 0; col < grid[row].Length; col++)
                {
                    var c = new Cell(col, row);
                    if (taken.Contains(c))
                    {
                        continue;
                    }
                    if (grid[row][col] == position)
                    {
                        return c;
                    }
                    any = any ?? c;
                }
            }
            return any ?? new Cell(0, 0);
        }

        public IReadOnlyList<int> Bench(int side) => State.Teams[side].Bench.ConvertAll(r => r.Id);

        public TeamStats Stats(int side)
        {
            int club = State.Teams[side].Club;
            int home = State.Possession[0], total = home + State.Possession[1];
            int homePercent = total == 0 ? 50 : (home * 100 + total / 2) / total;
            var stats = new TeamStats { PossessionPercent = side == 0 ? homePercent : 100 - homePercent };
            foreach (EngineEvent e in _live.Events)
            {
                bool mine = e.Club == club;
                switch (e.Kind)
                {
                    case MatchEventKind.Shot when mine:
                        stats.Shots++;
                        break;
                    case MatchEventKind.Goal when mine:
                    // the save carries the keeper's club: it is a shot on target of the other side
                    case MatchEventKind.DifficultSave when !mine:
                        stats.OnTarget++;
                        break;
                    case MatchEventKind.Corner when mine:
                        stats.Corners++;
                        break;
                    case MatchEventKind.Foul when mine:
                    case MatchEventKind.Advantage when mine:
                        stats.Fouls++;
                        break;
                    case MatchEventKind.Offside when mine:
                        stats.Offsides++;
                        break;
                    case MatchEventKind.YellowCard when mine:
                        stats.Yellows++;
                        break;
                    case MatchEventKind.RedCard when mine:
                        stats.Reds++;
                        break;
                }
            }
            return stats;
        }

        public int SubstitutionsUsed(int side) => State.Teams[side].Substitutions;

        /// <summary>The limit now: it grows in extra time.</summary>
        public int SubstitutionsLimit => State.MaxSubstitutions;

        /// <summary>
        /// The kit each side wears. The user (home without one) keeps the first; the other takes the first that does
        /// not clash, or the most different.
        /// </summary>
        public int KitIndex(int side)
        {
            if (side < 0 || side > 1)
            {
                throw new ArgumentOutOfRangeException(nameof(side));
            }
            int first = State.UserSide < 0 ? 0 : State.UserSide;
            if (side == first)
            {
                return 0;
            }
            string shirt = _data.GetClub(State.Teams[first].Club).Kits[0].Shirt;
            IReadOnlyList<Kit> kits = _data.GetClub(State.Teams[side].Club).Kits;
            int best = 0;
            long farthest = -1;
            for (int i = 0; i < kits.Count; i++)
            {
                long distance = ColorDistance(shirt, kits[i].Shirt);
                if (distance >= KitClashDistance * KitClashDistance)
                {
                    return i;
                }
                if (distance > farthest)
                {
                    farthest = distance;
                    best = i;
                }
            }
            return best;
        }

        /// <summary>The squared "redmean" distance of two "#rrggbb".</summary>
        private static long ColorDistance(string a, string b)
        {
            int x = Convert.ToInt32(a.TrimStart('#'), 16), y = Convert.ToInt32(b.TrimStart('#'), 16);
            long mean = ((x >> 16) + (y >> 16)) / 2;
            long red = (x >> 16) - (y >> 16), green = ((x >> 8) & 255) - ((y >> 8) & 255), blue = (x & 255) - (y & 255);
            return (((512 + mean) * red * red) >> 8) + 4 * green * green + (((767 - mean) * blue * blue) >> 8);
        }

        /// <summary>Plays the next minute, break or shootout kick and returns what happened in it.</summary>
        public IReadOnlyList<MatchEvent> Step()
        {
            if (Finished)
            {
                return Array.Empty<MatchEvent>();
            }
            MatchPhase phase = State.Phase;
            int minute = State.MinuteOfHalf + 1, length = State.HalfLength, before = State.MinutesBefore;
            int first = _live.Step();
            bool minutePlayed = phase == MatchPhase.FirstHalf || phase == MatchPhase.SecondHalf
                || phase == MatchPhase.ExtraFirstHalf || phase == MatchPhase.ExtraSecondHalf;
            // a walkover before the kick-off plays no minute
            if (minutePlayed && (State.Possession[0] + State.Possession[1] > 0))
            {
                _clock = new MatchClock(Math.Min(minute, length) + before, Math.Max(0, minute - length));
            }
            return Publish(first);
        }

        /// <summary>Everything that happened so far, in order.</summary>
        public IReadOnlyList<MatchEvent> Events => _events;

        public CommandResult Substitute(int playerOut, int playerIn) => Command(() => _live.Substitute(playerOut, playerIn));

        public CommandResult ChangePosture(Posture posture) => Command(() => _live.ChangePosture(posture));

        public CommandResult TeamTalk(TeamTalk talk) => Command(() => _live.Talk(talk));

        public IReadOnlyList<PlayerRating> Ratings() => State.Ratings();

        private CommandResult Command(Func<string> run)
        {
            int first = _live.Events.Count;
            string refusal = run();
            return new CommandResult(refusal == null, refusal, Publish(first));
        }

        private IReadOnlyList<MatchEvent> Publish(int first)
        {
            var added = new List<MatchEvent>(_live.Events.Count - first);
            for (int i = first; i < _live.Events.Count; i++)
            {
                EngineEvent e = _live.Events[i];
                int side = e.Club == State.Teams[0].Club ? 0 : 1;
                if (e.Kind == MatchEventKind.Goal)
                {
                    _goals[side]++;
                }
                else if (e.Kind == MatchEventKind.OwnGoal)
                {
                    _goals[1 - side]++;
                }
                else if (e.Kind == MatchEventKind.Walkover)
                {
                    _goals[0] = State.Teams[0].Goals;
                    _goals[1] = State.Teams[1].Goals;
                }
                if (e.Kind == MatchEventKind.Substitution && _cells[side].TryGetValue(e.Player, out Cell cell))
                {
                    _cells[side][e.Other] = cell;
                }
                bool shot = e.Kind == MatchEventKind.Shot || e.Kind == MatchEventKind.Goal || e.Kind == MatchEventKind.OwnGoal;
                bool timed = e.Minute >= 0;
                added.Add(new MatchEvent(e.Kind, timed ? e.Minute : _clock.Minute, timed ? e.Stoppage : _clock.Stoppage,
                    e.Club, e.Player, e.Other, e.Detail, _goals[0], _goals[1],
                    shot ? new ShotInfo((ShotOrigin)e.A, (ShotOutcome)e.B, e.C != 0) : default));
            }
            _events.AddRange(added);
            return added;
        }
    }
}
