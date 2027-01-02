// What stays of a career: the numbers of each spell at a club, the medals and the front pages kept (T011). Nothing here
// changes a match, except the small push of the presentation speech, which only the screens call.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const int MaxClippings = 60;
        private const int PageRows = 5;
        private const int PageScores = 4;
        private const int LateMinute = 85;
        private const int HeroSaves = 4;
        private const int ZoneStart = 16;

        private readonly List<Clipping> _newPages = new List<Clipping>();

        /// <summary>The job being done, or the one just left; null before the first match and the first speech.</summary>
        public Spell Spell => State.Spells.Count > 0 ? State.Spells[State.Spells.Count - 1] : null;

        /// <summary>The front pages printed since the last call, oldest first. Not saved: the kept ones are in Clippings.</summary>
        public IReadOnlyList<Clipping> TakePages()
        {
            Clipping[] pages = _newPages.ToArray();
            _newPages.Clear();
            return pages;
        }

        /// <summary>The pages worth keeping and worth showing to who only wants the big ones: all but an ordinary round.</summary>
        public static bool IsImportant(Clipping page)
        {
            if (page == null)
            {
                throw new ArgumentNullException(nameof(page));
            }
            switch (page.Front)
            {
                case Front.OwnGoalWon:
                case Front.OwnGoalLost:
                case Front.RedCard:
                case Front.Goalless:
                case Front.Win:
                case Front.TightWin:
                case Front.Draw:
                case Front.Loss:
                    return false;
                default:
                    return true;
            }
        }

        /// <summary>Answers the press on arrival, once, with the effects of that line, and prints the next day's paper.</summary>
        /// <param name="speech">Which of the three lines, kept to be quoted.</param>
        public DecisionResult GiveSpeech(int speech, int board, int crowd, int squad)
        {
            if (!State.PresentationDue || State.ClubId < 0)
            {
                throw new InvalidOperationException("No presentation to give.");
            }
            if (speech < 0 || speech > 2 || Math.Max(Math.Abs(board), Math.Max(Math.Abs(crowd), Math.Abs(squad))) > 5)
            {
                throw new ArgumentOutOfRangeException(nameof(speech), "A speech is one of three and only a small push.");
            }
            var result = new DecisionResult
            {
                Board = Move(ref State.Board, board, 0, 100),
                Crowd = Move(ref State.Crowd, crowd, 0, 100),
                Squad = MoveAll(new List<int>(Squad(State.ClubId)).ConvertAll(Player),
                    p => Move(ref p.Morale, squad, Tuning.MoraleMin, Tuning.MoraleMax)),
            };
            SyncData();
            State.PresentationDue = false;
            CurrentSpell();
            Clipping page = NewPage(PageKind.Presentation, Front.Presentation, State.ClubId);
            page.Speech = speech;
            // which talk it was: the press asked by the goal of that day
            page.Points = State.Goal;
            Print(page);
            return result;
        }

        /// <summary>The starter with most leadership, the lowest id on a tie; -1 with no lineup.</summary>
        public int CaptainId
        {
            get
            {
                int captain = -1, best = -1;
                foreach (SlotChoice slot in State.Lineup?.Starters ?? Array.Empty<SlotChoice>())
                {
                    int leads = Data.GetPlayer(slot.PlayerId).Attributes[(int)Attr.Lideranca];
                    if (leads > best || (leads == best && slot.PlayerId < captain))
                    {
                        captain = slot.PlayerId;
                        best = leads;
                    }
                }
                return captain;
            }
        }

        /// <summary>The sacking has been watched.</summary>
        public void SeeFarewell() => State.FarewellDue = false;

        /// <summary>After the user's match is applied and the board has reacted, before the season or the job ends.</summary>
        private void RecordMatch(Fixture f, FriendlyMatch match, int positionBefore)
        {
            Spell spell = CurrentSpell();
            bool home = f.Home == State.ClubId;
            int goalsFor = home ? f.HomeGoals : f.AwayGoals;
            int goalsAgainst = home ? f.AwayGoals : f.HomeGoals;
            int opponent = home ? f.Away : f.Home;
            bool won = goalsFor > goalsAgainst;

            spell.Games++;
            spell.Wins += won ? 1 : 0;
            spell.Draws += goalsFor == goalsAgainst ? 1 : 0;
            spell.Losses += goalsFor < goalsAgainst ? 1 : 0;
            spell.GoalsFor += goalsFor;
            spell.GoalsAgainst += goalsAgainst;
            spell.CleanSheets += goalsAgainst == 0 ? 1 : 0;
            spell.WinRun = won ? spell.WinRun + 1 : 0;
            spell.UnbeatenRun = goalsFor >= goalsAgainst ? spell.UnbeatenRun + 1 : 0;
            spell.BestWinRun = Math.Max(spell.BestWinRun, spell.WinRun);
            spell.BestUnbeaten = Math.Max(spell.BestUnbeaten, spell.UnbeatenRun);
            var mark = new MatchMark
            {
                Year = State.Year, OpponentId = opponent, GoalsFor = goalsFor, GoalsAgainst = goalsAgainst,
            };
            if (won && Beats(goalsFor - goalsAgainst, goalsFor, spell.BestWin))
            {
                spell.BestWin = mark;
            }
            if (goalsFor < goalsAgainst && Beats(goalsAgainst - goalsFor, goalsAgainst, spell.WorstLoss))
            {
                spell.WorstLoss = mark;
            }

            int hero = -1, heroGoals = 0;
            foreach (int id in Squad(State.ClubId))
            {
                PlayerState p = Player(id);
                if (p.LastGoals > heroGoals)
                {
                    hero = id;
                    heroGoals = p.LastGoals;
                }
                if (p.Goals + p.CupGoals > spell.ScorerGoals)
                {
                    spell.ScorerId = id;
                    spell.ScorerName = NameOf(id);
                    spell.ScorerGoals = p.Goals + p.CupGoals;
                    spell.ScorerYear = State.Year;
                }
            }

            MatchStory story = Tell(match, home);
            bool derby = Content.IsDerby(State.ClubId, opponent);
            bool late = goalsFor - goalsAgainst == 1 && story.LateScorer >= 0;

            Award(Medal.FirstWin, won);
            Award(Medal.Derby, won && derby);
            Award(Medal.BigWin, goalsFor - goalsAgainst >= 3);
            Award(Medal.Comeback, won && story.WasBehind);
            Award(Medal.LateWinner, late);
            Award(Medal.CleanSheets, CleanInARow(f) >= 3);
            Award(Medal.FiveWins, State.ResultStreak >= 5);
            Award(Medal.HatTrick, heroGoals >= 3);
            Award(Medal.Survivor, NoticedToday("ultimato-ok"));
            Award(Medal.Crowd, State.Crowd >= 90);
            Award(Medal.Settled, State.GamesInCharge >= 38);

            if (won && derby)
            {
                Remember(MemoryKind.DerbyWin, opponent, a: goalsFor, b: goalsAgainst);
            }
            if (Math.Abs(goalsFor - goalsAgainst) >= 3)
            {
                Remember(won ? MemoryKind.BigWin : MemoryKind.BigLoss, opponent, a: goalsFor, b: goalsAgainst);
            }

            // the end of the season and a sacking have fronts of their own, and so does a cup tie (RecordTie)
            if (f.Cup != Cup.None || MustSack || LeagueOver)
            {
                return;
            }
            int diff = goalsFor - goalsAgainst;
            int streak = State.ResultStreak, games = State.GamesInCharge, round = f.Round, position = UserPosition();
            Front front =
                NoticedToday("ultimato-ok") ? Front.UltimatumMet
                : NoticedToday("ultimato") ? Front.Ultimatum
                : games == 1 ? (diff > 0 ? Front.DebutWin : diff == 0 ? Front.DebutDraw : Front.DebutLoss)
                : derby ? (diff > 0 ? Front.DerbyWin : diff == 0 ? Front.DerbyDraw : Front.DerbyLoss)
                : round >= 5 && position == 1 && positionBefore > 1 ? Front.Leader
                : streak == 5 ? Front.WinStreak5
                : streak == -5 ? Front.LossStreak5
                : diff > 0 && heroGoals >= 3 ? Front.HatTrick
                : diff > 0 && story.WasBehind ? Front.Comeback
                : late ? Front.LateWinner
                : diff == 1 && story.OwnGoalFor ? Front.OwnGoalWon
                : diff == -1 && story.OwnGoalAgainst ? Front.OwnGoalLost
                : diff >= 0 && goalsAgainst <= 1 && story.KeeperSaves >= HeroSaves ? Front.KeeperHero
                : round >= 5 && positionBefore > ZoneStart && position <= ZoneStart ? Front.OutOfZone
                : round >= 5 && position == DivisionSize && positionBefore < DivisionSize ? Front.Bottom
                : streak == 3 ? Front.WinStreak3
                : streak == -3 ? Front.LossStreak3
                : diff >= 3 ? Front.BigWin
                : diff <= -3 ? Front.BigLoss
                : diff <= 0 && story.SentOff >= 0 ? Front.RedCard
                : goalsFor == 0 && goalsAgainst == 0 ? Front.Goalless
                : diff >= 2 ? Front.Win
                : diff == 1 ? Front.TightWin
                : diff == 0 ? Front.Draw
                : Front.Loss;

            Clipping page = NewPage(PageKind.Round, front, State.ClubId);
            page.Round = round;
            page.OpponentId = opponent;
            page.Home = home;
            page.GoalsFor = goalsFor;
            page.GoalsAgainst = goalsAgainst;
            page.Streak = streak;
            page.Derby = derby;
            page.PositionBefore = positionBefore;
            page.PlayerId = hero;
            page.PlayerGoals = heroGoals;
            if (front == Front.LateWinner)
            {
                page.PlayerId = story.LateScorer;
                page.Minute = story.LateMinute;
                page.Stoppage = story.LateStoppage;
            }
            else if (front == Front.KeeperHero)
            {
                page.PlayerId = story.Keeper;
            }
            else if (front == Front.RedCard)
            {
                page.PlayerId = story.SentOff;
            }
            page.Scores = OtherScores(f);
            Print(page);
        }

        private struct MatchStory
        {
            public bool WasBehind, OwnGoalFor, OwnGoalAgainst;
            public int SentOff, Keeper, KeeperSaves, LateScorer, LateMinute, LateStoppage;
        }

        /// <summary>What the events of the match say about the user's side.</summary>
        private MatchStory Tell(FriendlyMatch match, bool home)
        {
            var story = new MatchStory { SentOff = -1, Keeper = -1, LateScorer = -1 };
            var squad = new HashSet<int>(Squad(State.ClubId));
            var saves = new SortedDictionary<int, int>();
            foreach (MatchEvent e in match.Events)
            {
                bool mine = e.ClubId == State.ClubId;
                story.WasBehind |= home ? e.HomeScore < e.AwayScore : e.AwayScore < e.HomeScore;
                switch (e.Kind)
                {
                    case MatchEventKind.Goal:
                        bool late = mine && e.Minute >= LateMinute;
                        story.LateScorer = late ? e.PlayerId : -1;
                        story.LateMinute = late ? e.Minute : 0;
                        story.LateStoppage = late ? e.Stoppage : 0;
                        break;
                    case MatchEventKind.OwnGoal:
                        story.LateScorer = -1;
                        story.OwnGoalAgainst |= mine;
                        story.OwnGoalFor |= !mine;
                        break;
                    case MatchEventKind.RedCard when mine && squad.Contains(e.PlayerId) && story.SentOff < 0:
                        story.SentOff = e.PlayerId;
                        break;
                    case MatchEventKind.DifficultSave when mine:
                        saves.TryGetValue(e.PlayerId, out int made);
                        saves[e.PlayerId] = made + 1;
                        break;
                }
            }
            foreach (KeyValuePair<int, int> keeper in saves)
            {
                if (keeper.Value > story.KeeperSaves)
                {
                    story.Keeper = keeper.Key;
                    story.KeeperSaves = keeper.Value;
                }
            }
            return story;
        }

        private bool NoticedToday(string eventId) =>
            State.Inbox.Exists(i => i.EventId == eventId && i.Created == State.Date);

        /// <summary>The user's matches without a goal conceded, counting back from this one.</summary>
        private int CleanInARow(Fixture last)
        {
            int clean = 0;
            foreach (Fixture f in MyMatches())
            {
                if (f.Date <= last.Date)
                {
                    clean = (f.Home == State.ClubId ? f.AwayGoals : f.HomeGoals) == 0 ? clean + 1 : 0;
                }
            }
            return clean;
        }

        private void RecordSeason(SeasonRecord record)
        {
            if (record.Champion || record.Promoted || record.Relegated)
            {
                Remember(record.Champion ? MemoryKind.Title : record.Promoted ? MemoryKind.Promotion : MemoryKind.Relegation,
                    a: record.Level, b: record.Position);
            }
            bool sackedBefore = State.History.Exists(r => r != record && r.Sacked);
            Award(Medal.GoalMet, !record.Sacked && record.Position <= record.Goal);
            Award(Medal.FairPlay, SeasonReds(record) <= 2);
            Award(Medal.TopScorer, Array.IndexOf(new List<int>(Squad(record.ClubId)).ToArray(), record.ScorerId) >= 0);
            Award(Medal.CoachOfYear, !record.Sacked && record.CoachOfYear);
            Award(Medal.Promoted, record.Promoted);
            Award(Medal.Champion, record.Champion);
            Award(Medal.ComebackCoach, (record.Champion || record.Promoted) && sackedBefore);
            Award(Medal.TopChampion, record.Champion && record.Level == 1);
            if (!record.Sacked)
            {
                PrintSeason(PageKind.SeasonEnd,
                    record.Champion ? Front.Title : record.Promoted ? Front.Promotion
                    : record.Relegated ? Front.Relegation : Front.SeasonEnd, record);
            }
        }

        /// <summary>Red cards of the user's club in a whole season; more than any limit when it was not all theirs.</summary>
        private int SeasonReds(SeasonRecord record)
        {
            if (State.GamesInCharge < DivisionSize - 1)
            {
                return int.MaxValue;
            }
            int reds = 0;
            foreach (Fixture f in State.Divisions[record.Level - 1].Fixtures)
            {
                reds += f.Home == record.ClubId ? f.HomeReds : f.Away == record.ClubId ? f.AwayReds : 0;
            }
            return reds;
        }

        /// <summary>Closes the spell and prints the news of it; the screens show the farewell first.</summary>
        private void RecordSacking(SeasonRecord record)
        {
            CurrentSpell().Ended = true;
            Remember(MemoryKind.Sacking, a: record.Level, b: record.Position);
            State.FarewellDue = true;
            State.PresentationDue = false;
            PrintSeason(PageKind.Sacked, Front.Sacking, record);
        }

        private void PrintSeason(PageKind kind, Front front, SeasonRecord record)
        {
            Clipping page = NewPage(kind, front, record.ClubId);
            page.Position = record.Position;
            page.Points = record.Points;
            page.Level = record.Level;
            Print(page);
        }

        private Spell CurrentSpell()
        {
            Spell spell = Spell;
            if (spell == null || spell.Ended || spell.ClubId != State.ClubId)
            {
                if (spell != null)
                {
                    spell.Ended = true;
                }
                spell = new Spell { ClubId = State.ClubId, FromYear = State.Year };
                State.Spells.Add(spell);
            }
            spell.ToYear = State.Year;
            return spell;
        }

        private static bool Beats(int margin, int goals, MatchMark old)
        {
            if (old.OpponentId < 0)
            {
                return true;
            }
            int oldMargin = Math.Abs(old.GoalsFor - old.GoalsAgainst);
            return margin > oldMargin || (margin == oldMargin && goals > Math.Max(old.GoalsFor, old.GoalsAgainst));
        }

        private int Total(Func<Spell, int> of)
        {
            int sum = 0;
            foreach (Spell spell in State.Spells)
            {
                sum += of(spell);
            }
            return sum;
        }

        private void Award(Medal medal, bool earned)
        {
            if (earned && !State.Medals.Exists(m => m.Medal == medal))
            {
                State.Medals.Add(new MedalState { Medal = medal, Date = State.Date, ClubId = State.ClubId });
            }
        }

        /// <summary>A page of today with the top of the club's table.</summary>
        private Clipping NewPage(PageKind kind, Front front, int clubId)
        {
            var page = new Clipping
            {
                Kind = kind, Front = front, Variant = State.FrontUses[(int)front]++, Date = State.Date, Year = State.Year, ClubId = clubId, OpponentId = -1, PlayerId = -1,
                Table = Array.Empty<int>(), Scores = Array.Empty<int>(),
            };
            int level = LevelOf(clubId);
            if (level == 0)
            {
                return page;
            }
            page.Level = level;
            IReadOnlyList<TableRow> table = Table(level);
            int at = 0;
            for (int i = 0; i < table.Count; i++)
            {
                if (table[i].ClubId == clubId)
                {
                    at = i;
                }
            }
            page.Position = at + 1;
            int first = Math.Max(0, Math.Min(at - PageRows / 2, table.Count - PageRows));
            page.TableFrom = first + 1;
            var rows = new List<int>();
            for (int i = first; i < table.Count && i < first + PageRows; i++)
            {
                rows.Add(table[i].ClubId);
                rows.Add(table[i].Points);
            }
            page.Table = rows.ToArray();
            return page;
        }

        /// <summary>Home, away and goals of a few other matches of the round.</summary>
        private int[] OtherScores(Fixture own)
        {
            var scores = new List<int>();
            foreach (Fixture f in SameDay(own))
            {
                if (f != own && f.Played && scores.Count < PageScores * 4)
                {
                    scores.AddRange(new[] { f.Home, f.Away, f.HomeGoals, f.AwayGoals });
                }
            }
            return scores.ToArray();
        }

        private void Print(Clipping page)
        {
            // kept as text: the file may go to a youngster later
            page.PlayerName = page.PlayerName ?? (page.PlayerId < 0 ? null : NameOf(page.PlayerId));
            _newPages.Add(page);
            if (!IsImportant(page))
            {
                return;
            }
            State.Clippings.Add(page);
            if (State.Clippings.Count > MaxClippings)
            {
                State.Clippings.RemoveAt(0);
            }
        }
    }
}
