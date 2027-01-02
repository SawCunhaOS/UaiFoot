// The club over many years (docs/design/club.md, "Medidas"): three pilots run it through the public Career API.
//   dotnet run -c Release --project tools/dotnet/Balance -- --club --years 20 --seeds 20 --level 3 [--pilot careful]
// careful builds by what hurts and takes the sponsor with a goal; builder always has a job going and never signs a
// player; buyer never builds and signs. Builder and buyer take the same sponsor in the same seed.
using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading.Tasks;
using UaiFoot.Core;

internal static class ClubRun
{
    private static readonly string[] Pilots = { "careful", "builder", "buyer" };
    private const int SigningsPerWindow = 2, HomegrownYears = 5;

    private sealed class Run
    {
        public int RedYears, Works, Bold, BoldMet, Talks, YearsToTop = -1, Signings;
        public bool EverRed;
        public double Points;
        public long CashEnd, Sponsor, Levels;
        public HashSet<Work> FirstChoices = new();
        public HashSet<(int Club, int Id)> HomegrownStarters = new();
        public HashSet<int> EarlyClubs = new();
    }

    public static int Measure(SeasonContent content, int years, int seeds, ulong seed, int level, string only)
    {
        string[] pilots = only == null ? Pilots : new[] { only };
        var results = new Dictionary<string, Run[]>();
        int[] clubs = content.Divisions[level - 1].ClubIds;
        foreach (string pilot in pilots)
        {
            var runs = new Run[seeds];
            Parallel.For(0, seeds, i => runs[i] = Play(content, seed + (ulong)i, clubs[i % clubs.Length], pilot, years));
            results.Add(pilot, runs);
        }

        bool failed = false;
        void Line(string name, double value, string format, double min, double max)
        {
            bool ok = value >= min && value <= max;
            failed |= !ok;
            Console.WriteLine($"{name,-52} {value.ToString(format),8}   [{min.ToString(format)} a {max.ToString(format)}]   {(ok ? "OK" : "FORA")}");
        }

        List<Run> all = results.Values.SelectMany(r => r).ToList();
        List<Run> building = results.Where(r => r.Key != "buyer").SelectMany(r => r.Value).ToList();
        Console.WriteLine($"Clube: Série {"ABC"[level - 1]}, {seeds} seeds x {years} anos, seed {seed}");
        Line("Temporadas com caixa abaixo de zero, % (de quem joga)", 100.0 * all.Sum(r => r.RedYears) / (all.Count * years), "0.0", 5, 15);
        Console.WriteLine($"    clubes que passaram por caixa negativo em algum ano: {100.0 * all.Count(r => r.EverRed) / all.Count:0}%");
        if (building.Count > 0)
        {
            Line("Obras completas por ano (cuidadoso e construtor)", building.Average(r => r.Works / (double)years), "0.00", 0.7, 1.5);
        }
        if (level == 3 && results.TryGetValue("builder", out Run[] built))
        {
            // a career that never gets there counts as all its years
            Line("Anos até o nível 3 em tudo (construtor, o mais rápido)", built.Min(r => r.YearsToTop < 0 ? years : r.YearsToTop), "0", 8, years);
        }
        if (results.TryGetValue("careful", out Run[] careful))
        {
            var chosen = careful.SelectMany(r => r.FirstChoices).Distinct().OrderBy(w => w).ToList();
            Line("Obras que já foram a primeira escolha do cuidadoso", chosen.Count, "0", 5, 5);
            Console.WriteLine("    " + string.Join(", ", chosen));
            Line("Garotos da base titulares em 5 anos, por clube", careful.Average(r => r.HomegrownStarters.Count / (double)r.EarlyClubs.Count), "0.0", 1, 3);
        }
        int bold = all.Sum(r => r.Bold);
        if (bold > 0)
        {
            Line("Patrocínio ousado cumprido, %", 100.0 * all.Sum(r => r.BoldMet) / bold, "0.0", 35, 60);
        }
        Line("Conversas do mês por ano", all.Average(r => r.Talks / (double)years), "0.0", 1, 5);
        if (results.ContainsKey("builder") && results.ContainsKey("buyer"))
        {
            Line("Pontos do construtor menos os de quem contrata",
                results["builder"].Average(r => r.Points) - results["buyer"].Average(r => r.Points), "0.0", -3, 3);
        }
        foreach (string pilot in pilots)
        {
            Run[] runs = results[pilot];
            Console.WriteLine($"Piloto {pilot}: {runs.Average(r => r.Points):0.0} pontos por ano, {runs.Average(r => r.CashEnd):0} mil no fim, "
                + $"{runs.Average(r => r.Works / (double)years):0.00} obras, {runs.Average(r => r.Signings / (double)years):0.0} contratações e "
                + $"{runs.Average(r => r.Sponsor / (double)years):0} mil de patrocínio por ano, soma dos níveis no fim {runs.Average(r => r.Levels):0.0}");
        }
        return failed ? 1 : 0;
    }

