// The Taça do Condor (docs/technical/career.md, "Taça do Condor no motor"): the places, the draw of four groups of
// four, the close of each of its days and the strength of the clubs from abroad.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const uint GroupDraw = 4;
        private const uint ContinentalHostDraw = 5;
        private const uint GroupLot = 6;
        private const int GroupSize = 4, GroupRounds = 3, SemiPhase = 4;
        private const string AbroadSlug = "ext-";

        // who plays it next year: from the old year's standing to BuildCups, never saved
        private int[] _places;
        // by the array of the data, so once per player
        private Dictionary<int[], int[]> _boosted;

        private ContinentalRules Continent => Content.ContinentalRules;

        /// <summary>4 ids; empty before the draw.</summary>
        public IReadOnlyList<int> Group(int group)
        {
            int[] groups = FindCup(Cup.Continental)?.Groups;
            if (groups == null || group < 0 || group >= ContinentalRules.Groups)
            {
                return Array.Empty<int>();
            }
            var ids = new int[GroupSize];
            Array.Copy(groups, group * GroupSize, ids, 0, GroupSize);
            return ids;
        }

        public IReadOnlyList<TableRow> GroupTable(int group)
        {
            var ids = new List<int>(Group(group));
            if (ids.Count == 0)
            {
                return Array.Empty<TableRow>();
            }
            ids.Sort();
            var games = new List<Fixture>();
            foreach (Fixture f in FindCup(Cup.Continental).Ties)
            {
                if (f.Round <= GroupRounds && ids.Contains(f.Home))
                {
                    games.Add(f);
                }
            }
            // the same lot whenever it is asked
            ChaCha8Rng lot = SeedTree.Stream(State.Seed, CupTag, GroupLot, Schedule.Day(State.Year, 1, 1), (uint)group, null);
            return Standings.Build(ids, games, lot);
        }

        /// <summary>0..3; -1 = not in it.</summary>
        public int ContinentalGroupOf(int clubId)
        {
            int[] groups = FindCup(Cup.Continental)?.Groups;
            int at = groups == null ? -1 : Array.IndexOf(groups, clubId);
            return at < 0 ? -1 : at / GroupSize;
        }

        public bool IsForeign(int clubId) =>
            clubId >= 0 && Data.GetClub(clubId).Slug.StartsWith(AbroadSlug, StringComparison.Ordinal);

        /// <summary>"argental"; null at home.</summary>
        public string ForeignLeague(int clubId) => IsForeign(clubId) ? Data.GetClub(clubId).Slug.Split('-')[1] : null;

        public static int PhaseCount(Cup cup) => cup == Cup.State ? 3 : cup == Cup.National ? 6 : ContinentalRules.Phases;

        /// <summary>The first three of the continental one.</summary>
        public static bool IsGroupPhase(Cup cup, int phase) => cup == Cup.Continental && phase >= 1 && phase <= GroupRounds;

        /// <summary>
        /// In StartNextSeason, with the old year still standing: the first of the first division and the national
        /// champion (the next of the table if he is one of them). Null = no continental cup next year.
        /// </summary>
        internal int[] ContinentalPlaces()
        {
            _places = null;
            CupState national = FindCup(Cup.National);
            if (Continent == null || national == null || national.ChampionId < 0)
            {
                return null;
            }
            var places = new List<int>();
            foreach (TableRow row in Table(1))
            {
                if (places.Count < Continent.LeaguePlaces)
                {
                    places.Add(row.ClubId);
                    continue;
                }
                places.Add(places.Contains(national.ChampionId) ? row.ClubId : national.ChampionId);
                break;
            }
            return _places = places.ToArray();
        }

        /// <summary>From BuildCups: the draw of the twelve from abroad and of the groups, and the 24 games.</summary>
        internal void BuildContinental()
        {
            if (Continent == null || _places == null)
            {
                return;
            }
            ChaCha8Rng rng = CupRng(GroupDraw, 0);
            // one pot per league and one of the clubs from home: each group takes one of each
            var pots = new List<int[]> { (int[])_places.Clone() };
            foreach (string league in Continent.Leagues)
            {
                var picked = new int[ContinentalRules.Groups];
                List<int> strongest = StrongestAbroad(league);
                int[] drawn = strongest.ToArray();
                CupDraw.Shuffle(drawn, rng);
                Array.Copy(drawn, picked, picked.Length);
                pots.Add(picked);
            }
            foreach (int[] pot in pots)
            {
                CupDraw.Shuffle(pot, rng);
            }
            var groups = new int[ContinentalRules.Groups * GroupSize];
            for (int g = 0; g < ContinentalRules.Groups; g++)
            {
                var four = new int[GroupSize];
                for (int i = 0; i < GroupSize; i++)
                {
                    four[i] = pots[i][g];
                }
                CupDraw.Shuffle(four, rng);
                Array.Copy(four, 0, groups, g * GroupSize, GroupSize);
            }
            int[] dates = Schedule.CupDates(State.Year, Continent);
            CupState cup = NewCup(Cup.Continental, "", groups, 1, CupDraw.Groups(State.Year, groups, dates));
            cup.Groups = groups;
            State.Cups.Add(cup);
            _places = null;
            if (ContinentalGroupOf(State.ClubId) >= 0)
            {
                State.DrawDue = true;
            }
        }

        // the strongest of a league of the data, by strength then id
        private List<int> StrongestAbroad(string league)
        {
            var ids = new List<int>();
            foreach (Club club in Data.Clubs)
            {
                if (club.Slug.StartsWith(AbroadSlug + league + "-", StringComparison.Ordinal))
                {
                    ids.Add(club.Id);
                }
            }
            ids.Sort((a, b) =>
            {
                int difference = Data.GetClub(b).Strength.CompareTo(Data.GetClub(a).Strength);
                return difference != 0 ? difference : a.CompareTo(b);
            });
            if (ids.Count < Continent.FromStrongest)
            {
                throw new FormatException("Not enough clubs in the league " + league + ".");
            }
            ids.RemoveRange(Continent.FromStrongest, ids.Count - Continent.FromStrongest);
            return ids;
        }

        /// <summary>The games of one day of it: a round of the groups, the semi-finals or the final.</summary>
        internal void CloseContinentalDay(IReadOnlyList<Fixture> today, RoundReport report)
        {
            CupState cup = FindCup(Cup.Continental);
            if (cup == null)
            {
                return;
            }
            var alive = new List<int>(cup.Alive);
            foreach (Fixture f in today)
            {
                int winner = f.Winner, phase = f.Round - 1;
                PayTie(f, Continent.Prize[phase], winner);
                // a group game takes nobody out, and may be drawn
                if (!IsGroupPhase(cup.Cup, f.Round))
                {
                    alive.Remove(winner == f.Home ? f.Away : f.Home);
                }
                if (f.Home == State.ClubId || f.Away == State.ClubId)
                {
                    ContinentalReward(f, winner, report);
                }
            }
            cup.Alive = alive.ToArray();
            if (!Array.TrueForAll(cup.Ties, f => f.Round != cup.Phase || f.Played))
            {
                return;
            }
            if (cup.Phase < GroupRounds)
            {
                cup.Phase++;
            }
            else if (cup.Phase == GroupRounds)
            {
                CloseGroups(cup, report);
            }
            else if (cup.Phase == SemiPhase)
            {
                // the winner of A against C meets the one of B against D
                int first = cup.Ties[cup.Ties.Length - 2].Winner, second = cup.Ties[cup.Ties.Length - 1].Winner;
                DrawContinental(cup, new[] { first, second });
            }
            else
            {
                cup.ChampionId = cup.Alive[0];
            }
        }

        // only the first of each group goes on; the semi-finals are A against C and B against D
        private void CloseGroups(CupState cup, RoundReport report)
        {
            var firsts = new int[ContinentalRules.Groups];
            for (int g = 0; g < firsts.Length; g++)
            {
                firsts[g] = GroupTable(g)[0].ClubId;
                if (Market != null && LevelOf(firsts[g]) != 0)
                {
                    Spend(firsts[g], -Continent.ThroughPrize);
                }
            }
            bool through = Array.IndexOf(firsts, State.ClubId) >= 0;
            if (through)
            {
                State.Board = Bar(State.Board + Continent.ThroughBoard);
                State.Crowd = Bar(State.Crowd + Continent.ThroughCrowd);
                if (report != null)
                {
                    report.Through = true;
                    report.Prize += Market == null ? 0 : Continent.ThroughPrize;
                }
            }
            else if (ContinentalGroupOf(State.ClubId) >= 0)
            {
                State.Crowd = Bar(State.Crowd + Continent.OutCrowd);
            }
            cup.Alive = (int[])firsts.Clone();
            Array.Sort(cup.Alive);
            DrawContinental(cup, new[] { firsts[0], firsts[2], firsts[1], firsts[3] });
            if (through && Content.FindEvent("condor-fase") != null)
            {
                PostNotice("condor-fase", opponent: Other(UserTie(Cup.Continental)));
            }
        }

        // the next phase of the fixed bracket, by pairs, the host of each game drawn
        private void DrawContinental(CupState cup, int[] pairs)
        {
            int phase = cup.Phase + 1;
            int date = Schedule.CupDates(State.Year, Continent)[phase - 1];
            ChaCha8Rng rng = CupRng(ContinentalHostDraw, (uint)phase);
            var all = new List<Fixture>(cup.Ties);
            all.AddRange(CupDraw.Bracket(State.Year, phase, pairs, date, rng));
            cup.Ties = all.ToArray();
            cup.Phase = phase;
            AnnounceDraw(Cup.Continental);
        }

        private void ContinentalReward(Fixture f, int winner, RoundReport report)
        {
            int phase = f.Round - 1;
            bool group = IsGroupPhase(Cup.Continental, f.Round), won = winner == State.ClubId;
            bool champion = won && f.Round == ContinentalRules.Phases;
            if (won)
            {
                State.Board = Bar(State.Board + Continent.Board[phase]);
                State.Crowd = Bar(State.Crowd + Continent.Crowd[phase]);
                if (champion)
                {
                    State.Reputation = Bar(State.Reputation + Continent.Reputation);
                }
            }
            else if (!group)
            {
                State.Crowd = Bar(State.Crowd + Continent.OutCrowd);
            }
            if (report == null)
            {
                return;
            }
            // the last round of the group settles it: CloseGroups says who is through
            report.Through = won && !group;
            report.Champion = champion;
            report.Prize = won && Market != null ? Continent.Prize[phase] : 0;
            report.InGroup = group && f.Round < GroupRounds;
            if (group)
            {
                foreach (TableRow row in GroupTable(ContinentalGroupOf(State.ClubId)))
                {
                    if (row.ClubId == State.ClubId)
                    {
                        report.GroupPosition = row.Position;
                    }
                }
            }
        }

        /// <summary>
        /// What a club from abroad plays with: the strength of its rank in its league, added to the attributes for the
        /// match. The data is not changed.
        /// </summary>
        internal int[] ForeignAttributes(int clubId, int[] origin)
        {
            string league = ForeignLeague(clubId);
            if (Continent == null || league == null || Array.IndexOf(Continent.Leagues, league) < 0)
            {
                return origin;
            }
            _boosted = _boosted ?? new Dictionary<int[], int[]>();
            if (_boosted.TryGetValue(origin, out int[] boosted))
            {
                return boosted;
            }
            int rank = StrongestAbroad(league).IndexOf(clubId);
            int bonus = rank < 0 ? 0 : Continent.StrengthTop - rank * Continent.StrengthStep - Data.GetClub(clubId).Strength;
            boosted = Array.ConvertAll(origin, a => Math.Max(0, Math.Min(100, a + bonus)));
            _boosted.Add(origin, boosted);
            return boosted;
        }
    }
}
