// The balance tool: two pilots play whole seasons through the public Career API, and every measure of "Faixas de
// equilíbrio" (docs/design/season.md) comes out as OK or FORA. The same arguments give the same numbers.
//   dotnet run -c Release --project tools/dotnet/Balance -- --seasons 200 --seed 1 --level 3 [--pilot careful]
//   [--csv FILE] [--posture Ofensiva]
//   dotnet run -c Release --project tools/dotnet/Balance -- --matrix --matches 10000 --seed 1
//   dotnet run -c Release --project tools/dotnet/Balance -- --market --years 10 --seeds 20 --level 3 [--pilot flipper]
//   dotnet run -c Release --project tools/dotnet/Balance -- --club --years 20 --seeds 20 --level 3 (--market has E06 on; --no-club)
//   dotnet run -c Release --project tools/dotnet/Balance -- --career --years 10 --seeds 20 --level 1|3 (CareerRun.cs)
//   dotnet run -c Release --project tools/dotnet/Balance -- --cups --matches 10000 --seed 1 | --cups --seasons 200 --level 3
// --matrix measures the tactics and --market the market (MarketRun.cs) instead. --no-plan leaves tactics.json out of either mode: the old engine.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using UaiFoot.Core;

CultureInfo.DefaultThreadCurrentCulture = CultureInfo.DefaultThreadCurrentUICulture = CultureInfo.InvariantCulture;
CultureInfo.CurrentCulture = CultureInfo.InvariantCulture;

const int LateMinute = 70;
int seasons = 200, level = 3;
ulong seed = 1;
string only = null, csv = null;
Posture? posture = null;
int perCell = 10000;
// the two switches take no value
bool matrix = args.Contains("--matrix"), noPlan = args.Contains("--no-plan"), market = args.Contains("--market"), club = args.Contains("--club"), noClub = args.Contains("--no-club"), cups = args.Contains("--cups"), career = args.Contains("--career");
// --cups takes the table of ties or whole years, by which of the two counts was asked for
bool ties = args.Contains("--matches");
int years = 10, seeds = 20;
args = args.Where(a => a != "--matrix" && a != "--no-plan" && a != "--market" && a != "--cups" && a != "--club" && a != "--no-club" && a != "--career").ToArray();
for (int i = 0; i + 1 < args.Length; i += 2)
{
    string value = args[i + 1];
    switch (args[i])
    {
        case "--years": years = int.Parse(value); break;
        case "--seeds": seeds = int.Parse(value); break;
        case "--seasons": seasons = int.Parse(value); break;
        case "--seed": seed = ulong.Parse(value); break;
        case "--level": level = int.Parse(value); break;
        case "--pilot": only = value; break;
        case "--csv": csv = value; break;
        case "--posture": posture = Enum.Parse<Posture>(value, true); break;
        case "--matches": perCell = int.Parse(value); break;
        default: Console.Error.WriteLine("Unknown argument: " + args[i]); return 2;
    }
}
if (args.Length % 2 != 0 || level < 1 || level > 3 || seasons < 1 || years < 1 || seeds < 1
    || (only != null && only != "careful" && only != "careless" && !(market && only == "flipper") && !(club && (only == "builder" || only == "buyer"))))
{
    Console.Error.WriteLine("Usage: --seasons N --seed S --level 1|2|3 [--pilot careful|careless] [--csv FILE] [--posture P]"
        + " | --matrix --matches N --seed S | --market --years N --seeds S --level L | --cups --matches N --seed S | --cups --seasons N --level L; --no-plan in all");
    return 2;
}
if (career)
{
    return CareerRun.Measure(Load(!noPlan, true, true), years, seeds, seed, level);
}
if (club)
{
    return ClubRun.Measure(Load(!noPlan, true), years, seeds, seed, level, only);
}
if (market)
{
    // E04 is measured again with the club of E06 on, unless asked otherwise
    return MarketRun.Measure(Load(!noPlan, !noClub), years, seeds, seed, level, only);
}
if (cups)
{
    return ties ? CupRun.Matches(Load(!noPlan), perCell, seed) : CupRun.Seasons(Load(!noPlan), seasons, seed, level);
}
if (matrix)
{
    return Matrix.Run(Load(!noPlan), perCell, seed);
}