    private static Run Play(SeasonContent content, ulong seed, int clubId, string pilot, int years)
    {
        Career career = Career.Start(content, seed, "Piloto", clubId);
        var result = new Run();
        SponsorKind wanted = pilot == "careful" || seed % 2 == 0 ? SponsorKind.Goal : SponsorKind.Bold;
        var counted = new HashSet<SponsorDeal>();
        var delivered = new HashSet<(int, int)>();
        int signed = 0, points = 0, talkSeen = 0;
        bool open = false;

        for (int year = 0; year < years; year++)
        {
            bool red = false;
            SponsorDeal contract = null;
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
                AdvanceStop stop = career.AdvanceDay();
                int at = career.State.SponsorOffers.FindIndex(o => o.Kind == wanted);
                if (career.State.Sponsor == null && at >= 0)
                {
                    career.SignSponsor(at);
                }
                contract = career.State.Sponsor ?? contract;
                if (contract != null && contract.Kind == SponsorKind.Bold && counted.Add(contract))
                {
                    result.Bold++;
                }
                foreach (InboxItem item in career.State.Inbox)
                {
                    if (item.EventId == "conversa-mes" && item.Id > talkSeen)
                    {
                        talkSeen = item.Id;
                        result.Talks++;
                    }
                }
                if (pilot != "buyer")
                {
                    Build(career, pilot, result);
                }
                CloseTrial(career, pilot);
                if (career.Window.Open && !open)
                {
                    signed = 0;
                }
                open = career.Window.Open;
                Trade(career, pilot, result, ref signed);
                foreach (InboxItem item in career.OpenDecisions.ToList())
                {
                    EventDef def = content.FindEvent(item.EventId);
                    career.Decide(item.Id, Array.FindIndex(def.Options, o => o.IsDefault));
                }
                if (stop == AdvanceStop.MatchDay)
                {
                    PlayMatch(career);
                    foreach (SlotChoice slot in career.State.Lineup.Starters)
                    {
                        if (year < HomegrownYears && slot.PlayerId >= 0
                            && career.State.Players.Any(p => p.Id == slot.PlayerId && p.Homegrown))
                        {
                            result.HomegrownStarters.Add((career.State.ClubId, slot.PlayerId));
                        }
                    }
                }
                if (year < HomegrownYears && career.State.ClubId >= 0)
                {
                    result.EarlyClubs.Add(career.State.ClubId);
                }
                if (career.State.ClubId >= 0 && career.Book is ClubBook book)
                {
                    red |= career.Cash < 0;
                    foreach (Plaque plaque in book.Plaques)
                    {
                        delivered.Add((book.ClubId * 10 + (int)plaque.Work, plaque.Level));
                    }
                    if (result.YearsToTop < 0 && book.ClubId == clubId && book.Levels.All(l => l == 3))
                    {
                        result.YearsToTop = year + 1;
                    }
                }
            }
            if (contract != null)
            {
                result.BoldMet += contract.Kind == SponsorKind.Bold && contract.Met ? 1 : 0;
                result.Sponsor += contract.PerRound * 19;
            }
            result.RedYears += red ? 1 : 0;
            result.EverRed |= red;
            int level = Array.FindIndex(career.State.Divisions, d => d.ClubIds.Contains(career.State.ClubId)) + 1;
            if (level > 0)
            {
                points += career.Table(level).First(r => r.ClubId == career.State.ClubId).Points;
            }
            if (year == years - 1)
            {
                result.CashEnd = career.State.ClubId < 0 ? 0 : career.Cash;
                result.Levels = career.State.ClubId < 0 || career.Book == null ? 0 : career.Book.Levels.Sum();
                break;
            }
            if (career.State.ClubId < 0)
            {
                career.AcceptOffer(career.Offers[0].ClubId);
            }
            career.StartNextSeason();
        }
        result.Works = delivered.Count;
        result.Points = points / (double)years;
        return result;
    }

    // careful: what hurts today first, else the cash machine, the training ground and the house; builder: the cheapest
    private static void Build(Career career, string pilot, Run result)
    {
        if (career.State.ClubId < 0 || career.Book == null || career.Book.Building != 0)
        {
            return;
        }
        var works = (Work[])Enum.GetValues(typeof(Work));
        IEnumerable<Work> order;
        if (pilot == "builder")
        {
            order = works.Where(w => career.WorkCost(w) > 0).OrderBy(w => career.WorkCost(w));
        }
        else
        {
            IReadOnlyList<int> squad = career.Squad(career.State.ClubId);
            int hurt = squad.Count(id => career.Player(id).InjuredUntil > career.State.Date);
            double morale = squad.Average(id => career.Player(id).Morale);
            var first = new List<Work>();
            if (hurt >= 3)
            {
                first.Add(Work.Pitch);
            }
            if (morale < 50)
            {
                first.Add(Work.Lockers);
            }
            order = first.Concat(new[] { Work.Stands, Work.Training, Work.Academy }
                .OrderBy(w => career.Book.Levels[(int)w]).ThenBy(w => (int)w)).Where(w => career.WorkCost(w) > 0);
        }
        foreach (Work work in order)
        {
            int cost = career.WorkCost(work);
            if (pilot == "careful" && career.Cash < cost / 2 + 2 * career.WageBill(career.State.ClubId))
            {
                return;
            }
            if (career.StartWork(work).Ok)
            {
                result.FirstChoices.Add(work);
                return;
            }
        }
    }

    private static void CloseTrial(Career career, string pilot)
    {
        if (career.State.ClubId < 0)
        {
            return;
        }
        if (career.Trial.Count > 0)
        {
            var keep = pilot == "buyer" ? new List<int>()
                : career.Trial.OrderByDescending(k => k.Hint).ThenByDescending(k => career.StrengthOfKid(k)).Take(2)
                    .Select(k => k.PlayerId).ToList();
            var release = career.State.House.OrderBy(k => k.BornYear).ThenBy(k => k.PlayerId)
                .Take(Math.Max(0, career.State.House.Count + keep.Count - 6)).Select(k => k.PlayerId).ToList();
            career.CloseTrial(keep, release);
        }
        // who is about to leave goes up, while there is room
        foreach (Youngster kid in career.State.House.Where(k => career.State.Year - k.BornYear >= 18).ToList())
        {
            if (career.Squad(career.State.ClubId).Count < 28)
            {
                career.Promote(kid.PlayerId);
            }
        }
    }

    private static void PlayMatch(Career career)
    {
        LineupChoice usual = career.State.Lineup;
        LineupCheck check = career.SetLineup(career.AutoLineup(usual.Formation, usual.Posture));
        if (!check.Ok)
        {
            throw new InvalidOperationException(string.Join(" ", check.Problems));
        }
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
    }

    // everybody renews and answers what cannot wait; only careful and buyer look for a player
    private static void Trade(Career career, string pilot, Run result, ref int signed)
    {
        if (career.State.ClubId < 0)
        {
            return;
        }
        foreach (Bid bid in career.OpenBids.ToList())
        {
            bool starter = career.State.Lineup.Starters.Any(s => s.PlayerId == bid.PlayerId);
            bool sell = bid.Rescue || (!starter && career.Squad(career.State.ClubId).Count > 22);
            career.AnswerBid(bid.Id, sell ? BidAnswer.Accept : BidAnswer.Refuse);
        }
        if (!career.Window.Open)
        {
            return;
        }
        foreach (int id in career.State.Lineup.Starters.Select(s => s.PlayerId).Where(id => id >= 0).ToList())
        {
            if (career.Player(id).ContractYear <= career.State.Year && !career.Renew(id, false).Ok)
            {
                career.Renew(id, true);
            }
        }
        if (pilot == "builder" || signed >= (pilot == "buyer" ? SigningsPerWindow + 1 : SigningsPerWindow - 1))
        {
            return;
        }
        var weakest = new Dictionary<Position, int>();
        foreach (SlotChoice slot in career.State.Lineup.Starters.Where(s => s.PlayerId >= 0))
        {
            Position position = career.Data.GetPlayer(slot.PlayerId).NaturalPosition;
            int strength = career.StrengthOf(slot.PlayerId);
            weakest[position] = weakest.TryGetValue(position, out int low) ? Math.Min(low, strength) : strength;
        }
        int Gain(MarketRow r) => weakest.TryGetValue(career.Data.GetPlayer(r.PlayerId).NaturalPosition, out int low)
            ? r.Strength - low : 0;
        foreach (MarketRow row in career.Search(new MarketFilter { Affordable = true })
            .Where(r => !r.DoorClosed && Gain(r) >= 2 && r.Age <= 31)
            .OrderByDescending(r => Gain(r) * 100000.0 / (r.Asking + 19 * r.Wage + 1)).Take(3).ToList())
        {
            Negotiation talk = career.Open(row.PlayerId, false);
            if (talk == null || (!talk.Free && !talk.ProposePrice(PriceOffer.Fair).Ok)
                || !talk.ProposeWage(talk.PreviewAnswer(WageOffer.Fair).Yes ? WageOffer.Fair : WageOffer.Raise).Ok
                || !talk.Sign().Ok)
            {
                continue;
            }
            signed++;
            result.Signings++;
            break;
        }
    }
}
