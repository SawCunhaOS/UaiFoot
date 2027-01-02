// The data of a friendly (Resources/Data/friendly.json), written by tools/parity-export from data/sample.
// Read token by token: no reflection over these types, so IL2CPP stripping cannot break it.
using System;
using System.Collections.Generic;
using Newtonsoft.Json.Linq;

namespace UaiFoot.Core
{
    internal sealed class Referee
    {
        public int Id;
        public int Precision;
        public int Strictness;
        public int Fitness;
    }

    public sealed class FriendlyData
    {
        private readonly SortedDictionary<int, Club> _clubs = new SortedDictionary<int, Club>();
        private readonly Dictionary<int, Player> _players = new Dictionary<int, Player>();
        private readonly Dictionary<int, int> _coachTactics = new Dictionary<int, int>();
        private Club[] _ordered;

        internal Laws Laws;
        internal TacticRules Tactics;
        internal PlayerRules PlayerRules;
        internal RatingTable RatingTable;
        /// <summary>tactics.json; null = the engine without approaches, postures weighing sectors.</summary>
        internal PlanRules Plan;
        /// <summary>Ordered by id.</summary>
        internal readonly List<Referee> Referees = new List<Referee>();
        /// <summary>Days since the epoch of the world date.</summary>
        internal int Date;
        internal int NextMatchId;
        internal int Chaos;
        private int _fatigueBps;
        private int _injuryBps;

        private FriendlyData()
        {
        }

        public static FriendlyData Parse(string json)
        {
            if (json == null)
            {
                throw new ArgumentNullException(nameof(json));
            }
            JObject root = JObject.Parse(json);
            if (root.Int("version") != 1)
            {
                throw new FormatException("Unknown friendly data version.");
            }
            var data = new FriendlyData
            {
                Date = root.Int("date"),
                NextMatchId = root.Int("nextMatchId"),
                Chaos = root.Int("chaos"),
                _fatigueBps = root.Int("fatigueBps"),
                _injuryBps = root.Int("injuryBps"),
                Laws = Laws.Parse(root.Need("laws")),
                Tactics = TacticRules.Parse(root.Need("tactics")),
                PlayerRules = PlayerRules.Parse(root.Need("playerRules")),
                RatingTable = RatingTable.Parse(root.Need("ratings")),
            };
            foreach (JToken r in root.Need("referees"))
            {
                data.Referees.Add(new Referee { Id = (int)r[0], Precision = (int)r[1], Strictness = (int)r[2], Fitness = (int)r[3] });
            }
            data.Referees.Sort((a, b) => a.Id.CompareTo(b.Id));
            var coachNames = new Dictionary<int, string>();
            foreach (JToken c in root.Need("coaches"))
            {
                coachNames[(int)c[0]] = (string)c[1];
                data._coachTactics[(int)c[0]] = (int)c[2];
            }
            foreach (JToken p in root.Need("players"))
            {
                Player player = data.ParsePlayer(p);
                data._players.Add(player.Id, player);
            }
            foreach (JToken c in root.Need("clubs"))
            {
                Club club = data.ParseClub(c, coachNames);
                data._clubs.Add(club.Id, club);
            }
            data._ordered = new Club[data._clubs.Count];
            data._clubs.Values.CopyTo(data._ordered, 0);
            return data;
        }

        /// <summary>Turns on approaches and the posture that changes the number of chances.</summary>
        public void UsePlan(string tacticsJson)
        {
            if (tacticsJson == null)
            {
                throw new ArgumentNullException(nameof(tacticsJson));
            }
            Plan = PlanRules.Parse(tacticsJson);
            // measured against every club here; the season measures against its own 60
            Plan.MeasureFit(this, _clubs.Keys);
        }

        /// <summary>
        /// A career's private copy: clubs and players are its own, to be written with the day's condition, morale and
        /// cohesion; rules, referees and what no one writes are shared.
        /// </summary>
        internal FriendlyData Fork()
        {
            var copy = new FriendlyData
            {
                Laws = Laws,
                Tactics = Tactics,
                PlayerRules = PlayerRules,
                RatingTable = RatingTable,
                Plan = Plan,
                Date = Date,
                NextMatchId = NextMatchId,
                Chaos = Chaos,
                _fatigueBps = _fatigueBps,
                _injuryBps = _injuryBps,
            };
            copy.Referees.AddRange(Referees);
            foreach (KeyValuePair<int, int> coach in _coachTactics)
            {
                copy._coachTactics.Add(coach.Key, coach.Value);
            }
            foreach (Player p in _players.Values)
            {
                copy._players.Add(p.Id, new Player
                {
                    Id = p.Id,
                    Name = p.Name,
                    NaturalPosition = p.NaturalPosition,
                    ShirtNumber = p.ShirtNumber,
                    Strength = p.Strength,
                    Morale = p.Morale,
                    Condition = p.Condition,
                    Streak = p.Streak,
                    Attributes = p.Attributes,
                    Familiarity = p.Familiarity,
                    FreeKickTrait = p.FreeKickTrait,
                    PenaltyStopperTrait = p.PenaltyStopperTrait,
                });
            }
            copy._ordered = new Club[_ordered.Length];
            for (int i = 0; i < _ordered.Length; i++)
            {
                Club c = _ordered[i];
                var club = new Club
                {
                    Id = c.Id,
                    Slug = c.Slug,
                    Name = c.Name,
                    State = c.State,
                    CoachName = c.CoachName,
                    StadiumName = c.StadiumName,
                    PrimaryColor = c.PrimaryColor,
                    SecondaryColor = c.SecondaryColor,
                    Kits = c.Kits,
                    Strength = c.Strength,
                    DefaultLineup = c.DefaultLineup,
                    CoachId = c.CoachId,
                    Cohesion = c.Cohesion,
                };
                copy._clubs.Add(club.Id, club);
                copy._ordered[i] = club;
            }
            return copy;
        }