SeasonContent content = Load(!noPlan);
int[] clubs = content.Divisions[level - 1].ClubIds;
List<int> ranked = clubs.OrderByDescending(c => content.Base.GetClub(c).Strength).ThenBy(c => c).ToList();

string[] pilots = only == null ? new[] { "careful", "careless" } : new[] { only };
var results = new Dictionary<string, Result[]>();
foreach (string pilot in pilots)
{
    var runs = new Result[seasons];
    // each season is its own career with its own copy of the data, so the order they run in changes nothing
    Parallel.For(0, seasons, i =>
        runs[i] = Play(content, seed + (ulong)i, level, clubs[i % clubs.Length], pilot == "careful", posture, !noPlan));
    results.Add(pilot, runs);
}

if (csv != null)
{
    var lines = new List<string> { "pilot,seed,club,strengthRank,points,games,sacked,injuries,suspensions,decisions,champion,fourth,seventeenth,goals,matches,morale,championRank" };
    foreach (string pilot in pilots)
    {
        Result[] runs = results[pilot];
        for (int i = 0; i < runs.Length; i++)
        {
            Result r = runs[i];
            lines.Add(string.Join(",", pilot, seed + (ulong)i, r.Club, ranked.IndexOf(r.Club) + 1, r.Points, r.Games, r.Sacked ? 1 : 0,
                r.MyInjuries, r.MySuspensions, r.Decisions, r.ChampionPoints, r.FourthPoints, r.SeventeenthPoints, r.Goals,
                r.Matches, r.MoraleEnd.ToString("0.0"), ranked.IndexOf(r.Champion) + 1));
        }
    }
    File.WriteAllLines(csv, lines);
}

List<Result> all = pilots.SelectMany(p => results[p]).ToList();
bool failed = false;

void Line(string name, double value, string format, double min, double max)
{
    bool ok = value >= min && value <= max;
    failed |= !ok;
    Console.WriteLine($"{name,-44} {value.ToString(format),8}   [{min.ToString(format)} a {max.ToString(format)}]   {(ok ? "OK" : "FORA")}");
}

Console.WriteLine($"Série {"ABC"[level - 1]}, {seasons} temporadas por piloto, seed {seed}");
double matches = all.Sum(r => r.Matches);
Line("Gols por partida", all.Sum(r => r.Goals) / matches, "0.00", 2.6, 3.5);
Line("Vitória do mandante, %", 100 * all.Sum(r => r.HomeWins) / matches, "0.0", 42, 50);
Line("Empates, %", 100 * all.Sum(r => r.Draws) / matches, "0.0", 20, 28);
Line("Pontos do campeão", all.Average(r => r.ChampionPoints), "0.0", 36, 44);
Line("Pontos do 4º", all.Average(r => r.FourthPoints), "0.0", 30, 35);
Line("Pontos do 17º", all.Average(r => r.SeventeenthPoints), "0.0", 17, 22);
if (level == 3)
{
    // clubs tied with the fifth count too: in Série C seven of them share its strength, and the id says nothing
    int fifth = content.Base.GetClub(ranked[4]).Strength;
    Line("Campeão entre os 5 mais fortes, %",
        100 * all.Average(r => content.Base.GetClub(r.Champion).Strength >= fifth ? 1.0 : 0), "0.0", 60, 85);
}
// of the league rounds: the cups bring more matches, and so more injuries, on top of the band
Line("Lesões por clube na liga", all.Average(r => r.InjuriesPerClub), "0.0", 4, 9);
Console.WriteLine($"    com os dias de copa de quem joga: {all.Average(r => r.InjuriesPerClub + r.CupInjuries / (double)clubs.Length):0.0}");
Line("Suspensões por clube", all.Average(r => r.SuspensionsPerClub), "0.0", 8, 18);
Line("Clube com 14+ disponíveis, % dos dias", 100 * (1 - all.Sum(r => r.ShortDays) / (double)all.Sum(r => r.ClubDays)), "0.00", 99, 100);

