// The measures of docs/design/cups.md, "Medidas": --cups --matches replays the table of "Peso de divisão" with the
// postures and approaches the AI really uses, --cups --seasons plays whole years and adds up the minutes.
using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading.Tasks;
using UaiFoot.Core;

internal static class CupRun
{
    private static bool failed;

    private static void Line(string name, double value, string format, double min, double max)
    {
        bool ok = value >= min && value <= max;
        failed |= !ok;
        Console.WriteLine($"{name,-44} {value.ToString(format),8}   [{min.ToString(format)} a {max.ToString(format)}]   {(ok ? "OK" : "FORA")}");
    }

    /// <summary>Who plays in a cup of a division two steps away keeps the starters at home.</summary>
    public static LineupChoice Rest(Career career, LineupChoice choice)
    {
        var bench = choice.Bench.ToList();
        var starters = choice.Starters.Select(s => new SlotChoice { PlayerId = s.PlayerId, Row = s.Row, Col = s.Col }).ToArray();
        // the goalkeeper stays; each other starter gives the place to the first substitute still waiting
        for (int i = 1; i < starters.Length && bench.Count > 0; i++)
        {
            int at = bench.FindIndex(id => career.Data.GetPlayer(id).NaturalPosition != UaiFoot.Core.Position.Gol);
            if (at >= 0)
            {
                int resting = starters[i].PlayerId;
                starters[i].PlayerId = bench[at];
                bench[at] = resting;
            }
        }
        return new LineupChoice
        {
            Formation = choice.Formation, Posture = choice.Posture, Approach = choice.Approach,
            Starters = starters, Bench = bench.ToArray(),
        };
    }

    public static bool WorthResting(Career career, Fixture next) =>
        next.Cup != Cup.None && Math.Abs(career.StepsAbove(next.Home == career.State.ClubId ? next.Away : next.Home)) >= 2;

    // ---- one tie, many times ----

    public static int Matches(SeasonContent content, int matches, ulong seed)
    {
        failed = false;
        int rule = content.Cups.StepBps;
        Console.WriteLine($"{matches} confrontos por casa, seed {seed}. Quanto o de baixo elimina o de cima, %.");
        Console.WriteLine($"{"peso por degrau",-18}{"C-A casa",10}{"C-A fora",10}{"C-B casa",10}{"C-B fora",10}{"B-A casa",10}{"B-A fora",10}");
        foreach (int weight in new[] { 0, 1100, 1500, 1900 }.Append(rule).Distinct().OrderBy(w => w))
        {
            content.Cups.StepBps = weight;
            double[] cells = new[] { (3, 1), (3, 2), (2, 1) }.SelectMany(pair => new[]
            {
                Through(content, matches, seed, pair.Item1, pair.Item2, true),
                Through(content, matches, seed, pair.Item1, pair.Item2, false),
            }).ToArray();
            Console.WriteLine($"{weight / 100 + "%" + (weight == rule ? " (regra)" : ""),-18}" + string.Concat(cells.Select(c => $"{c,10:0.0}")));
            if (weight == rule)
            {
                Line("C elimina A, mando por sorteio, %", (cells[0] + cells[1]) / 2, "0.0", 10, 25);
                Line("B elimina A, mando por sorteio, %", (cells[4] + cells[5]) / 2, "0.0", 25, 42);
            }
        }
        content.Cups.StepBps = rule;
        return failed ? 1 : 0;
    }

    private static double Through(SeasonContent content, int matches, ulong seed, int low, int high, bool atHome)
    {
        int[] small = content.Divisions[low - 1].ClubIds, big = content.Divisions[high - 1].ClubIds;
        int tasks = Environment.ProcessorCount, won = 0;
        // one career per task: it keeps caches of its own
        Parallel.For(0, tasks, t =>
        {
            Career career = Career.Start(content, seed, "Copas", small[0]);
            int mine = 0;
            for (int i = t; i < matches; i += tasks)
            {
                int under = small[i % small.Length], over = big[(i / small.Length) % big.Length];
                var tie = new Fixture
                {
                    Id = 2027000 + i, Cup = Cup.National, Round = 1, Date = career.State.Date,
                    Home = atHome ? under : over, Away = atHome ? over : under,
                };
                FriendlyMatch match = career.BuildMatch(tie, -1);
                while (!match.Finished)
                {
                    match.Step();
                }
                int[] pens = match.ShootoutScore;
                tie.HomeGoals = match.Score(0);
                tie.AwayGoals = match.Score(1);
                tie.HomePens = pens == null ? -1 : pens[0];
                tie.AwayPens = pens == null ? -1 : pens[1];
                mine += tie.Winner == under ? 1 : 0;
            }
            System.Threading.Interlocked.Add(ref won, mine);
        });
        return 100.0 * won / matches;
    }

    // ---- whole years ----

    private sealed class Year
    {
        public int Ties, Pens, Gap, CupGames, Draws, LeaguePoints, LeagueGames;
        public bool OutsideA;
        public double Minutes;
        public HashSet<string> Talk = new HashSet<string>();
    }

