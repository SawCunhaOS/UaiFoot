// What the long career needs to have written on the day it happens (docs/technical/career.md): cup records, the year
// of each league, who passed through the club and what is worth remembering. Nothing here changes a match.
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const int MaxMemories = 120;
        private const int MaxLegends = 200;

        /// <summary>After a tie of the user: record when out or champion, memories, front page.</summary>
        internal void RecordTie(Fixture tie, RoundReport report)
        {
            bool home = tie.Home == State.ClubId;
            int opponent = home ? tie.Away : tie.Home;
            int goalsFor = home ? tie.HomeGoals : tie.AwayGoals, goalsAgainst = home ? tie.AwayGoals : tie.HomeGoals;
            int steps = StepsAbove(opponent);
            if (!report.InGroup && (!report.Through || report.Champion))
            {
                State.CupHistory.Add(new CupRecord
                {
                    Cup = tie.Cup, Year = State.Year, ClubId = State.ClubId, Phase = tie.Round, OpponentId = opponent,
                    GoalsFor = goalsFor, GoalsAgainst = goalsAgainst, Won = report.Champion, ByPens = tie.HomePens >= 0,
                    State = FindCup(tie.Cup).State,
                });
            }
            if (report.Through && steps > 0)
            {
                Remember(MemoryKind.GiantKilled, opponent, a: goalsFor, b: goalsAgainst);
            }
            if (report.Champion)
            {
                Remember(MemoryKind.CupTitle, opponent, a: (int)tie.Cup, b: tie.Round);
            }

            // the talk about the job has a front of its own
            if (MustSack && !LeagueOver)
            {
                return;
            }
            // a final won over a club of a division above is the title's page, not the giant's
            Front front = tie.Cup == Cup.Continental
                ? report.Champion ? Front.ContinentTitle : report.Through ? Front.ContinentThrough
                    : report.InGroup ? Front.ContinentNight : Front.ContinentOut
                : report.Through && !report.Champion && steps > 0 ? Front.GiantKilled
                : report.Champion ? tie.Cup == Cup.National ? Front.CupTitle : Front.StateTitle
                : !report.Through ? Front.CupOut
                : Front.CupThrough;
            Clipping page = NewPage(PageKind.Cup, front, State.ClubId);
            page.Cup = tie.Cup;
            page.Round = tie.Round;
            page.Steps = steps;
            page.OpponentId = opponent;
            page.Home = home;
            page.Derby = Content.IsDerby(State.ClubId, opponent);
            page.GoalsFor = goalsFor;
            page.GoalsAgainst = goalsAgainst;
            page.Streak = State.ResultStreak;
            page.PositionBefore = page.Position;
            page.Scores = OtherScores(tie);
            Print(page);
        }

        /// <summary>CloseSeason, before anything is reset.</summary>
        internal void CloseYearBook()
        {
            foreach (DivisionState division in State.Divisions)
            {
                TableRow champion = Table(division.Level)[0];
                IReadOnlyList<ScorerRow> scorers = Scorers(division.Level, 1);
                int scorer = scorers.Count > 0 ? scorers[0].PlayerId : -1;
                State.Leagues.Add(new LeagueSummary
                {
                    Year = State.Year, Level = division.Level, ChampionId = champion.ClubId, Points = champion.Points,
                    ScorerId = scorer, ScorerClubId = scorer < 0 ? -1 : ClubOf(scorer),
                    ScorerGoals = scorers.Count > 0 ? scorers[0].Goals : 0,
                    ScorerName = scorer < 0 ? null : NameOf(scorer),
                });
            }
            CountSquad();
        }

        /// <summary>What the squad has played for the user's club goes to its legends.</summary>
        private void CountSquad()
        {
            foreach (int id in Squad(State.ClubId))
            {
                CountForLegend(Player(id));
            }
        }

        // only what was not counted yet: a sale, a sacking and the end of the year may all come to the same player
        private void CountForLegend(PlayerState p)
        {
            int apps = p.Apps - p.UncountedApps, goals = p.Goals + p.CupGoals - p.UncountedGoals;
            SkipForLegend(p);
            if (apps <= 0)
            {
                return;
            }
            Legend legend = State.Legends.Find(
                l => l.PlayerId == p.Id && l.Generation == p.Generation && l.ClubId == State.ClubId);
            if (legend == null)
            {
                legend = new Legend
                {
                    PlayerId = p.Id, Generation = p.Generation, ClubId = State.ClubId, FromYear = State.Year,
                    Name = NameOf(p.Id), Look = LookOf(p.Id),
                };
                State.Legends.Add(legend);
            }
            legend.ToYear = State.Year;
            legend.Apps += apps;
            legend.Goals += goals;
            if (State.Legends.Count > MaxLegends)
            {
                int least = 0;
                for (int i = 1; i < State.Legends.Count; i++)
                {
                    if (State.Legends[i].Apps < State.Legends[least].Apps)
                    {
                        least = i;
                    }
                }
                State.Legends.RemoveAt(least);
            }
        }

        // what the player did so far this season was for somebody else, or is already written
        private static void SkipForLegend(PlayerState p)
        {
            p.UncountedApps = p.Apps;
            p.UncountedGoals = p.Goals + p.CupGoals;
        }

        internal void Remember(MemoryKind kind, int otherClub = -1, int playerId = -1, int a = 0, int b = 0)
        {
            State.Memories.Add(new Memory
            {
                Kind = kind, Date = State.Date, Year = State.Year, ClubId = State.ClubId, OtherClubId = otherClub,
                PlayerId = playerId, A = a, B = b, PlayerName = playerId < 0 ? null : NameOf(playerId),
            });
            if (State.Memories.Count > MaxMemories)
            {
                int common = State.Memories.FindIndex(m => !Lasting(m.Kind));
                State.Memories.RemoveAt(common < 0 ? 0 : common);
            }
        }

        private static bool Lasting(MemoryKind kind) =>
            kind == MemoryKind.Title || kind == MemoryKind.CupTitle || kind == MemoryKind.Promotion
            || kind == MemoryKind.Relegation || kind == MemoryKind.Sacking;

        /// <summary>A youngster made up by the game, playing for the first time.</summary>
        private void RememberDebut(PlayerState p)
        {
            if (p.Generation == 0 || p.Apps != 1 || Age(p.Id) > Content.Tuning.YoungsterAge)
            {
                return;
            }
            string name = NameOf(p.Id);
            bool known = State.Memories.Exists(m => m.Kind == MemoryKind.YouthDebut && m.PlayerId == p.Id && m.PlayerName == name)
                || State.Legends.Exists(l => l.PlayerId == p.Id && l.Generation == p.Generation);
            if (!known)
            {
                Remember(MemoryKind.YouthDebut, playerId: p.Id);
            }
        }
    }
}