foreach (string pilot in pilots)
{
    Result[] runs = results[pilot];
    bool careful = pilot == "careful";
    string name = careful ? "cuidadoso" : "descuidado";
    Line($"Demissão no piloto {name}, %", 100 * runs.Average(r => r.Sacked ? 1.0 : 0), "0.0", careful ? 3 : 12, careful ? 10 : 30);
    var byStrength = new[] { (1, 7), (8, 13), (14, 20) }
        .Select(band => runs.Where(r => ranked.IndexOf(r.Club) + 1 >= band.Item1 && ranked.IndexOf(r.Club) + 1 <= band.Item2).ToList())
        .Select(band => band.Count == 0 ? 0 : 100 * band.Average(r => r.Sacked ? 1.0 : 0)).ToArray();
    Line($"  maior demissão por força ({name}), %", byStrength.Max(), "0.0", 0, 40);
    Console.WriteLine($"    demissão: fortes {byStrength[0]:0}%, médios {byStrength[1]:0}%, fracos {byStrength[2]:0}%"
        + $" (no meio do ano: {string.Join(", ", new[] { (1, 7), (8, 13), (14, 20) }.Select(band => Share(runs, ranked, band, r => r.SackedMidSeason).ToString("0") + "%"))})");
}
// a couple of points of slack: each band has only a third of the seasons
Line("Demissão: fortes menos fracos, pontos", Share(all, ranked, (1, 7), r => r.Sacked) - Share(all, ranked, (14, 20), r => r.Sacked),
    "0.0", -100, 3);
if (pilots.Length == 2)
{
    // tactics are what lets the careful coach pull away
    Line("Pontos a mais do cuidadoso", Points(results["careful"]) - Points(results["careless"]), "0.0", noPlan ? 2 : 3, noPlan ? 6 : 8);
}

Console.WriteLine();
foreach (string pilot in pilots)
{
    Result[] runs = results[pilot];
    Console.WriteLine($"Piloto {pilot}: {Points(runs):0.0} pontos em 19 jogos, {100 * runs.Average(r => r.Sacked ? 1.0 : 0):0.0}% demitidos ({100 * runs.Average(r => r.SackedMidSeason ? 1.0 : 0):0.0}% no meio do ano), "
        + $"{runs.Average(r => r.MyInjuries):0.0} lesões, {runs.Average(r => r.MySuspensions):0.0} suspensões, "
        + $"campeão em {100 * runs.Average(r => r.Champion == r.Club ? 1.0 : 0):0}%, "
        + $"{runs.Average(r => r.Decisions):0.0} decisões ({runs.Where(r => !r.Sacked).Select(r => r.Decisions).DefaultIfEmpty().Min()} a "
        + $"{runs.Max(r => r.Decisions)}), moral {runs.Average(r => r.MoraleHalf):0.0} na metade e {runs.Average(r => r.MoraleEnd):0.0} no fim");
}
Console.WriteLine($"Moral dos outros clubes no fim: {all.Average(r => r.OthersMorale):0.0} (começa em {content.Tuning.MoraleStart})");
return failed ? 1 : 0;

static double Share(IEnumerable<Result> runs, List<int> ranked, (int From, int To) band, Func<Result, bool> what)
{
    List<Result> inBand = runs.Where(r => ranked.IndexOf(r.Club) + 1 >= band.From && ranked.IndexOf(r.Club) + 1 <= band.To).ToList();
    return inBand.Count == 0 ? 0 : 100.0 * inBand.Count(what) / inBand.Count;
}

// per 19 games: a coach sacked half way is not charged for the games he did not get
static double Points(Result[] runs) => runs.Average(r => r.Games == 0 ? 0 : r.Points * 19.0 / r.Games);

static SeasonContent Load(bool plan, bool withClub = false, bool everything = false)
{
    foreach (string start in new[] { Directory.GetCurrentDirectory(), AppContext.BaseDirectory })
    {
        for (var dir = new DirectoryInfo(start); dir != null; dir = dir.Parent)
        {
            string data = Path.Combine(dir.FullName, "Assets", "UaiFoot", "Resources", "Data");
            if (Directory.Exists(data))
            {
                string Read(string name) => File.ReadAllText(Path.Combine(data, name));
                return SeasonContent.Parse(Read("friendly.json"), Read("season.json"), Read("events.json"), Read("season-tuning.json"),
                    plan ? Read("tactics.json") : null, Read("market.json"), Read("cups.json"), withClub ? Read("club.json") : null,
                    everything ? Read("continental.json") : null, everything ? Read("career.json") : null);
            }
        }
    }
    throw new DirectoryNotFoundException("Assets/UaiFoot/Resources/Data");
}

