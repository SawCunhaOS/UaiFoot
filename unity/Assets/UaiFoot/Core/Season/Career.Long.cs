// The long career (docs/technical/career.md): the album of the year, the story, who the user meets again, the former
// players who coach and the end. Facts only: Game/Career/Tales puts them into words.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const int CoachDraw = 1;

        // who may coach from this turn of the year; filled and emptied inside StartNextSeason
        private readonly List<ExCoach> _coachCandidates = new List<ExCoach>();

        /// <summary>Empty unless Phase is SeasonOver; else 1 to 6 pages.</summary>
        public IReadOnlyList<RecapPage> Recap()
        {
            CareerRules rules = Content.CareerRules;
            if (rules == null || State.Phase != CareerPhase.SeasonOver || State.History.Count == 0)
            {
                return Array.Empty<RecapPage>();
            }
            // State.ClubId may be gone (sacked) or another one (offer taken): the year was of the record's club
            SeasonRecord record = State.History[State.History.Count - 1];
            var pages = new List<RecapPage>();
            var games = MatchesOf(record.ClubId);
            int since = 0;
            // arriving in the middle of the year, only what came after is the user's
            if (State.GamesInCharge > 0 && State.GamesInCharge < games.Count)
            {
                games.RemoveRange(0, games.Count - State.GamesInCharge);
                since = games[0].Date;
            }
            AddGame(pages, RecapKind.Win, games, record.ClubId, rules.RecapWinBy, 1);
            AddGame(pages, RecapKind.Worst, games, record.ClubId, 1, -1);

            PlayerState scorer = null;
            foreach (int id in Squad(record.ClubId))
            {
                PlayerState p = Player(id);
                if (p.Goals + p.CupGoals >= rules.RecapScorerGoals
                    && (scorer == null || p.Goals + p.CupGoals > scorer.Goals + scorer.CupGoals))
                {
                    scorer = p;
                }
            }
            if (scorer != null)
            {
                pages.Add(PlayerPage(RecapKind.Scorer, record.ClubId, scorer.Id));
            }

            Deal dearest = null;
            foreach (Deal deal in State.Deals)
            {
                if (deal.Kind == DealKind.Transfer && deal.Date >= since && (deal.From == record.ClubId || deal.To == record.ClubId)
                    && deal.Price > (dearest?.Price ?? 0))
                {
                    dearest = deal;
                }
            }
            if (dearest != null)
            {
                RecapPage page = PlayerPage(RecapKind.Deal, record.ClubId, dearest.PlayerId);
                page.Price = dearest.Price;
                page.Date = dearest.Date;
                page.OpponentId = dearest.From == record.ClubId ? dearest.To : dearest.From;
                pages.Add(page);
            }

            int newcomer = NewcomerOf(record.ClubId, rules);
            if (newcomer >= 0)
            {
                pages.Add(PlayerPage(RecapKind.Newcomer, record.ClubId, newcomer));
            }

            CupRecord cup = State.CupHistory.Find(c => c.Won && c.Year == record.Year && c.ClubId == record.ClubId);
            pages.Add(new RecapPage
            {
                Kind = record.Sacked ? RecapKind.BiaSacked
                    : record.Champion || cup != null ? RecapKind.BiaTitle
                    : record.Promoted ? RecapKind.BiaUp
                    : record.Relegated ? RecapKind.BiaDown
                    : record.Position <= record.Goal ? RecapKind.BiaGood
                    : RecapKind.BiaMissed,
                Year = record.Year, ClubId = record.ClubId, Level = record.Level, Position = record.Position,
                Cup = cup?.Cup ?? Cup.None,
            });
            return pages;
        }

        private List<Fixture> MatchesOf(int clubId)
        {
            var list = new List<Fixture>();
            void Take(Fixture[] fixtures)
            {
                foreach (Fixture f in fixtures)
                {
                    if (f.Played && (f.Home == clubId || f.Away == clubId))
                    {
                        list.Add(f);
                    }
                }
            }
            // after SeasonOver the divisions are still the ones of the year
            int level = LevelOf(clubId);
            if (level != 0)
            {
                Take(State.Divisions[level - 1].Fixtures);
            }
            foreach (CupState cup in State.Cups)
            {
                Take(cup.Ties);
            }
            list.Sort((a, b) => a.Date != b.Date ? a.Date.CompareTo(b.Date) : a.Id.CompareTo(b.Id));
            return list;
        }

        // sign 1 = the widest win, -1 = the widest defeat; then the most goals of the side that won
        private void AddGame(List<RecapPage> pages, RecapKind kind, List<Fixture> games, int clubId, int atLeast, int sign)
        {
            RecapPage best = null;
            int bestBy = 0, bestGoals = 0;
            foreach (Fixture f in games)
            {
                bool home = f.Home == clubId;
                int mine = home ? f.HomeGoals : f.AwayGoals, theirs = home ? f.AwayGoals : f.HomeGoals;
                int by = (mine - theirs) * sign, goals = Math.Max(mine, theirs);
                if (by >= atLeast && (by > bestBy || (by == bestBy && goals > bestGoals)))
                {
                    bestBy = by;
                    bestGoals = goals;
                    best = new RecapPage
                    {
                        Kind = kind, Year = State.Year, Date = f.Date, ClubId = clubId, OpponentId = home ? f.Away : f.Home,
                        GoalsFor = mine, GoalsAgainst = theirs, Cup = f.Cup,
                    };
                }
            }
            if (best != null)
            {
                pages.Add(best);
            }
        }

        private RecapPage PlayerPage(RecapKind kind, int clubId, int playerId)
        {
            PlayerState p = Player(playerId);
            return new RecapPage
            {
                Kind = kind, Year = State.Year, ClubId = clubId, Name = NameOf(playerId), Look = LookOf(playerId),
                Apps = p.Apps, Goals = p.Goals + p.CupGoals,
            };
        }

        /// <summary>The last debut of the year still at the club; else the youngest with enough games; -1 = nobody.</summary>
        private int NewcomerOf(int clubId, CareerRules rules)
        {
            var squad = Squad(clubId);
            for (int i = State.Memories.Count - 1; i >= 0; i--)
            {
                Memory m = State.Memories[i];
                if (m.Kind == MemoryKind.YouthDebut && m.Year == State.Year && m.ClubId == clubId)
                {
                    foreach (int id in squad)
                    {
                        if (id == m.PlayerId && NameOf(id) == m.PlayerName)
                        {
                            return id;
                        }
                    }
                }
            }
            int found = -1, age = int.MaxValue, apps = 0;
            foreach (int id in squad)
            {
                int games = Player(id).Apps, old = Age(id);
                if (games >= rules.RecapNewcomerGames && old <= rules.RecapNewcomerAge
                    && (old < age || (old == age && games > apps)))
                {
                    found = id;
                    age = old;
                    apps = games;
                }
            }
            return found;
        }

        /// <summary>First to Close; at any time.</summary>
        public IReadOnlyList<RecapPage> Story()
        {
            List<SeasonRecord> history = State.History;
            var pages = new List<RecapPage>();
            Spell opening = State.Spells.Count > 0 ? State.Spells[0] : null;
            int firstClub = opening?.ClubId ?? (history.Count > 0 ? history[0].ClubId : State.ClubId);
            int firstYear = opening?.FromYear ?? (history.Count > 0 ? history[0].Year : State.Year);
            SeasonRecord last = history.Count > 0 ? history[history.Count - 1] : null;
            int lastClub = last?.ClubId ?? firstClub, lastYear = last?.Year ?? State.Year;
            pages.Add(new RecapPage { Kind = RecapKind.First, Year = firstYear, ClubId = firstClub });

            var cups = State.CupHistory.FindAll(c => c.Won);
            int champion = history.FindAll(r => r.Champion).Count;
            // the continent, Serie A, the national cup, Serie B, Serie C, the state
            RecapPage best = null;
            int bestRank = int.MaxValue;
            void Title(int rank, RecapPage page)
            {
                if (rank < bestRank)
                {
                    bestRank = rank;
                    best = page;
                }
            }
            foreach (SeasonRecord r in history)
            {
                if (r.Champion)
                {
                    Title(r.Level == 1 ? 1 : r.Level + 1, League(RecapKind.Best, r));
                }
            }
            foreach (CupRecord c in cups)
            {
                Title(c.Cup == Cup.Continental ? 0 : c.Cup == Cup.National ? 2 : 5,
                    new RecapPage { Kind = RecapKind.Best, Year = c.Year, ClubId = c.ClubId, OpponentId = c.OpponentId, Cup = c.Cup });
            }
            SeasonRecord run = null, fall = null;
            foreach (SeasonRecord r in history)
            {
                if (!r.Sacked && (run == null || r.Level < run.Level || (r.Level == run.Level && r.Position < run.Position)))
                {
                    run = r;
                }
                // a relegation weighs more than a sacking; among equals, the one from highest up
                if ((r.Relegated || r.Sacked) && (fall == null || (r.Relegated && !fall.Relegated)
                    || (r.Relegated == fall.Relegated && r.Level < fall.Level)))
                {
                    fall = r;
                }
            }
            if (best != null)
            {
                pages.Add(best);
            }
            else if (run != null)
            {
                pages.Add(League(RecapKind.BestRun, run));
            }

            if (fall != null)
            {
                pages.Add(League(RecapKind.Fall, fall));
            }
            else
            {
                Spell worst = null;
                foreach (Spell s in State.Spells)
                {
                    if (s.WorstLoss.OpponentId >= 0 && (worst == null
                        || s.WorstLoss.GoalsAgainst - s.WorstLoss.GoalsFor > worst.WorstLoss.GoalsAgainst - worst.WorstLoss.GoalsFor))
                    {
                        worst = s;
                    }
                }
                if (worst != null)
                {
                    pages.Add(new RecapPage
                    {
                        Kind = RecapKind.FallGame, Year = worst.WorstLoss.Year, ClubId = worst.ClubId,
                        OpponentId = worst.WorstLoss.OpponentId, GoalsFor = worst.WorstLoss.GoalsFor,
                        GoalsAgainst = worst.WorstLoss.GoalsAgainst,
                    });
                }
            }

            RecapPage star = StarPage();
            if (star != null)
            {
                pages.Add(star);
            }
            if (last != null)
            {
                pages.Add(League(RecapKind.Last, last));
            }

            var years = new HashSet<int>();
            foreach (SeasonRecord r in history)
            {
                years.Add(r.Year);
            }
            var numbers = new RecapPage
            {
                Kind = RecapKind.Numbers, Year = lastYear, ClubId = lastClub, Seasons = years.Count,
                Titles = champion + cups.Count,
            };
            foreach (Spell s in State.Spells)
            {
                numbers.Games += s.Games;
                numbers.Wins += s.Wins;
            }
            pages.Add(numbers);
            pages.Add(new RecapPage { Kind = RecapKind.Close, Year = lastYear, ClubId = lastClub });
            return pages;
        }

        private static RecapPage League(RecapKind kind, SeasonRecord r) =>
            new RecapPage { Kind = kind, Year = r.Year, ClubId = r.ClubId, Level = r.Level, Position = r.Position };

        /// <summary>The player with the highest mark (docs/design/career.md, "Jogadores marcantes"); null = none.</summary>
        private RecapPage StarPage()
        {
            CareerRules rules = Content.CareerRules;
            if (rules == null)
            {
                return null;
            }
            RecapPage star = null;
            int best = 0;
            foreach (Legend first in State.Legends)
            {
                int apps = 0, goals = 0, most = 0, club = first.ClubId;
                foreach (Legend l in State.Legends)
                {
                    if (l.PlayerId == first.PlayerId && l.Generation == first.Generation)
                    {
                        apps += l.Apps;
                        goals += l.Goals;
                        if (l.Apps > most)
                        {
                            most = l.Apps;
                            club = l.ClubId;
                        }
                    }
                }
                bool kid = State.Memories.Exists(
                    m => m.Kind == MemoryKind.YouthDebut && m.PlayerId == first.PlayerId && m.PlayerName == first.Name);
                int mark = apps + goals * rules.LegendGoal + (kid ? rules.LegendKid : 0);
                if (apps >= rules.LegendMinGames && mark > best)
                {
                    best = mark;
                    star = new RecapPage
                    {
                        Kind = RecapKind.Star, Year = first.ToYear, ClubId = club, Name = first.Name, Look = first.Look,
                        Apps = apps, Goals = goals,
                    };
                }
            }
            return star;
        }

        /// <summary>Null = nothing to say.</summary>
        public Meeting MeetingFor(Fixture next)
        {
            // never in the first season
            if (Content.CareerRules == null || next == null || State.ClubId < 0
                || (next.Home != State.ClubId && next.Away != State.ClubId)
                || State.History.Count == 0 || State.History[0].Year >= State.Year)
            {
                return null;
            }
            int other = next.Home == State.ClubId ? next.Away : next.Home;
            Meeting Of(MeetingKind kind, int year, string name = null, int look = 0) =>
                new Meeting { Kind = kind, ClubId = other, Year = year, Name = name, Look = look };

            ExCoach coach = CoachOf(other);
            if (coach != null)
            {
                return Of(MeetingKind.Coach, coach.Since, coach.Name, coach.Look);
            }
            SeasonRecord sacked = State.History.FindLast(r => r.Sacked && r.ClubId == other);
            if (sacked != null)
            {
                return Of(MeetingKind.Sacked, sacked.Year);
            }
            // a Memory has no generation: the name tells the player from the youngster who took his file
            Memory sold = State.Memories.FindLast(
                m => m.Kind == MemoryKind.Sold && ClubOf(m.PlayerId) == other && NameOf(m.PlayerId) == m.PlayerName);
            if (sold != null)
            {
                return Of(MeetingKind.Sold, sold.Year, sold.PlayerName, LookOf(sold.PlayerId));
            }
            Spell home = State.Spells.Find(s => s.ClubId == other);
            if (home != null)
            {
                return Of(MeetingKind.Home, home.FromYear);
            }
            Memory giant = State.Memories.FindLast(m => m.Kind == MemoryKind.GiantKilled && m.OtherClubId == other);
            if (giant != null)
            {
                return Of(MeetingKind.Giant, giant.Year);
            }
            Memory beaten = State.Memories.FindLast(m => m.Kind == MemoryKind.BigLoss && m.OtherClubId == other);
            return beaten != null ? Of(MeetingKind.Beaten, beaten.Year) : null;
        }

        /// <summary>Null = nobody known.</summary>
        public ExCoach CoachOf(int clubId) =>
            Content.CareerRules == null || clubId == State.ClubId ? null : State.Coaches.Find(c => c.ClubId == clubId);

        public bool CanRetire =>
            State.History.Count > 0
            && (State.Phase == CareerPhase.SeasonOver || State.Phase == CareerPhase.Unemployed
                || (State.Phase == CareerPhase.Preseason && MyMatches().Count == 0));

        public void Retire()
        {
            if (!CanRetire)
            {
                throw new InvalidOperationException("The career cannot end now.");
            }
            if (Spell != null)
            {
                Spell.Ended = true;
            }
            // without a club the page is still about the last bench
            int clubId = State.ClubId >= 0 ? State.ClubId : State.History[State.History.Count - 1].ClubId;
            Print(NewPage(PageKind.Retirement, Front.Retirement, clubId));
            State.OfferClubIds = Array.Empty<int>();
            State.Phase = CareerPhase.Retired;
        }

        /// <summary>At the start of a retirement, while the file is still his.</summary>
        internal void NoteRetired(PlayerState p)
        {
            CareerRules rules = Content.CareerRules;
            if (rules == null)
            {
                return;
            }
            int apps = 0, goals = 0;
            foreach (Legend l in State.Legends)
            {
                if (l.PlayerId == p.Id && l.Generation == p.Generation)
                {
                    apps += l.Apps;
                    goals += l.Goals;
                }
            }
            if (apps >= rules.CoachMinGames)
            {
                _coachCandidates.Add(new ExCoach
                {
                    PlayerId = p.Id, Generation = p.Generation, Apps = apps, Goals = goals, Name = NameOf(p.Id),
                    Look = LookOf(p.Id),
                });
            }
        }

        /// <summary>In StartNextSeason, after the season is built.</summary>
        internal void AppointCoaches()
        {
            CareerRules rules = Content.CareerRules;
            if (rules == null)
            {
                return;
            }
            State.Coaches.RemoveAll(
                c => LevelOf(c.ClubId) == 0 || c.ClubId == State.ClubId || State.Year - c.Since >= rules.CoachYears);
            _coachCandidates.Sort((a, b) => a.Apps != b.Apps ? b.Apps.CompareTo(a.Apps) : a.PlayerId.CompareTo(b.PlayerId));
            int appointed = 0;
            foreach (ExCoach coach in _coachCandidates)
            {
                if (appointed >= rules.CoachPerYear || State.Coaches.Count >= rules.CoachMax)
                {
                    break;
                }
                ChaCha8Rng rng = SeedTree.Stream(State.Seed, LongTag, CoachDraw, State.Date, (uint)coach.PlayerId, null);
                if (rng.Below(100) >= rules.CoachPercent)
                {
                    continue;
                }
                var free = new List<int>();
                foreach (DivisionState division in State.Divisions)
                {
                    foreach (int id in division.ClubIds)
                    {
                        if (id != State.ClubId && !State.Coaches.Exists(c => c.ClubId == id))
                        {
                            free.Add(id);
                        }
                    }
                }
                coach.ClubId = free[(int)rng.Below((uint)free.Count)];
                coach.Since = State.Year;
                State.Coaches.Add(coach);
                appointed++;

                Clipping page = NewPage(PageKind.Opening, Front.ExPlayerCoach, State.ClubId);
                page.OpponentId = coach.ClubId;
                // the file is a youngster's by now: the name goes as text
                page.PlayerName = coach.Name;
                Print(page);
            }
            _coachCandidates.Clear();
        }
    }
}
