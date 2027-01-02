// The matrix of tactics (docs/technical/tactics.md, "Ferramenta: modo de matriz"): the same pairs of real clubs and
// the same seeds in every cell of a row, so only what the cell changes moves the number. Measures of
// docs/design/tactics.md, "Como medir", come out as OK or FORA.
using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using UaiFoot.Core;

internal static class Matrix
{
    private const int MineRehearsal = 80, TheirRehearsal = 70, RawRehearsal = 30, TournamentRehearsal = 70;
    // ShortPassing beats LongBall and loses to HighPress
    private const Approach Mine = Approach.ShortPassing;

    private static readonly int[] Gaps = { -6, -4, -2, 0, 2, 4, 6 };
    private static readonly (string Name, Approach Theirs)[] Duels =
        { ("ganha", Approach.LongBall), ("igual", Approach.ShortPassing), ("perde", Approach.HighPress) };
    private static readonly (string Name, int From, int Mine, int Theirs)[] Scores =
    {
        ("perdendo por 1 aos 60", 60, 0, 1), ("perdendo por 1 aos 70", 70, 0, 1), ("perdendo por 1 aos 80", 80, 0, 1),
        ("empatando aos 70", 70, 0, 0), ("ganhando por 1 aos 70", 70, 1, 0),
    };
    private static readonly string[] PostureNames = { "Retranca", "Defensiva", "Equilibrada", "Ofensiva", "Tudo" };

    private sealed class Cell
    {
        public Approach Mine, Theirs;
        public int MyRehearsal = MineRehearsal, TheirRehearsal = Matrix.TheirRehearsal;
        public Posture Posture = Posture.Equilibrada;
        /// <summary>0 = from the kick-off.</summary>
        public int FromMinute, MyGoals, TheirGoals;
        /// <summary>The measured side also does as in the game, instead of holding a posture.</summary>
        public bool Free;
    }