    public static int Seasons(SeasonContent content, int seasons, ulong seed, int level)
    {
        failed = false;
        int[] clubs = content.Divisions[level - 1].ClubIds;
        var resting = new Year[seasons];
        var strong = new Year[seasons];
        Parallel.For(0, seasons, i =>
        {
            resting[i] = Play(content, seed + (ulong)i, clubs[i % clubs.Length], true);
            strong[i] = Play(content, seed + (ulong)i, clubs[i % clubs.Length], false);
        });
        Console.WriteLine($"Série {"ABC"[level - 1]}, {seasons} anos, seed {seed}");
        Line("Confrontos que vão aos pênaltis, %", 100.0 * resting.Sum(y => y.Pens) / resting.Sum(y => y.Ties), "0.0", 3, 10);
        Line("Campeão da copa de fora da Série A, % dos anos", 100.0 * resting.Count(y => y.OutsideA) / seasons, "0.0", 15, 40);
        Line("Dias entre jogos do mesmo clube, mínimo", resting.Min(y => y.Gap), "0", 3, 1000);
        Line("Pontos na liga a mais de quem poupa", Points(resting) - Points(strong), "0.0", 1, 3);
        Line("Duração da temporada, minutos (a maior)", resting.Concat(strong).Max(y => y.Minutes), "0", 0, 180);
        Console.WriteLine($"Duração média {resting.Average(y => y.Minutes):0} min; jogos de copa por ano {resting.Average(y => y.CupGames):0.0} "
            + $"({resting.Min(y => y.CupGames)} a {resting.Max(y => y.CupGames)}); recados das copas vistos "
            + $"{resting.Concat(strong).SelectMany(y => y.Talk).Distinct().Count()} de {content.Events.Count(e => e.AboutCups)}.");
        return failed ? 1 : 0;
    }

    private static double Points(Year[] years) => years.Average(y => y.LeagueGames == 0 ? 0 : y.LeaguePoints * 19.0 / y.LeagueGames);

    private static Year Play(SeasonContent content, ulong seed, int clubId, bool rest)
    {
        Career career = Career.Start(content, seed, "Copas", clubId);
        var year = new Year();
        var random = new Random(unchecked((int)seed * 31 + 7));
        for (int day = 0; career.State.Phase != CareerPhase.SeasonOver; day++)
        {
            if (day > 400)
            {
                throw new InvalidOperationException("The season does not end, seed " + seed);
            }
            if (career.State.Phase == CareerPhase.Unemployed)
            {
                career.AcceptOffer(career.Offers[0].ClubId);
            }
            year.Draws += career.State.DrawDue ? 1 : 0;
            career.SeeDraw();
            AdvanceStop stop = career.AdvanceDay();
            foreach (InboxItem item in career.OpenDecisions.ToList())
            {
                EventDef def = content.FindEvent(item.EventId);
                if (def.AboutCups)
                {
                    year.Talk.Add(def.Id);
                }
                career.Decide(item.Id, random.Next(def.Options.Length));
            }
            if (stop != AdvanceStop.MatchDay)
            {
                continue;
            }
            Fixture next = career.NextFixture;
            LineupChoice usual = career.State.Lineup;
            LineupChoice choice = career.AutoLineup(usual.Formation, usual.Posture);
            if (rest && WorthResting(career, next))
            {
                LineupChoice reserves = Rest(career, choice);
                choice = career.CheckLineup(reserves).Ok ? reserves : choice;
            }
            career.SetLineup(choice);
            FriendlyMatch match = career.CreateUserMatch();
            while (!match.Finished)
            {
                match.Step();
            }
            career.FinishUserMatch(match);
            while (career.SimulateNext())
            {
            }
            career.CloseRound();
            if (next.Cup != Cup.None)
            {
                year.CupGames++;
            }
            else if (next.Home == career.State.ClubId || next.Away == career.State.ClubId)
            {
                year.LeagueGames++;
                year.LeaguePoints += next.Winner == career.State.ClubId ? 3 : next.HomeGoals == next.AwayGoals ? 1 : 0;
            }
        }
        foreach (CupState cup in career.Cups)
        {
            year.Ties += cup.Ties.Length;
            year.Pens += cup.Ties.Count(f => f.HomePens >= 0);
        }
        CupState national = career.FindCup(Cup.National);
        year.OutsideA = !career.State.Divisions[0].ClubIds.Contains(national.ChampionId);
        year.Gap = career.State.Divisions.SelectMany(d => d.Fixtures).Concat(career.Cups.SelectMany(c => c.Ties))
            .SelectMany(f => new[] { (Club: f.Home, f.Date), (Club: f.Away, f.Date) })
            .GroupBy(x => x.Club)
            .Min(g =>
            {
                int[] dates = g.Select(x => x.Date).OrderBy(d => d).ToArray();
                return dates.Length < 2 ? 1000 : dates.Skip(1).Zip(dates, (b, a) => b - a).Min();
            });
        // "Tempo da temporada": the season of E02, 3 minutes a cup match, 2 for the weeks before, 6 seconds a draw,
        // and one decision less, 0.9 minute, in each week of a cup match
        year.Minutes = 157 + 3 * year.CupGames + 2 + 0.1 * year.Draws - 0.9 * year.CupGames;
        return year;
    }
}
