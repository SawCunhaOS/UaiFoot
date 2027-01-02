// The long career (docs/design/career.md, "Medidas"): ten years with everything on, played by the careful pilot of
// the market, each season saved and measured.
//   dotnet run -c Release --project tools/dotnet/Balance -- --career --years 10 --seeds 20 --level 1|3 [--seed S]
using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading.Tasks;
using UaiFoot.Core;

internal static class CareerRun
{
    private sealed class Run
    {
        public int Seed, MaxSave, MaxSameLine, Messages, Recalled, LateMessages, LateRecalled, Groups, HomeFirst,
            GroupGames, GroupDraws, Titles, HomeTitles, ExCoaches, MaxConsecutiveGap = 1000;
        public string Crash;
        public double MaxMinutes;
        public List<(int Season, int Decisions, bool Condor, double Minutes)> Years = new();
    }

    public static int Measure(SeasonContent content, int years, int seeds, ulong seed, int level)
    {
        int[] clubs = content.Divisions[level - 1].ClubIds;
        var runs = new Run[seeds];
        Parallel.For(0, seeds, i =>
        {
            runs[i] = new Run { Seed = (int)seed + i };
            try
            {
                Play(content, seed + (ulong)i, clubs[i % clubs.Length], years, runs[i]);
            }
            catch (Exception e)
            {
                // one career that stops is a failure, whatever the others average
                runs[i].Crash = e.ToString();
            }
        });

        bool failed = false;
        void Line(string name, double value, string format, double min, double max)
        {
            bool ok = value >= min && value <= max;
            failed |= !ok;
            Console.WriteLine($"{name,-52} {value.ToString(format),8}   [{min.ToString(format)} a {max.ToString(format)}]   {(ok ? "OK" : "FORA")}");
        }

        Console.WriteLine($"Carreira longa: Série {"ABC"[level - 1]}, {seeds} seeds x {years} anos, seed {seed}");
        foreach (Run r in runs.Where(r => r.Crash != null))
        {
            Console.WriteLine($"seed {r.Seed}: {r.Crash}");
        }
        double Share(Func<Run, int> part, Func<Run, int> whole) => 100.0 * runs.Sum(part) / Math.Max(1, runs.Sum(whole));
        Line("Carreiras que travaram", runs.Count(r => r.Crash != null), "0", 0, 0);
        Line("Maior save, KB", runs.Max(r => r.MaxSave) / 1024.0, "0.0", 0, 300);
        Line("Mensagens que citam o passado, 5ª à 10ª, %", Share(r => r.LateRecalled, r => r.LateMessages), "0.0", 30, 100);
        Line("Mesma linha do caderno na temporada, vezes", runs.Max(r => r.MaxSameLine), "0", 0, 2);
        Line("Clube daqui é 1º do grupo, entre máquinas, %", Share(r => r.HomeFirst, r => r.Groups), "0.0", 35, 50);
        // four clubs from home in each
        Line("Título, por clube daqui, %", Share(r => r.HomeTitles, r => r.Titles) / 4, "0.0", 8, 16);
        Line("Empates nos grupos, %", Share(r => r.GroupDraws, r => r.GroupGames), "0.0", 18, 32);
        Line("Carreiras com ex-jogador técnico, %", 100.0 * runs.Count(r => r.ExCoaches > 0) / seeds, "0", 50, 100);
        Line("Duração da temporada, minutos (a maior)", runs.Max(r => r.MaxMinutes), "0", 0, 180);
        // the worst case: champion of the national cup and of the continental one
        Line("Duração do campeão de tudo, minutos (conta)", Math.Max(Minutes(6, 5), Minutes(9, 0)), "0.0", 0, 180);
        Line("Dias entre jogos do mesmo clube, mínimo", runs.Min(r => r.MaxConsecutiveGap), "0", 3, 1000);

        List<(int Season, int Decisions, bool Condor, double Minutes)> all = runs.SelectMany(r => r.Years).ToList();
        string Average(Func<(int Season, int Decisions, bool Condor, double Minutes), bool> which)
        {
            var some = all.Where(which).ToList();
            return some.Count == 0 ? "-" : $"{some.Average(y => y.Decisions):0.0} ({some.Count} temporadas)";
        }
        Console.WriteLine($"Decisões por temporada: {all.Average(y => y.Decisions):0.0} (de {all.Min(y => y.Decisions)} a {all.Max(y => y.Decisions)});"
            + $" sem Condor {Average(y => !y.Condor)}, com Condor {Average(y => y.Condor)}");
        Console.WriteLine($"Mensagens por temporada: {runs.Sum(r => r.Messages) / (double)Math.Max(1, all.Count):0.0}, com o passado "
            + $"{Share(r => r.Recalled, r => r.Messages):0.0}% em todos os anos; duração média {all.Average(y => y.Minutes):0} min");
        Console.WriteLine($"Amostra do Condor: {runs.Sum(r => r.Groups)} grupos e {runs.Sum(r => r.Titles)} títulos sem quem joga");
        return failed ? 1 : 0;
    }