// ---- one season ----

static Result Play(SeasonContent content, ulong seed, int level, int clubId, bool careful, Posture? posture, bool plan)
{
    Career career = Career.Start(content, seed, "Piloto", clubId);
    var random = new Random(unchecked((int)seed * 31 + 7));
    var result = new Result { Club = clubId };
    int[] division = content.Divisions[level - 1].ClubIds;
    var seen = new HashSet<int>();
    bool firstJob = true;
    int rounds = 0;

    for (int day = 0; career.State.Phase != CareerPhase.SeasonOver; day++)
    {
        if (day > 400)
        {
            throw new InvalidOperationException("The season does not end, seed " + seed);
        }
        if (career.State.Phase == CareerPhase.Unemployed)
        {
            firstJob = false;
            career.AcceptOffer(career.Offers[0].ClubId);
        }
        AdvanceStop stop = career.AdvanceDay();

        foreach (InboxItem item in career.OpenDecisions.ToList())
        {
            if (firstJob && seen.Add(item.Id))
            {
                result.Decisions++;
            }
            EventDef def = content.FindEvent(item.EventId);
            career.Decide(item.Id, careful ? Best(def) : random.Next(def.Options.Length));
        }
        if (stop != AdvanceStop.MatchDay)
        {
            continue;
        }

        foreach (int club in division)
        {
            result.ClubDays++;
            if (career.Squad(club).Count(career.IsAvailable) < content.Tuning.MinAvailable)
            {
                result.ShortDays++;
            }
        }
        LineupChoice usual = career.State.Lineup;
        Fixture today = career.NextFixture;
        bool cup = today.Cup != Cup.None;
        Posture wanted = posture ?? usual.Posture;
        // the careful pilot reads the report: the approach first, then the posture that goes with it
        Approach? approach = careful && plan ? BestApproach(career) : null;
        if (approach != null && posture == null)
        {
            wanted = PostureFor(career, approach.Value);
        }
        if (careful || wanted != usual.Posture || !career.CheckLineup(usual).Ok)
        {
            LineupChoice choice = career.AutoLineup(usual.Formation, wanted);
            choice.Approach = approach ?? choice.Approach;
            if (careful && CupRun.WorthResting(career, today))
            {
                LineupChoice reserves = CupRun.Rest(career, choice);
                choice = career.CheckLineup(reserves).Ok ? reserves : choice;
            }
            LineupCheck check = career.SetLineup(choice);
            if (!check.Ok)
            {
                throw new InvalidOperationException(string.Join(" ", check.Problems));
            }
        }

        var before = career.State.Players.ToDictionary(p => p.Id, p => (p.InjuredUntil, p.Suspended));
        FriendlyMatch match = career.CreateUserMatch();
        int side = career.NextFixture.Home == career.State.ClubId ? 0 : 1;
        while (!match.Finished)
        {
            match.Step();
            // late on, the careful coach holds a win and goes after a defeat
            int lead = match.Score(side) - match.Score(1 - side);
            if (careful && plan && posture == null && match.Clock.Minute >= LateMinute && lead != 0)
            {
                Posture late = lead > 0 ? Posture.Retranca : Posture.TudoAoAtaque;
                if (!match.Finished && match.Posture(side) != late)
                {
                    match.ChangePosture(late);
                }
            }
        }
        career.FinishUserMatch(match);
        while (career.SimulateNext())
        {
        }
        bool wasFirst = firstJob;
        RoundReport report = career.CloseRound();
        rounds += cup ? 0 : 1;

        // and spends the week on the group when it is down, else on the way to play the next one
        if (careful && plan && career.State.Phase == CareerPhase.InSeason && career.NextFixture != null)
        {
            Focus focus = Morale(career, content, career.State.ClubId) < content.Tuning.MoraleTarget - 5 ? Focus.Rest : Focus.Tactical;
            career.SetFocus(focus, BestApproach(career));
        }

        int mine = wasFirst ? clubId : -1;
        foreach (int club in division)
        {
            foreach (int id in career.Squad(club))
            {
                PlayerState p = career.Player(id);
                bool hurt = p.InjuredUntil > before[id].InjuredUntil;
                // one is served before a new ban is added, so a second ban in a row shows as the same number
                bool banned = p.Suspended > Math.Max(0, before[id].Suspended - 1);
                result.Injuries += hurt && !cup ? 1 : 0;
                result.CupInjuries += hurt && cup ? 1 : 0;
                result.Suspensions += banned ? 1 : 0;
                result.MyInjuries += hurt && !cup && club == mine ? 1 : 0;
                result.MySuspensions += banned && club == mine ? 1 : 0;
            }
        }
        if (wasFirst && !cup)
        {
            result.Games++;
            result.Points = career.Table(level).First(r => r.ClubId == clubId).Points;
        }
        if (rounds == 10 && !cup)
        {
            result.MoraleHalf = Morale(career, content, clubId);
        }
        if (report.Stop == AdvanceStop.Sacked && wasFirst)
        {
            result.Sacked = true;
        }
    }

    result.SackedMidSeason = result.Sacked;
    result.Sacked |= career.State.History[0].Sacked;
    result.MoraleEnd = Morale(career, content, clubId);
    result.OthersMorale = division.Where(c => c != clubId).Average(c => Morale(career, content, c));
    result.InjuriesPerClub = result.Injuries / (double)division.Length;
    result.SuspensionsPerClub = result.Suspensions / (double)division.Length;

    IReadOnlyList<TableRow> table = career.Table(level);
    result.Champion = table[0].ClubId;
    result.ChampionPoints = table[0].Points;
    result.FourthPoints = table[3].Points;
    result.SeventeenthPoints = table[16].Points;
    foreach (Fixture f in career.State.Divisions[level - 1].Fixtures)
    {
        result.Matches++;
        result.Goals += f.HomeGoals + f.AwayGoals;
        result.HomeWins += f.HomeGoals > f.AwayGoals ? 1 : 0;
        result.Draws += f.HomeGoals == f.AwayGoals ? 1 : 0;
    }
    return result;
}