        /// <summary>Ordered by Id.</summary>
        public IReadOnlyList<Club> Clubs => _ordered;

        public Club GetClub(int id) =>
            _clubs.TryGetValue(id, out Club club) ? club : throw new KeyNotFoundException("Unknown club: " + id);

        public Player GetPlayer(int id) =>
            _players.TryGetValue(id, out Player player) ? player : throw new KeyNotFoundException("Unknown player: " + id);

        internal bool TryPlayer(int id, out Player player) => _players.TryGetValue(id, out player);

        internal int CoachTactics(int coachId) => _coachTactics.TryGetValue(coachId, out int tactics) ? tactics : 0;

        /// <summary>Condition lost after `minutes` on the pitch.</summary>
        internal int ConditionDrop(int minutes, int stamina)
        {
            int per = 40 - Math.Min(stamina, 99) * 20 / 99;
            int drop = Math.Min(255, (minutes * per + 45) / 90);
            return Math.Max(0, Math.Min(drop * _fatigueBps / 10000, 255));
        }

        /// <summary>Days out of an injury, by the difficulty of the world.</summary>
        internal int InjuryDays(int days) =>
            days == 0 ? 0 : (int)Math.Max(1, Math.Min((long)days * _injuryBps / 10000, ushort.MaxValue));

        private Player ParsePlayer(JToken p)
        {
            var player = new Player
            {
                Id = (int)p[0],
                Name = (string)p[1],
                ShirtNumber = (int)p[2],
                Morale = (int)p[3],
                Condition = (int)p[4],
                Streak = (int)p[5],
                Attributes = p[6].Ints(),
                Familiarity = new int[12],
                FreeKickTrait = ((int)p[8] & 1) != 0,
                PenaltyStopperTrait = ((int)p[8] & 2) != 0,
            };
            for (int i = 0; i < 12; i++)
            {
                player.Familiarity[i] = -1;
            }
            int[] positions = p[7].Ints();
            for (int i = 0; i + 1 < positions.Length; i += 2)
            {
                player.Familiarity[positions[i]] = positions[i + 1];
            }
            Position? natural = Positions.FirstNatural(player);
            if (!natural.HasValue)
            {
                int best = -1;
                for (int i = 0; i < 12; i++)
                {
                    int strength = Positions.Strength(player, (Position)i, PlayerRules);
                    if (strength >= best)
                    {
                        best = strength;
                        natural = (Position)i;
                    }
                }
            }
            player.NaturalPosition = natural.Value;
            player.Strength = Math.Min(100, (Positions.Strength(player, natural.Value, PlayerRules) + 50) / 100);
            return player;
        }

        private Club ParseClub(JToken c, Dictionary<int, string> coachNames)
        {
            JToken colors = c.Need("colors");
            var club = new Club
            {
                Id = c.Int("id"),
                Slug = (string)c.Need("slug"),
                Name = (string)c.Need("name"),
                State = (string)c.Need("state"),
                CoachId = c.Int("coach"),
                StadiumName = (string)c.Need("stadium"),
                PrimaryColor = (string)colors[0],
                SecondaryColor = (string)colors[1],
                Cohesion = c.Int("cohesion"),
                DefaultLineup = ParseLineup(c.Need("lineup")),
            };
            club.CoachName = coachNames.TryGetValue(club.CoachId, out string coach) ? coach : "";
            var kits = new List<Kit>();
            foreach (JToken k in c.Need("kits"))
            {
                kits.Add(new Kit((string)k[0], (string)k[1], (string)k[2]));
            }
            if (kits.Count == 0)
            {
                kits.Add(new Kit(club.PrimaryColor, club.SecondaryColor, club.PrimaryColor));
            }
            club.Kits = kits;
            IReadOnlyList<Starter> starters = club.DefaultLineup.Starters;
            int sum = 0;
            foreach (Starter s in starters)
            {
                sum += Positions.Strength(GetPlayer(s.PlayerId), s.Position, PlayerRules);
            }
            club.Strength = starters.Count == 0 ? 0 : sum / starters.Count / 100;
            return club;
        }

        /// <summary>A lineup in the compact form of the exporter; the goldens use the same.</summary>
        internal static Lineup ParseLineup(JToken l)
        {
            Tactic tactic = null;
            if (l["f"] != null)
            {
                tactic = new Tactic
                {
                    Formation = (string)l["f"],
                    Posture = (Posture)l.Int("p"),
                    Captain = l.Int("cap"),
                    FreeKick = l.Int("fk"),
                    Corner = l.Int("ck"),
                };
                foreach (int style in l.Need("st").Ints())
                {
                    tactic.Styles.Add((PlayStyle)style);
                }
                tactic.Penalties.AddRange(l.Need("pen").Ints());
            }
            var starters = new List<Starter>();
            foreach (JToken s in l.Need("s"))
            {
                int id = (int)s[0], col = (int)s[2], row = (int)s[3];
                starters.Add(new Starter(id, (Position)(int)s[1], row, col));
                tactic?.Slots.Add(new TacticSlot
                {
                    Player = id,
                    Cell = col < 0 ? (Cell?)null : new Cell(col, row),
                    Role = (Role)(int)s[4],
                    Instructions = s[5].Ints(),
                });
            }
            return new Lineup
            {
                ClubId = l.Int("c"),
                Formation = tactic?.Formation,
                Posture = tactic?.Posture ?? Posture.Equilibrada,
                Starters = starters,
                Bench = l.Need("b").Ints(),
                Tactic = tactic,
            };
        }
    }
}