    // design/career.md, "Tempo da temporada": the season of E02, 3 minutes a cup match, 2 for the draws and the album,
    // 2 for the weeks before; the week of a state or national match has one decision less and of a continental one none
    private static double Minutes(int home, int continental) =>
        157 + 3 * (home + continental) + 2 + 2 - 0.9 * home - 1.8 * continental;

    private static void Play(SeasonContent content, ulong seed, int clubId, int years, Run result)
    {
        Career career = Career.Start(content, seed, "Piloto", clubId);
        var random = new Random(unchecked((int)seed * 31 + 7));
        var traded = new MarketRun.Run();
        int signed = 0, newest = 0;
        bool open = false;

        for (int season = 1; season <= years; season++)
        {
            int decisions = 0, cupGames = 0, continental = 0;
            var lines = new Dictionary<(MemoryKind, int), int>();
            void Read()
            {
                foreach (InboxItem item in career.State.Inbox)
                {
                    if (item.Id <= newest)
                    {
                        continue;
                    }
                    newest = item.Id;
                    result.Messages++;
                    result.Recalled += item.Past != null ? 1 : 0;
                    if (season >= 5)
                    {
                        result.LateMessages++;
                        result.LateRecalled += item.Past != null ? 1 : 0;
                    }
                    decisions += content.FindEvent(item.EventId).Notice ? 0 : 1;
                    if (item.PastLine >= 0)
                    {
                        var key = (item.Past.Kind, item.PastLine);
                        lines[key] = lines.TryGetValue(key, out int times) ? times + 1 : 1;
                    }
                }
            }

            Read();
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
                career.SeeDraw();
                AdvanceStop stop = career.AdvanceDay();
                int sponsor = career.State.SponsorOffers.FindIndex(o => o.Kind == SponsorKind.Goal);
                if (career.State.Sponsor == null && sponsor >= 0)
                {
                    career.SignSponsor(sponsor);
                }
                if (career.Window.Open && !open)
                {
                    signed = 0;
                }
                open = career.Window.Open;
                MarketRun.Trade(career, "careful", random, traded, ref signed);
                Read();
                foreach (InboxItem item in career.OpenDecisions.ToList())
                {
                    career.Decide(item.Id, Array.FindIndex(content.FindEvent(item.EventId).Options, o => o.IsDefault));
                }
                if (stop == AdvanceStop.MatchDay)
                {
                    Fixture next = career.NextFixture;
                    MarketRun.PlayRound(career);
                    cupGames += next.Cup != Cup.None ? 1 : 0;
                    continental += next.Cup == Cup.Continental ? 1 : 0;
                    Read();
                }
            }

            foreach (int times in lines.Values)
            {
                result.MaxSameLine = Math.Max(result.MaxSameLine, times);
            }
            CupState condor = career.FindCup(Cup.Continental);
            if (condor != null)
            {
                Count(career, condor, result);
            }
            double minutes = Minutes(cupGames - continental, continental);
            result.MaxMinutes = Math.Max(result.MaxMinutes, minutes);
            result.Years.Add((season, decisions, continental > 0, minutes));
            result.MaxConsecutiveGap = Math.Min(result.MaxConsecutiveGap, Gap(career));

            byte[] bytes = SaveCodec.Write(career.State, new SaveSummary { CoachName = "Piloto" });
            result.MaxSave = Math.Max(result.MaxSave, bytes.Length);
            if (season == years)
            {
                break;
            }
            if (career.State.ClubId < 0)
            {
                career.AcceptOffer(career.Offers[0].ClubId);
            }
            career.StartNextSeason();
            result.ExCoaches = Math.Max(result.ExCoaches, career.State.Coaches.Count);
        }
    }

    // only what the machines did among themselves
    private static void Count(Career career, CupState cup, Run result)
    {
        for (int g = 0; g < 4; g++)
        {
            IReadOnlyList<int> group = career.Group(g);
            if (group.Contains(career.State.ClubId))
            {
                continue;
            }
            result.Groups++;
            result.HomeFirst += career.IsForeign(career.GroupTable(g)[0].ClubId) ? 0 : 1;
            foreach (Fixture f in cup.Ties.Where(f => f.Round <= 3 && group.Contains(f.Home)))
            {
                result.GroupGames++;
                result.GroupDraws += f.HomeGoals == f.AwayGoals ? 1 : 0;
            }
        }
        if (!cup.Ties.Any(f => f.Home == career.State.ClubId || f.Away == career.State.ClubId))
        {
            result.Titles++;
            result.HomeTitles += career.IsForeign(cup.ChampionId) ? 0 : 1;
        }
    }

    private static int Gap(Career career) => career.State.Divisions.SelectMany(d => d.Fixtures)
        .Concat(career.Cups.SelectMany(c => c.Ties))
        .SelectMany(f => new[] { (Club: f.Home, f.Date), (Club: f.Away, f.Date) })
        .GroupBy(x => x.Club)
        .Min(g =>
        {
            int[] dates = g.Select(x => x.Date).OrderBy(d => d).ToArray();
            return dates.Length < 2 ? 1000 : dates.Skip(1).Zip(dates, (b, a) => b - a).Min();
        });
}
