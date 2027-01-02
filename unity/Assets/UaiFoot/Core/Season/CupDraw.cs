// Who meets whom, as pure functions (docs/technical/cups.md).
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    internal static class CupDraw
    {
        /// <summary>The strongest clubs of the state, by strength then id; mustHave takes the last place if out.</summary>
        public static int[] StateClubs(FriendlyData data, string state, int mustHave, int count)
        {
            var clubs = new List<Club>();
            foreach (Club club in data.Clubs)
            {
                if (club.State == state)
                {
                    clubs.Add(club);
                }
            }
            clubs.Sort((a, b) => a.Strength != b.Strength ? b.Strength.CompareTo(a.Strength) : a.Id.CompareTo(b.Id));
            var ids = new List<int>();
            for (int i = 0; i < clubs.Count && i < count; i++)
            {
                ids.Add(clubs[i].Id);
            }
            if (ids.Count > 0 && !ids.Contains(mustHave))
            {
                ids[ids.Count - 1] = mustHave;
            }
            return ids.ToArray();
        }

        /// <summary>The four strongest in different games, at home; the bracket is set from here.</summary>
        public static Fixture[] StateQuarters(int year, int[] clubs, Func<int, int> strength, int date, ChaCha8Rng rng)
        {
            int[] order = ByStrength(clubs, strength);
            int half = order.Length / 2;
            int[] top = Slice(order, 0, half), rest = Slice(order, half, half);
            Shuffle(top, rng);
            Shuffle(rest, rng);
            var ties = new Fixture[half];
            for (int i = 0; i < half; i++)
            {
                ties[i] = Tie(year, Cup.State, 1, i, date, top[i], rest[i]);
            }
            return ties;
        }

        /// <summary>The stronger half against the other, the host drawn.</summary>
        public static Fixture[] FirstNational(int year, int[] clubs, Func<int, int> strength, int date, ChaCha8Rng rng)
        {
            int[] order = ByStrength(clubs, strength);
            int half = order.Length / 2;
            int[] first = Slice(order, 0, half), second = Slice(order, half, half);
            Shuffle(first, rng);
            Shuffle(second, rng);
            var ties = new Fixture[half];
            for (int i = 0; i < half; i++)
            {
                bool hosts = rng.Below(2) == 0;
                ties[i] = Tie(year, Cup.National, 1, i, date, hosts ? first[i] : second[i], hosts ? second[i] : first[i]);
            }
            return ties;
        }

        /// <summary>The phase after the one just played: the state cup keeps the bracket, the national one draws.</summary>
        public static Fixture[] Next(int year, CupState cup, int date, ChaCha8Rng rng)
        {
            int phase = cup.Phase + 1;
            var through = new List<int>();
            if (cup.Cup == Cup.State)
            {
                // by id: the winners of neighbouring games meet
                foreach (Fixture f in cup.Ties)
                {
                    if (f.Round == cup.Phase)
                    {
                        through.Add(f.Winner);
                    }
                }
            }
            else
            {
                int[] drawn = (int[])cup.Alive.Clone();
                Shuffle(drawn, rng);
                through.AddRange(drawn);
            }
            var ties = new Fixture[through.Count / 2];
            for (int i = 0; i < ties.Length; i++)
            {
                bool hosts = cup.Cup == Cup.National || rng.Below(2) == 0;
                int a = through[2 * i], b = through[2 * i + 1];
                ties[i] = Tie(year, cup.Cup, phase, i, date, hosts ? a : b, hosts ? b : a);
            }
            return ties;
        }

        /// <summary>The league takes 0 to 589 of a year; the state cup 600 on, the national one 700 to 762.</summary>
        public static int Id(int year, Cup cup, int phase, int index) =>
            year * 1000 + (cup == Cup.State ? 600 + (phase - 1) * 10 : 700 + 64 - (64 >> (phase - 1))) + index;

        private static Fixture Tie(int year, Cup cup, int phase, int index, int date, int home, int away) => new Fixture
        {
            Id = Id(year, cup, phase, index), Cup = cup, Round = phase, Date = date, Home = home, Away = away,
        };

        private static int[] ByStrength(int[] clubs, Func<int, int> strength)
        {
            int[] order = (int[])clubs.Clone();
            Array.Sort(order, (a, b) =>
            {
                int difference = strength(b).CompareTo(strength(a));
                return difference != 0 ? difference : a.CompareTo(b);
            });
            return order;
        }

        private static int[] Slice(int[] source, int from, int count)
        {
            var slice = new int[count];
            Array.Copy(source, from, slice, 0, count);
            return slice;
        }

        private static void Shuffle(int[] items, ChaCha8Rng rng)
        {
            for (int i = items.Length - 1; i > 0; i--)
            {
                int j = (int)rng.Below((uint)i + 1);
                (items[i], items[j]) = (items[j], items[i]);
            }
        }
    }
}
