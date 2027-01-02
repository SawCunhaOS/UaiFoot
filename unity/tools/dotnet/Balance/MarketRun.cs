// The market over many years (docs/design/market.md, "Medidas"): three pilots trade through the public Career API.
//   dotnet run -c Release --project tools/dotnet/Balance -- --market --years 10 --seeds 20 --level 3 [--pilot careful]
using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading.Tasks;
using UaiFoot.Core;

internal static class MarketRun
{
    private static readonly string[] Pilots = { "careful", "careless", "flipper" };
    private const int SigningsPerWindow = 3;

    internal sealed class Run
    {
        public int Broken, RedDays, ClubDays, UserSignings, UserSales;
        public List<int> Windows = new();
        public double StrengthStart, StrengthEnd, AgeEnd, PointsPerYear, CashFirstYear, RedWorst;
        public long CashEnd;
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
            Console.WriteLine($"{name,-48} {value.ToString(format),8}   [{min.ToString(format)} a {max.ToString(format)}]   {(ok ? "OK" : "FORA")}");
        }

        List<Run> all = results.Values.SelectMany(r => r).ToList();
        Console.WriteLine($"Mercado: Série {"ABC"[level - 1]}, {seeds} seeds x {years} anos, seed {seed}");
        Line("Dias com clube fora de 18 a 30 ou sem goleiro", all.Sum(r => r.Broken), "0", 0, 0);
        Line("Clubes no vermelho ao mesmo tempo, % (média)", 100.0 * all.Sum(r => r.RedDays) / all.Sum(r => r.ClubDays), "0.0", 3, 15);
        Console.WriteLine($"    pior dia: {all.Max(r => r.RedWorst):0}%");
        List<int> windows = all.SelectMany(r => r.Windows).ToList();
        Line("Negócios por janela (média)", windows.Average(), "0.0", 25, 80);
        Console.WriteLine($"    de {windows.Min()} a {windows.Max()}; {100.0 * windows.Count(w => w < 25 || w > 80) / windows.Count:0}% das janelas fora");
        Line("Força média da Série A, mudança", all.Average(r => r.StrengthEnd - r.StrengthStart), "0.0", -2, 2);
        Line("Idade média dos elencos no fim", all.Average(r => r.AgeEnd), "0.0", 25, 28);
        if (results.ContainsKey("careful") && results.ContainsKey("careless"))
        {
            Line("Pontos a mais de quem contrata com cuidado",
                results["careful"].Average(r => r.PointsPerYear) - results["careless"].Average(r => r.PointsPerYear), "0.0", 3, 8);
        }
        if (results.TryGetValue("flipper", out Run[] flip))
        {
            Line("Quem só revende: caixa no 1º ano, vezes", flip.Average(r => r.CashFirstYear), "0.00", 0, 1.3);
        }
        foreach (string pilot in pilots)
        {
            Run[] runs = results[pilot];
            Console.WriteLine($"Piloto {pilot}: {runs.Average(r => r.PointsPerYear):0.0} pontos por ano, caixa x{runs.Average(r => r.CashFirstYear):0.00} no 1º ano, "
                + $"{runs.Average(r => r.CashEnd):0} mil no fim, {runs.Average(r => r.UserSignings) / years:0.0} contratações e {runs.Average(r => r.UserSales) / years:0.0} vendas por ano");
        }
        return failed ? 1 : 0;
    }

    private static Run Play(SeasonContent content, ulong seed, int clubId, string pilot, int years)
    {
        Career career = Career.Start(content, seed, "Piloto", clubId);
        var result = new Run { StrengthStart = TopStrength(career) };
        var random = new Random(unchecked((int)seed * 31 + 7));
        var seen = new HashSet<Deal>();
        int startCash = career.Cash, signedThisWindow = 0, points = 0;
        bool open = false;

        for (int year = 0; year < years; year++)
        {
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
                // with E06 on, the money of the sponsor with a goal is part of the cash
                int sponsor = career.State.SponsorOffers.FindIndex(o => o.Kind == SponsorKind.Goal);
                if (career.State.Sponsor == null && sponsor >= 0)
                {
                    career.SignSponsor(sponsor);
                }
                if (career.Window.Open)
                {
                    if (!open)
                    {
                        result.Windows.Add(0);
                        signedThisWindow = 0;
                    }
                }
                open = career.Window.Open;
                Trade(career, pilot, random, result, ref signedThisWindow);
                foreach (Deal deal in career.State.Deals)
                {
                    if (seen.Add(deal) && open && result.Windows.Count > 0
                        && (deal.Kind == DealKind.Transfer || deal.Kind == DealKind.Loan || deal.Kind == DealKind.Free))
                    {
                        result.Windows[^1]++;
                    }
                }
                foreach (InboxItem item in career.OpenDecisions.ToList())
                {
                    EventDef def = content.FindEvent(item.EventId);
                    career.Decide(item.Id, pilot == "careless" ? random.Next(def.Options.Length)
                        : Array.FindIndex(def.Options, o => o.IsDefault));
                }
                if (stop == AdvanceStop.MatchDay)
                {
                    PlayRound(career);
                    Count(career, result);
                }
            }
            int level = Array.FindIndex(career.State.Divisions, d => d.ClubIds.Contains(career.State.ClubId)) + 1;
            if (level > 0)
            {
                points += career.Table(level).First(r => r.ClubId == career.State.ClubId).Points;
            }
            if (year == 0)
            {
                result.CashFirstYear = startCash > 0 ? career.Cash / (double)startCash : 0;
            }
            if (year == years - 1)
            {
                result.StrengthEnd = TopStrength(career);
                result.AgeEnd = career.State.Clubs.Average(c => career.Squad(c.Id).Average(id => career.Age(id)));
                result.CashEnd = career.Cash;
                break;
            }
            // sacked at the end of the year: the next job first
            if (career.State.ClubId < 0)
            {
                career.AcceptOffer(career.Offers[0].ClubId);
            }
            career.StartNextSeason();
        }
        result.PointsPerYear = points / (double)years;
        return result;
    }

    private static double TopStrength(Career career) => career.State.Divisions[0].ClubIds.Average(career.Strength);

    private static void Count(Career career, Run result)
    {
        int red = 0, clubs = 0;
        bool broken = false;
        foreach (DivisionState division in career.State.Divisions)
        {
            foreach (int id in division.ClubIds)
            {
                clubs++;
                red += career.State.Clubs.First(c => c.Id == id).Cash < 0 ? 1 : 0;
                IReadOnlyList<int> squad = career.Squad(id);
                int keepers = squad.Count(p => career.Data.GetPlayer(p).NaturalPosition == Position.Gol);
                if (squad.Count < 18 || squad.Count > 30 || keepers < 2)
                {
                    broken = true;
                }
            }
        }
        result.RedDays += red;
        result.ClubDays += clubs;
        result.RedWorst = Math.Max(result.RedWorst, 100.0 * red / clubs);
        result.Broken += broken ? 1 : 0;
    }

    internal static void PlayRound(Career career)
    {
        LineupChoice usual = career.State.Lineup;
        LineupChoice choice = career.AutoLineup(usual.Formation, usual.Posture);
        LineupCheck check = career.SetLineup(choice);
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

    internal static void Trade(Career career, string pilot, Random random, Run result, ref int signed)
    {
        foreach (Bid bid in career.OpenBids.ToList())
        {
            bool starter = career.State.Lineup.Starters.Any(s => s.PlayerId == bid.PlayerId);
            // the reseller only sells what it bought to resell
            bool sell = (pilot == "flipper" && career.Player(bid.PlayerId).PaidPrice > 0) || bid.Rescue
                || (pilot == "careless" ? random.Next(2) == 0 : pilot == "careful" && !starter && career.Squad(career.State.ClubId).Count > 22);
            if (career.AnswerBid(bid.Id, sell ? BidAnswer.Accept : BidAnswer.Refuse).Ok && sell)
            {
                result.UserSales++;
            }
        }
        if (!career.Window.Open)
        {
            return;
        }
        if (pilot == "careful")
        {
            foreach (int id in career.State.Lineup.Starters.Select(s => s.PlayerId).Where(id => id >= 0).ToList())
            {
                if (career.Player(id).ContractYear <= career.State.Year)
                {
                    // the cheaper contract first
                    if (!career.Renew(id, false).Ok)
                    {
                        career.Renew(id, true);
                    }
                }
            }
        }
        // one look a day is what a person does
        if (signed >= (pilot == "flipper" ? 10 : SigningsPerWindow))
        {
            return;
        }
        List<MarketRow> rows = career.Search(new MarketFilter { Affordable = true })
            .Where(r => !r.DoorClosed).ToList();
        if (pilot == "careful")
        {
            // who most improves the eleven for each thousand of price and a year of wages
            var weakest = new Dictionary<Position, int>();
            foreach (SlotChoice slot in career.State.Lineup.Starters)
            {
                if (slot.PlayerId >= 0)
                {
                    Position position = career.Data.GetPlayer(slot.PlayerId).NaturalPosition;
                    int strength = career.StrengthOf(slot.PlayerId);
                    weakest[position] = weakest.TryGetValue(position, out int low) ? Math.Min(low, strength) : strength;
                }
            }
            int Gain(MarketRow r) => weakest.TryGetValue(career.Data.GetPlayer(r.PlayerId).NaturalPosition, out int low)
                ? r.Strength - low : 0;
            rows = rows.Where(r => Gain(r) >= 2 && r.Age <= 31)
                .OrderByDescending(r => Gain(r) * 100000.0 / (r.Asking + 19 * r.Wage + 1))
                .Take(3).ToList();
        }
        else if (rows.Count > 0)
        {
            rows = new List<MarketRow> { rows[random.Next(rows.Count)] };
        }
        foreach (MarketRow row in rows)
        {
            Negotiation talk = career.Open(row.PlayerId, false);
            if (talk == null || (!talk.Free
                && !talk.ProposePrice(pilot == "flipper" ? PriceOffer.Bargain : PriceOffer.Fair).Ok))
            {
                continue;
            }
            if (!talk.ProposeWage(talk.PreviewAnswer(WageOffer.Fair).Yes ? WageOffer.Fair : WageOffer.Raise).Ok
                || !talk.Sign().Ok)
            {
                continue;
            }
            signed++;
            result.UserSignings++;
            if (pilot == "flipper")
            {
                career.List(row.PlayerId, true);
            }
            break;
        }
    }
}
