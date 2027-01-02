// The table of a division and its eight tiebreaks (docs/design/season.md, "Classificação"; the recursive order of
// crates/core/src/competitions/league.rs).
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    internal static class Standings
    {
        // points, wins, goal difference, goals for, head to head, fewest reds, fewest yellows, lot
        private const int HeadToHead = 4;
        private const int Lot = 7;

        private sealed class Line
        {
            public TableRow Row;
            public int Reds, Yellows;
            public uint Draw;
        }

        /// <param name="clubs">Ascending ids: the lot draws one number for each in this order.</param>
        public static List<TableRow> Build(IReadOnlyList<int> clubs, IReadOnlyList<Fixture> fixtures, ChaCha8Rng lot)
        {
            var lines = new SortedDictionary<int, Line>();
            foreach (int id in clubs)
            {
                lines.Add(id, new Line { Row = new TableRow { ClubId = id } });
            }
            foreach (Line line in lines.Values)
            {
                line.Draw = lot.NextU32();
            }
            foreach (Fixture f in fixtures)
            {
                if (!f.Played)
                {
                    continue;
                }
                Add(lines[f.Home], f.HomeGoals, f.AwayGoals, f.HomeReds, f.HomeYellows);
                Add(lines[f.Away], f.AwayGoals, f.HomeGoals, f.AwayReds, f.AwayYellows);
            }
            var ordered = Order(new List<Line>(lines.Values), 0, fixtures);
            var table = new List<TableRow>(ordered.Count);
            foreach (Line line in ordered)
            {
                line.Row.Position = table.Count + 1;
                table.Add(line.Row);
            }
            return table;
        }

        private static void Add(Line line, int goalsFor, int goalsAgainst, int reds, int yellows)
        {
            TableRow row = line.Row;
            row.Played++;
            row.GoalsFor += goalsFor;
            row.GoalsAgainst += goalsAgainst;
            row.Wins += goalsFor > goalsAgainst ? 1 : 0;
            row.Draws += goalsFor == goalsAgainst ? 1 : 0;
            row.Losses += goalsFor < goalsAgainst ? 1 : 0;
            row.Points = 3 * row.Wins + row.Draws;
            line.Reds += reds;
            line.Yellows += yellows;
        }

        /// <summary>Orders a tied group by one criterion and goes down into what is still tied with the next.</summary>
        private static List<Line> Order(List<Line> group, int criterion, IReadOnlyList<Fixture> fixtures)
        {
            if (group.Count <= 1 || criterion > Lot)
            {
                return group;
            }
            // head to head is a small table of the games among the tied clubs only
            Dictionary<int, (long, long, long)> among = criterion == HeadToHead ? Among(group, fixtures) : null;
            var keys = new List<((long, long, long) Key, Line Line)>(group.Count);
            foreach (Line line in group)
            {
                keys.Add((Key(line, criterion, among), line));
            }
            // greater first; the id settles what is left
            keys.Sort((a, b) => a.Key.Equals(b.Key) ? a.Line.Row.ClubId.CompareTo(b.Line.Row.ClubId) : b.Key.CompareTo(a.Key));
            var result = new List<Line>(group.Count);
            for (int start = 0, end; start < keys.Count; start = end)
            {
                var tied = new List<Line>();
                for (end = start; end < keys.Count && keys[end].Key.Equals(keys[start].Key); end++)
                {
                    tied.Add(keys[end].Line);
                }
                if (criterion == Lot - 1 && tied.Count > 1)
                {
                    foreach (Line line in tied)
                    {
                        // before the first game there is nothing to tell the person about
                        line.Row.ByLot = line.Row.Played > 0;
                    }
                }
                result.AddRange(Order(tied, criterion + 1, fixtures));
            }
            return result;
        }

        private static (long, long, long) Key(Line line, int criterion, Dictionary<int, (long, long, long)> among)
        {
            TableRow r = line.Row;
            switch (criterion)
            {
                case 0: return (r.Points, 0, 0);
                case 1: return (r.Wins, 0, 0);
                case 2: return (r.GoalsFor - r.GoalsAgainst, 0, 0);
                case 3: return (r.GoalsFor, 0, 0);
                case HeadToHead: return among[r.ClubId];
                case 5: return (-line.Reds, 0, 0);
                case 6: return (-line.Yellows, 0, 0);
                default: return (line.Draw, 0, 0);
            }
        }

        /// <summary>Points, goal difference and goals of each club in the games among the group.</summary>
        private static Dictionary<int, (long, long, long)> Among(List<Line> group, IReadOnlyList<Fixture> fixtures)
        {
            var among = new Dictionary<int, (long, long, long)>();
            foreach (Line line in group)
            {
                among.Add(line.Row.ClubId, (0, 0, 0));
            }
            void Add(int club, int goalsFor, int goalsAgainst)
            {
                (long points, long diff, long goals) = among[club];
                points += goalsFor > goalsAgainst ? 3 : goalsFor == goalsAgainst ? 1 : 0;
                among[club] = (points, diff + goalsFor - goalsAgainst, goals + goalsFor);
            }
            foreach (Fixture f in fixtures)
            {
                if (f.Played && among.ContainsKey(f.Home) && among.ContainsKey(f.Away))
                {
                    Add(f.Home, f.HomeGoals, f.AwayGoals);
                    Add(f.Away, f.AwayGoals, f.HomeGoals);
                }
            }
            return among;
        }
    }
}