    /// <param name="content">Without tactics.json this measures the old engine: no duel, postures on the sectors.</param>
    public static int Run(SeasonContent content, int matches, ulong seed)
    {
        bool plan = content.Base.Plan != null;
        var pairs = Pairs(content);
        var rows = new List<(string Name, double[] Points)>();
        bool failed = false;

        double[] ByPosture(List<(Club, Club)> clubs, Func<Posture, Cell> cell) =>
            Enumerable.Range(0, 5).Select(p => Play(content, clubs, matches, seed, cell((Posture)p)).Mine).ToArray();

        void Print(string name, double[] points)
        {
            int best = Array.IndexOf(points, points.Max());
            Console.WriteLine($"{name,-26}" + string.Concat(points.Select((v, i) => $"{v,8:0.00}{(i == best ? "*" : " "),-3}")));
            rows.Add((name, points));
        }

        Console.WriteLine($"{(plan ? "Com" : "Sem")} tactics.json, {matches} partidas por casa, seed {seed}. Pontos por jogo.");
        Console.WriteLine($"{"",-26}" + string.Concat(PostureNames.Select(n => $"{n,11}")));
        foreach (int gap in Gaps)
        {
            foreach (var duel in Duels)
            {
                // without the file the approach changes nothing
                if (!plan && duel.Name != "igual")
                {
                    continue;
                }
                Print($"{gap:+0;-0;0} {duel.Name}", ByPosture(pairs[gap], p => new Cell { Mine = Mine, Theirs = duel.Theirs, Posture = p }));
            }
        }
        foreach (var score in Scores)
        {
            Print(score.Name, ByPosture(pairs[0], p => new Cell
            {
                Mine = Mine, Theirs = Mine, Posture = p, FromMinute = score.From, MyGoals = score.Mine, TheirGoals = score.Theirs,
            }));
        }
        if (!plan)
        {
            return 0;
        }

        // ---- the approaches against each other, equal clubs and equal rehearsal, both sides left to the game ----
        Console.WriteLine();
        Console.WriteLine("Torneio dos jeitos (linha contra coluna), postura da máquina nos dois, ensaio igual, pontos por jogo:");
        var approaches = (Approach[])Enum.GetValues(typeof(Approach));
        Console.WriteLine($"{"",-16}" + string.Concat(approaches.Select(a => $"{a,15}")) + "   % dos pontos contra os outros");
        var shares = new double[approaches.Length];
        foreach (Approach a in approaches)
        {
            var line = new double[approaches.Length];
            double won = 0, lost = 0;
            foreach (Approach b in approaches)
            {
                (double mine, double theirs) = Play(content, pairs[0], matches, seed,
                    new Cell { Mine = a, Theirs = b, MyRehearsal = TournamentRehearsal, TheirRehearsal = TournamentRehearsal, Free = true });
                line[(int)b] = mine;
                if (a != b)
                {
                    won += mine;
                    lost += theirs;
                }
            }
            shares[(int)a] = 100 * won / (won + lost);
            Console.WriteLine($"{a,-16}" + string.Concat(line.Select(v => $"{v,15:0.00}")) + $"{shares[(int)a],10:0.0}");
        }

        double unrehearsed = Play(content, pairs[0], matches, seed,
            new Cell { Mine = Mine, Theirs = Approach.LongBall, MyRehearsal = RawRehearsal }).Mine;

        // ---- the bands ----
        void Line(string name, double value, string format, double min, double max)
        {
            bool ok = value >= min && value <= max;
            failed |= !ok;
            Console.WriteLine($"{name,-60} {value.ToString(format),7}   [{min.ToString(format)} a {max.ToString(format)}]   {(ok ? "OK" : "FORA")}");
        }

        double[] Row(string name) => rows.First(r => r.Name == name).Points;
        double right = Row("0 ganha")[(int)Posture.Equilibrada], wrong = Row("0 perde")[(int)Posture.Equilibrada],
            even = Row("0 igual")[(int)Posture.Equilibrada];
        int[] clearly = new int[5], best = new int[5];
        foreach (var row in rows)
        {
            int top = Array.IndexOf(row.Points, row.Points.Max());
            best[top]++;
            if (row.Points[top] - row.Points.Where((_, i) => i != top).Max() >= 0.02 - 1e-9)
            {
                clearly[top]++;
            }
        }

        Console.WriteLine();
        Line("Jeito certo menos errado, entre iguais, Equilibrada", right - wrong, "0.00", 0.20, 0.40);
        Line("Jeito com a menor parte dos pontos, %", shares.Min(), "0.0", 48, 52);
        Line("Jeito com a maior parte dos pontos, %", shares.Max(), "0.0", 48, 52);
        Line("Posturas que são a melhor em alguma casa por 0,02 ou mais", clearly.Count(n => n > 0), "0", 5, 5);
        Line($"Casas da postura que mais vence, % das {rows.Count}", 100.0 * best.Max() / rows.Count, "0", 0, 50);
        Line("Certo com ensaio 30 menos neutro com 80", unrehearsed - even, "0.00", -3, 0.08 - 1e-9);
        Console.WriteLine("Melhor por postura (casas, e por 0,02 ou mais): "
            + string.Join(", ", PostureNames.Select((n, i) => $"{n} {best[i]}/{clearly[i]}")));
        return failed ? 1 : 0;
    }

    /// <summary>Ordered pairs of the same division by strength difference, first less second.</summary>
    private static Dictionary<int, List<(Club, Club)>> Pairs(SeasonContent content)
    {
        var pairs = Gaps.ToDictionary(g => g, _ => new List<(Club, Club)>());
        foreach (DivisionInfo division in content.Divisions)
        {
            foreach (int a in division.ClubIds)
            {
                foreach (int b in division.ClubIds)
                {
                    Club first = content.Base.GetClub(a), second = content.Base.GetClub(b);
                    if (a != b && pairs.TryGetValue(first.Strength - second.Strength, out List<(Club, Club)> list))
                    {
                        list.Add((first, second));
                    }
                }
            }
        }
        return pairs;
    }

