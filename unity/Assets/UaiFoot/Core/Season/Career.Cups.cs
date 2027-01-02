// The cups of the year (the continental one has most of its own in Career.Continental.cs): ties, phases, rewards and the days that go by without the user
// (docs/design/cups.md, docs/technical/cups.md).
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const int CupTag = 44;
        private const uint StateBracketDraw = 1;
        private const uint NationalDraw = 2;
        private const uint StateHostDraw = 3;
        private const int PoolInNational = 4;

        private CupRules Rules => Content.Cups;

        public IReadOnlyList<CupState> Cups => State.Cups;

        /// <summary>Null when it is not played this year.</summary>
        public CupState FindCup(Cup cup) => State.Cups.Find(c => c.Cup == cup);

        /// <summary>The user's club.</summary>
        public bool AliveIn(Cup cup)
        {
            CupState found = FindCup(cup);
            return found != null && Array.IndexOf(found.Alive, State.ClubId) >= 0;
        }

        public IReadOnlyList<Fixture> Ties(Cup cup, int phase)
        {
            CupState found = FindCup(cup);
            return found == null ? Array.Empty<Fixture>() : Array.FindAll(found.Ties, f => f.Round == phase);
        }

        public static string PhaseName(Cup cup, int phase)
        {
            if (cup == Cup.Continental)
            {
                return phase == ContinentalRules.Phases ? "Final" : phase == SemiPhase ? "Semifinal" : phase + "ª rodada";
            }
            int games = (cup == Cup.State ? 8 : 64) >> phase;
            return games == 1 ? "Final" : games == 2 ? "Semifinal" : games == 4 ? "Quartas de final"
                : games == 8 ? "Oitavas de final" : phase + "ª fase";
        }

        /// <summary>Divisions above the user's; negative is below. The reserve counts as one below the third.</summary>
        public int StepsAbove(int clubId) => Depth(State.ClubId) - Depth(clubId);

        private int Depth(int clubId)
        {
            // a club from abroad is as good as one of the first division
            if (IsForeign(clubId))
            {
                return 1;
            }
            int level = LevelOf(clubId);
            return level == 0 ? State.Divisions.Length + 1 : level;
        }

        /// <summary>The next one of the user's club, or else the last it played; null if it is out.</summary>
        public Fixture UserTie(Cup cup)
        {
            if (!AliveIn(cup))
            {
                return null;
            }
            // the groups are drawn with all their games: the next one comes first
            Fixture last = null;
            foreach (Fixture f in FindCup(cup).Ties)
            {
                if (f.Home != State.ClubId && f.Away != State.ClubId)
                {
                    continue;
                }
                if (!f.Played)
                {
                    return f;
                }
                last = f;
            }
            return last;
        }

        public void SeeDraw() => State.DrawDue = false;

        /// <summary>The first day of the year, with the state and the continental cups already drawn.</summary>
        private void AnnounceStateCup()
        {
            Fixture abroad = UserTie(Cup.Continental);
            if (abroad != null && Content.FindEvent("condor-grupo") != null)
            {
                PostNotice("condor-grupo", opponent: Other(abroad));
            }
            Fixture tie = UserTie(Cup.State);
            if (tie != null)
            {
                PostNotice("estadual", opponent: Other(tie));
            }
        }

        private ChaCha8Rng CupRng(uint purpose, uint id) => SeedTree.Stream(State.Seed, CupTag, purpose, State.Date, id, null);

        /// <summary>Start and StartNextSeason, after BuildSeason: the state cup drawn, the national one waiting.</summary>
        internal void BuildCups()
        {
            State.Cups = new List<CupState>();
            State.DrawDue = false;
            if (Rules == null || State.ClubId < 0)
            {
                return;
            }
            BuildContinental();
            string home = Data.GetClub(State.ClubId).State;
            int[] neighbours = CupDraw.StateClubs(Data, home, State.ClubId, Rules.State.Clubs);
            // who plays the continental cup has no state cup that year
            if (neighbours.Length == Rules.State.Clubs && ContinentalGroupOf(State.ClubId) < 0)
            {
                int date = Schedule.CupDates(State.Year, Rules, Cup.State)[0];
                Fixture[] ties = CupDraw.StateQuarters(State.Year, neighbours, id => Data.GetClub(id).Strength, date,
                    CupRng(StateBracketDraw, 0));
                State.Cups.Add(NewCup(Cup.State, home, neighbours, 1, ties));
                State.DrawDue = true;
            }
            var clubs = new List<int>();
            foreach (DivisionState division in State.Divisions)
            {
                clubs.AddRange(division.ClubIds);
            }
            var pool = new List<int>(State.Pool);
            pool.Sort((a, b) =>
            {
                int difference = Data.GetClub(b).Strength.CompareTo(Data.GetClub(a).Strength);
                return difference != 0 ? difference : a.CompareTo(b);
            });
            clubs.AddRange(pool.GetRange(0, Math.Min(PoolInNational, pool.Count)));
            if (clubs.Count == Rules.National.Clubs)
            {
                State.Cups.Add(NewCup(Cup.National, "", clubs.ToArray(), 0, Array.Empty<Fixture>()));
            }
        }

        private static CupState NewCup(Cup cup, string state, int[] clubs, int phase, Fixture[] ties)
        {
            var alive = (int[])clubs.Clone();
            Array.Sort(alive);
            return new CupState { Cup = cup, State = state, Alive = alive, Phase = phase, Ties = ties, ChampionId = -1 };
        }

        /// <summary>At the close of the first league round.</summary>
        internal void DrawNational()
        {
            CupState cup = FindCup(Cup.National);
            if (cup == null || cup.Phase != 0)
            {
                return;
            }
            int date = Schedule.CupDates(State.Year, Rules, Cup.National)[0];
            cup.Ties = CupDraw.FirstNational(State.Year, cup.Alive, id => Data.GetClub(id).Strength, date,
                CupRng(NationalDraw, 1));
            cup.Phase = 1;
            AnnounceDraw(Cup.National);
        }

        // the draw of a phase the user is in: something to watch, and a notice for the national one
        private void AnnounceDraw(Cup kind)
        {
            if (!AliveIn(kind))
            {
                return;
            }
            State.DrawDue = true;
            if (kind == Cup.National)
            {
                PostNotice("copa-sorteio", opponent: Other(UserTie(kind)));
            }
        }

        /// <summary>Who goes through, what it is worth, the next draw or the champion. Ties of one cup and phase.</summary>
        internal void CloseCupDay(IReadOnlyList<Fixture> ties, RoundReport report)
        {
            var abroad = new List<Fixture>();
            foreach (Fixture f in ties)
            {
                if (f.Cup == Cup.Continental)
                {
                    abroad.Add(f);
                }
            }
            if (abroad.Count > 0)
            {
                CloseContinentalDay(abroad, report);
            }
            foreach (Cup kind in new[] { Cup.State, Cup.National })
            {
                CupState cup = FindCup(kind);
                var today = new List<Fixture>();
                foreach (Fixture f in ties)
                {
                    if (f.Cup == kind)
                    {
                        today.Add(f);
                    }
                }
                if (cup == null || today.Count == 0)
                {
                    continue;
                }
                CupSpec spec = kind == Cup.State ? Rules.State : Rules.National;
                var alive = new List<int>(cup.Alive);
                foreach (Fixture f in today)
                {
                    int winner = f.Winner, loser = winner == f.Home ? f.Away : f.Home;
                    alive.Remove(loser);
                    PayTie(f, spec.Prize[f.Round - 1], winner);
                    if (f.Home == State.ClubId || f.Away == State.ClubId)
                    {
                        Reward(f, spec, winner == State.ClubId, report);
                    }
                }
                cup.Alive = alive.ToArray();
                if (alive.Count == 1)
                {
                    cup.ChampionId = alive[0];
                    continue;
                }
                bool phaseOver = Array.TrueForAll(cup.Ties, f => f.Round != cup.Phase || f.Played);
                if (!phaseOver)
                {
                    continue;
                }
                int date = Schedule.CupDates(State.Year, Rules, kind)[cup.Phase];
                ChaCha8Rng rng = CupRng(kind == Cup.State ? StateHostDraw : NationalDraw, (uint)(cup.Phase + 1));
                var all = new List<Fixture>(cup.Ties);
                all.AddRange(CupDraw.Next(State.Year, cup, date, rng));
                cup.Ties = all.ToArray();
                cup.Phase++;
                AnnounceDraw(kind);
            }
        }

        // the host keeps the takings and who goes through gets the prize; a club without a file gets nothing
        private void PayTie(Fixture f, int prize, int winner)
        {
            if (Market == null)
            {
                return;
            }
            int level = LevelOf(f.Home);
            if (level != 0)
            {
                Spend(f.Home, -Gate(f.Home, level, f.Home == State.ClubId ? State.Crowd : UsualCrowd) * GatePercent(f.Home) / 100);
            }
            if (LevelOf(winner) != 0)
            {
                Spend(winner, -prize);
            }
        }

        private void Reward(Fixture f, CupSpec spec, bool through, RoundReport report)
        {
            int phase = f.Round - 1, other = f.Home == State.ClubId ? f.Away : f.Home;
            int steps = StepsAbove(other);
            if (through)
            {
                bool champion = f.Round == spec.Days.Length;
                int crowd = spec.Crowd[phase];
                if (steps > 0 && spec.GiantCrowdPercent > 0)
                {
                    crowd = crowd * spec.GiantCrowdPercent / 100;
                }
                State.Board = Bar(State.Board + spec.Board[phase]);
                State.Crowd = Bar(State.Crowd + crowd);
                if (champion)
                {
                    State.Reputation = Bar(State.Reputation + spec.Reputation);
                }
                if (report != null)
                {
                    report.Through = true;
                    report.Champion = champion;
                    report.Prize = Market == null ? 0 : spec.Prize[phase];
                }
                return;
            }
            State.Crowd = Bar(State.Crowd + spec.OutCrowd[phase]);
            // going out early to a smaller club also costs the board
            if (steps < 0 && f.Round <= 2)
            {
                State.Board = Bar(State.Board + spec.OutBoardToLower);
            }
        }

        /// <summary>Today has ties and none is the user's: plays them all. False when there was nothing to do.</summary>
        internal bool SilentDay()
        {
            List<Fixture> today = TodayFixtures();
            if (today.Count == 0 || today.Exists(f => f.Cup == Cup.None || f.Home == State.ClubId || f.Away == State.ClubId))
            {
                return false;
            }
            PlaySilently(today);
            return true;
        }

        /// <summary>The league is over and the user is out: what is left is played at once.</summary>
        internal void FinishCups()
        {
            foreach (CupState cup in State.Cups)
            {
                while (cup.ChampionId < 0 && cup.Phase > 0)
                {
                    // one phase at a time: the groups have the games of three days drawn
                    PlaySilently(new List<Fixture>(Array.FindAll(cup.Ties, f => !f.Played && f.Round == cup.Phase)));
                }
            }
        }

        private void PlaySilently(List<Fixture> ties)
        {
            if (ties.Count == 0)
            {
                throw new InvalidOperationException("A cup with no champion and nothing to play.");
            }
            if (SimulateBackwards)
            {
                ties.Reverse();
            }
            _results.Clear();
            foreach (Fixture f in ties)
            {
                FriendlyMatch match = BuildMatch(f, -1);
                while (!match.Finished)
                {
                    match.Step();
                }
                _results.Add(f.Id, match);
            }
            ties.Sort((a, b) => a.Id.CompareTo(b.Id));
            var report = new RoundReport { NewlyInjured = new List<int>(), NewlySuspended = new List<int>() };
            foreach (Fixture f in ties)
            {
                Score(f, _results[f.Id]);
                ApplyMatch(f, _results[f.Id], report);
            }
            _results.Clear();
            CloseCupDay(ties, null);
        }

        private bool LeagueOver => Array.TrueForAll(State.Divisions, d => Array.TrueForAll(d.Fixtures, f => f.Played));

        /// <summary>Leagues and cups.</summary>
        internal bool SeasonPlayed => LeagueOver && State.Cups.TrueForAll(c => c.ChampionId >= 0);

        // whether the user has a tie still to come
        private bool UserWaits => State.Cups.Exists(c => Array.Exists(c.Ties,
            f => !f.Played && (f.Home == State.ClubId || f.Away == State.ClubId)));
    }
}