static int OpponentOf(Career career) =>
    career.NextFixture.Home == career.State.ClubId ? career.NextFixture.Away : career.NextFixture.Home;

static Approach BestApproach(Career career)
{
    int opponent = OpponentOf(career);
    return Enum.GetValues<Approach>().OrderByDescending(a =>
    {
        (int ours, int theirs) = career.PreviewChances(opponent, a, Posture.Equilibrada);
        return ours - theirs;
    }).ThenBy(a => a).First();
}

// the table of docs/design/tactics.md: by who is stronger and who wins the duel
static Posture PostureFor(Career career, Approach mine)
{
    ScoutReport report = career.Scout(OpponentOf(career));
    DuelResult duel = Approaches.Duel(mine, report.Main);
    if (report.Gap <= -3)
    {
        return Posture.Ofensiva;
    }
    if (duel == DuelResult.Won)
    {
        return Posture.Equilibrada;
    }
    return report.Gap < 3 ? Posture.Ofensiva : duel == DuelResult.Even ? Posture.Defensiva : Posture.Retranca;
}

static double Morale(Career career, SeasonContent content, int club) =>
    career.Squad(club).Average(id => career.Player(id).Morale);

// the careful pilot: the biggest expected Board + Crowd + 3 x Squad + Player / 2 + FitAll + Team
static int Best(EventDef def)
{
    int best = 0;
    double most = double.MinValue;
    for (int i = 0; i < def.Options.Length; i++)
    {
        double expected = 0;
        foreach (EventOutcome outcome in def.Options[i].Outcomes)
        {
            double sum = 0;
            foreach (EventEffect e in outcome.Effects)
            {
                sum += e.Kind switch
                {
                    "Board" or "Crowd" or "FitAll" or "Team" => e.Amount,
                    "Squad" => 3 * e.Amount,
                    "Player" => e.Amount / 2.0,
                    _ => 0,
                };
            }
            expected += outcome.Chance * sum;
        }
        if (expected > most)
        {
            most = expected;
            best = i;
        }
    }
    return best;
}

internal sealed class Result
{
    public int CupInjuries, Club, Points, Games, Decisions, MyInjuries, MySuspensions, Injuries, Suspensions, ClubDays, ShortDays;
    public int Champion, ChampionPoints, FourthPoints, SeventeenthPoints, Matches, Goals, HomeWins, Draws;
    public double MoraleHalf, MoraleEnd, OthersMorale, InjuriesPerClub, SuspensionsPerClub;
    public bool Sacked, SackedMidSeason;
}