    /// <summary>Points per match of the measured club and of the other one; half of the matches at home.</summary>
    private static (double Mine, double Theirs) Play(SeasonContent content, List<(Club, Club)> pairs, int matches,
        ulong seed, Cell cell)
    {
        if (pairs.Count == 0)
        {
            throw new InvalidOperationException("No pair of clubs with that strength difference.");
        }
        int mine = 0, theirs = 0;
        Parallel.For(0, matches, i =>
        {
            // two matches in a row are the same pair, once at home and once away
            (Club me, Club other) = pairs[i / 2 % pairs.Count];
            int side = i & 1;
            (int a, int b) = PlayOne(content, me, other, side, i, seed + (ulong)i, cell);
            Interlocked.Add(ref mine, a > b ? 3 : a == b ? 1 : 0);
            Interlocked.Add(ref theirs, b > a ? 3 : a == b ? 1 : 0);
        });
        return (mine / (double)matches, theirs / (double)matches);
    }

    private static (int Mine, int Theirs) PlayOne(SeasonContent content, Club me, Club other, int side, int number,
        ulong seed, Cell cell)
    {
        FriendlyData data = content.Base;
        Club home = side == 0 ? me : other, away = side == 0 ? other : me;
        var input = new MatchInput
        {
            Match = number,
            Days = data.Date,
            Type = MatchType.Liga,
            Home = Copy(home.DefaultLineup),
            Away = Copy(away.DefaultLineup),
            Chaos = data.Chaos,
            Limit = SubstitutionLimit.Oficial,
            Referee = FriendlyMatch.ChooseReferee(data, seed, number),
            Tiebreak = TiebreakMode.None,
        };
        if (data.Plan != null)
        {
            var my = new SidePlan { Approach = cell.Mine, Main = cell.Mine, Rehearsal = cell.MyRehearsal };
            var their = new SidePlan { Approach = cell.Theirs, Main = cell.Theirs, Rehearsal = cell.TheirRehearsal };
            input.HomePlan = side == 0 ? my : their;
            input.AwayPlan = side == 0 ? their : my;
        }
        var match = new FriendlyMatch(data, input, seed, -1);
        Team[] teams = match.Live.State.Teams;

        // the other side does as in the game: a kick-off posture by strength, then the reaction to the score
        AsTheGame(data, teams[1 - side], other, me, home: side != 0);
        bool held = false;
        if (cell.Free)
        {
            AsTheGame(data, teams[side], me, other, home: side == 0);
        }
        else
        {
            Set(teams[side], cell.FromMinute > 0 ? Posture.Equilibrada : cell.Posture, data.Laws.PlayersOnPitch, reacts: false);
        }
        while (!match.Finished)
        {
            if (cell.FromMinute > 0 && !held && match.Phase == MatchPhase.SecondHalf && match.Clock.Minute >= cell.FromMinute)
            {
                teams[side].Goals = cell.MyGoals;
                teams[1 - side].Goals = cell.TheirGoals;
                Set(teams[side], cell.Posture, data.Laws.PlayersOnPitch, reacts: false);
                held = true;
            }
            match.Step();
        }
        return (match.Score(side), match.Score(1 - side));
    }

    private static void AsTheGame(FriendlyData data, Team team, Club club, Club opponent, bool home)
    {
        if (data.Plan != null)
        {
            int gap = club.Strength - opponent.Strength + (home ? data.Plan.AiHomeGap : -data.Plan.AiHomeGap);
            Set(team, data.Plan.AiPosture(gap), data.Laws.PlayersOnPitch, reacts: true);
        }
    }

    private static void Set(Team team, Posture posture, int maxOnPitch, bool reacts)
    {
        team.Tactic.ChangePosture(posture);
        team.Tactic.BasePosture = reacts ? posture : (Posture?)null;
        team.Recalculate(maxOnPitch);
    }

    private static Lineup Copy(Lineup l) => new Lineup
    {
        ClubId = l.ClubId,
        Formation = l.Formation,
        Posture = l.Posture,
        Starters = l.Starters,
        Bench = l.Bench,
        Tactic = l.Tactic?.Clone(),
    };
}
