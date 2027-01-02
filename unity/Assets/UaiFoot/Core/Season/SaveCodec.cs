// The save file as bytes (T008-P2): "UAIS", format, body length, body and a CRC32 of all that comes before. The body
// is the summary and then the state, field by field in the order of SeasonTypes.cs. Written by hand: no reflection for
// IL2CPP to strip and no zlib in the browser. A new field in CareerState goes in here too, and raises Format.
using System;
using System.Collections.Generic;
using System.IO;
using System.Text;

namespace UaiFoot.Core
{
    public static class SaveCodec
    {
        public const int Format = 1;

        // a newer game must keep the magic, the format at byte 4 and the CRC at the end, so this one can say TooNew
        private static readonly byte[] Magic = { (byte)'U', (byte)'A', (byte)'I', (byte)'S' };
        private const int HeaderSize = 12;
        private const int CrcSize = 4;
        private const int MaxCount = 10000;

        private static readonly uint[] CrcTable = BuildCrcTable();

        public static byte[] Write(CareerState state, SaveSummary summary)
        {
            var body = new MemoryStream();
            using (var w = new BinaryWriter(body, Encoding.UTF8, true))
            {
                WriteSummary(w, summary);
                WriteState(w, state);
            }
            var file = new MemoryStream(HeaderSize + (int)body.Length + CrcSize);
            using (var w = new BinaryWriter(file, Encoding.UTF8, true))
            {
                w.Write(Magic);
                w.Write(Format);
                w.Write((int)body.Length);
                w.Write(body.GetBuffer(), 0, (int)body.Length);
                w.Write(Crc32(file.GetBuffer(), HeaderSize + (int)body.Length));
            }
            return file.ToArray();
        }

        public static LoadError Read(byte[] bytes, out CareerState state)
        {
            CareerState read = null;
            LoadError error = Open(bytes, r =>
            {
                ReadHead(r);
                read = ReadState(r);
                // leftover bytes mean the file is not what this code wrote
                if (r.BaseStream.Position != r.BaseStream.Length)
                {
                    throw new FormatException("Bytes left after the state.");
                }
            });
            state = error == LoadError.None ? read : null;
            return error;
        }

        /// <summary>Checks the whole file, decodes only the head.</summary>
        public static LoadError ReadSummary(byte[] bytes, out SaveSummary summary)
        {
            SaveSummary read = null;
            LoadError error = Open(bytes, r => read = ReadHead(r));
            summary = error == LoadError.None ? read : null;
            return error;
        }

        private static LoadError Open(byte[] bytes, Action<BinaryReader> decode)
        {
            if (bytes == null || bytes.Length == 0)
            {
                return LoadError.Empty;
            }
            int end = bytes.Length - CrcSize;
            if (end < HeaderSize || bytes[0] != Magic[0] || bytes[1] != Magic[1] || bytes[2] != Magic[2] || bytes[3] != Magic[3]
                || BitConverter.ToUInt32(bytes, end) != Crc32(bytes, end))
            {
                return LoadError.Damaged;
            }
            int format = BitConverter.ToInt32(bytes, 4);
            if (format > Format)
            {
                return LoadError.TooNew;
            }
            if (format < 1 || BitConverter.ToInt32(bytes, 8) != end - HeaderSize)
            {
                return LoadError.Damaged;
            }
            try
            {
                using (var r = new BinaryReader(new MemoryStream(bytes, HeaderSize, end - HeaderSize, false), Encoding.UTF8))
                {
                    decode(r);
                }
                return LoadError.None;
            }
            catch (Exception e) when (e is IOException || e is FormatException || e is ArgumentException)
            {
                return LoadError.Damaged;
            }
        }

        internal static uint Crc32(byte[] bytes, int count)
        {
            uint crc = 0xFFFFFFFFu;
            for (int i = 0; i < count; i++)
            {
                crc = CrcTable[(crc ^ bytes[i]) & 0xFF] ^ (crc >> 8);
            }
            return ~crc;
        }

        private static uint[] BuildCrcTable()
        {
            var table = new uint[256];
            for (uint i = 0; i < 256; i++)
            {
                uint c = i;
                for (int bit = 0; bit < 8; bit++)
                {
                    c = (c & 1) != 0 ? 0xEDB88320u ^ (c >> 1) : c >> 1;
                }
                table[i] = c;
            }
            return table;
        }

        // ---- write ----

        // checked casts: a value that does not fit must fail the save, never wrap in silence
        private static void U8(BinaryWriter w, int value) => w.Write(checked((byte)value));

        private static void S8(BinaryWriter w, int value) => w.Write(checked((sbyte)value));

        private static void U16(BinaryWriter w, int value) => w.Write(checked((ushort)value));

        private static void Text(BinaryWriter w, string value) => w.Write(value ?? "");

        private static void Many<T>(BinaryWriter w, IReadOnlyList<T> items, Action<BinaryWriter, T> one)
        {
            int count = items?.Count ?? 0;
            if (count > MaxCount)
            {
                throw new InvalidOperationException("Too many items to save: " + count);
            }
            w.Write(count);
            for (int i = 0; i < count; i++)
            {
                one(w, items[i]);
            }
        }

        private static void Ints(BinaryWriter w, int[] values) => Many(w, values, (o, v) => o.Write(v));

        private static void WriteSummary(BinaryWriter w, SaveSummary s)
        {
            Text(w, s.CoachName);
            w.Write(s.ClubId);
            w.Write(s.Level);
            w.Write(s.Position);
            w.Write(s.Year);
            w.Write(s.Date);
            w.Write(s.Round);
        }

        private static void WriteState(BinaryWriter w, CareerState s)
        {
            w.Write(s.Seed);
            Text(w, s.CoachName);
            U8(w, s.Reputation);
            w.Write(s.Year);
            w.Write(s.Date);
            U8(w, (int)s.Phase);
            w.Write(s.ClubId);
            U8(w, s.Board);
            U8(w, s.Crowd);
            U8(w, (int)s.Pressure);
            U8(w, s.PressurePoints);
            U8(w, s.PressureGames);
            w.Write(s.GamesInCharge);
            U8(w, s.Goal);
            w.Write(s.ResultStreak);
            w.Write(s.Lineup != null);
            if (s.Lineup != null)
            {
                WriteLineup(w, s.Lineup);
            }
            Many(w, s.Divisions, WriteDivision);
            Ints(w, s.Pool);
            Many(w, s.Clubs, WriteClub);
            Many(w, s.Players, WritePlayer);
            Many(w, s.Inbox, WriteItem);
            Many(w, s.Scheduled, (o, x) =>
            {
                Text(o, x.EventId);
                o.Write(x.Date);
                o.Write(x.PlayerId);
            });
            Many(w, s.Seen, (o, x) =>
            {
                Text(o, x.EventId);
                o.Write(x.Date);
            });
            Many(w, s.History, WriteRecord);
            w.Write(s.NextItemId);
            Ints(w, s.OfferClubIds);
        }

        private static void WriteLineup(BinaryWriter w, LineupChoice l)
        {
            Text(w, l.Formation);
            U8(w, (int)l.Posture);
            Many(w, l.Starters, (o, x) =>
            {
                o.Write(x.PlayerId);
                S8(o, x.Row);
                S8(o, x.Col);
            });
            Ints(w, l.Bench);
        }

        private static void WriteDivision(BinaryWriter w, DivisionState d)
        {
            U8(w, d.Level);
            Ints(w, d.ClubIds);
            Many(w, d.Fixtures, (o, f) =>
            {
                o.Write(f.Id);
                U8(o, f.Level);
                U8(o, f.Round);
                o.Write(f.Date);
                o.Write(f.Home);
                o.Write(f.Away);
                S8(o, f.HomeGoals);
                S8(o, f.AwayGoals);
                U8(o, f.HomeYellows);
                U8(o, f.AwayYellows);
                U8(o, f.HomeReds);
                U8(o, f.AwayReds);
            });
        }

        private static void WriteClub(BinaryWriter w, ClubState c)
        {
            w.Write(c.Id);
            U8(w, c.Cohesion);
            Ints(w, c.LastEleven);
        }

        private static void WritePlayer(BinaryWriter w, PlayerState p)
        {
            w.Write(p.Id);
            U8(w, p.Condition);
            U8(w, p.Morale);
            w.Write(p.InjuredUntil);
            U8(w, p.Suspended);
            U8(w, p.Yellows);
            U16(w, p.Streak);
            w.Write(p.LastPlayed);
            U16(w, p.Apps);
            U16(w, p.Goals);
            U16(w, p.Assists);
            U16(w, p.RatingSum);
            U16(w, p.RatingCount);
            U16(w, p.UnusedInRow);
            U8(w, p.LastGoals);
            U8(w, p.LastRating);
        }

        private static void WriteItem(BinaryWriter w, InboxItem i)
        {
            w.Write(i.Id);
            Text(w, i.EventId);
            w.Write(i.PlayerId);
            w.Write(i.OpponentId);
            w.Write(i.Created);
            w.Write(i.Deadline);
            S8(w, i.Chosen);
            w.Write(i.Outcome);
            w.Write(i.Read);
        }

        private static void WriteRecord(BinaryWriter w, SeasonRecord r)
        {
            w.Write(r.Year);
            U8(w, r.Level);
            w.Write(r.ClubId);
            U8(w, r.Position);
            U8(w, r.Points);
            U8(w, r.Goal);
            w.Write(r.Champion);
            w.Write(r.Promoted);
            w.Write(r.Relegated);
            w.Write(r.Sacked);
            w.Write(r.ScorerId);
            U16(w, r.ScorerGoals);
        }

        // ---- read, in the same order ----

        private static int Count(BinaryReader r)
        {
            int count = r.ReadInt32();
            if (count < 0 || count > MaxCount)
            {
                throw new FormatException("Bad list size: " + count);
            }
            return count;
        }

        private static T[] Array<T>(BinaryReader r, Func<BinaryReader, T> one)
        {
            var items = new T[Count(r)];
            for (int i = 0; i < items.Length; i++)
            {
                items[i] = one(r);
            }
            return items;
        }

        private static int[] Ints(BinaryReader r) => Array(r, o => o.ReadInt32());

        private static SaveSummary ReadHead(BinaryReader r) => new SaveSummary
        {
            CoachName = r.ReadString(),
            ClubId = r.ReadInt32(),
            Level = r.ReadInt32(),
            Position = r.ReadInt32(),
            Year = r.ReadInt32(),
            Date = r.ReadInt32(),
            Round = r.ReadInt32(),
        };

        // object initializers run top to bottom, so the order here is the order in the file
        private static CareerState ReadState(BinaryReader r) => new CareerState
        {
            Seed = r.ReadUInt64(),
            CoachName = r.ReadString(),
            Reputation = r.ReadByte(),
            Year = r.ReadInt32(),
            Date = r.ReadInt32(),
            Phase = (CareerPhase)r.ReadByte(),
            ClubId = r.ReadInt32(),
            Board = r.ReadByte(),
            Crowd = r.ReadByte(),
            Pressure = (BoardPressure)r.ReadByte(),
            PressurePoints = r.ReadByte(),
            PressureGames = r.ReadByte(),
            GamesInCharge = r.ReadInt32(),
            Goal = r.ReadByte(),
            ResultStreak = r.ReadInt32(),
            Lineup = r.ReadBoolean() ? ReadLineup(r) : null,
            Divisions = Array(r, ReadDivision),
            Pool = Ints(r),
            Clubs = Array(r, o => new ClubState { Id = o.ReadInt32(), Cohesion = o.ReadByte(), LastEleven = Ints(o) }),
            Players = Array(r, ReadPlayer),
            Inbox = new List<InboxItem>(Array(r, ReadItem)),
            Scheduled = new List<Scheduled>(Array(r, o => new Scheduled
            {
                EventId = o.ReadString(),
                Date = o.ReadInt32(),
                PlayerId = o.ReadInt32(),
            })),
            Seen = new List<Seen>(Array(r, o => new Seen { EventId = o.ReadString(), Date = o.ReadInt32() })),
            History = new List<SeasonRecord>(Array(r, ReadRecord)),
            NextItemId = r.ReadInt32(),
            OfferClubIds = Ints(r),
        };

        private static LineupChoice ReadLineup(BinaryReader r) => new LineupChoice
        {
            Formation = r.ReadString(),
            Posture = (Posture)r.ReadByte(),
            Starters = Array(r, o => new SlotChoice { PlayerId = o.ReadInt32(), Row = o.ReadSByte(), Col = o.ReadSByte() }),
            Bench = Ints(r),
        };

        private static DivisionState ReadDivision(BinaryReader r) => new DivisionState
        {
            Level = r.ReadByte(),
            ClubIds = Ints(r),
            Fixtures = Array(r, o => new Fixture
            {
                Id = o.ReadInt32(),
                Level = o.ReadByte(),
                Round = o.ReadByte(),
                Date = o.ReadInt32(),
                Home = o.ReadInt32(),
                Away = o.ReadInt32(),
                HomeGoals = o.ReadSByte(),
                AwayGoals = o.ReadSByte(),
                HomeYellows = o.ReadByte(),
                AwayYellows = o.ReadByte(),
                HomeReds = o.ReadByte(),
                AwayReds = o.ReadByte(),
            }),
        };

        private static PlayerState ReadPlayer(BinaryReader r) => new PlayerState
        {
            Id = r.ReadInt32(),
            Condition = r.ReadByte(),
            Morale = r.ReadByte(),
            InjuredUntil = r.ReadInt32(),
            Suspended = r.ReadByte(),
            Yellows = r.ReadByte(),
            Streak = r.ReadUInt16(),
            LastPlayed = r.ReadInt32(),
            Apps = r.ReadUInt16(),
            Goals = r.ReadUInt16(),
            Assists = r.ReadUInt16(),
            RatingSum = r.ReadUInt16(),
            RatingCount = r.ReadUInt16(),
            UnusedInRow = r.ReadUInt16(),
            LastGoals = r.ReadByte(),
            LastRating = r.ReadByte(),
        };

        private static InboxItem ReadItem(BinaryReader r) => new InboxItem
        {
            Id = r.ReadInt32(),
            EventId = r.ReadString(),
            PlayerId = r.ReadInt32(),
            OpponentId = r.ReadInt32(),
            Created = r.ReadInt32(),
            Deadline = r.ReadInt32(),
            Chosen = r.ReadSByte(),
            Outcome = r.ReadInt32(),
            Read = r.ReadBoolean(),
        };

        private static SeasonRecord ReadRecord(BinaryReader r) => new SeasonRecord
        {
            Year = r.ReadInt32(),
            Level = r.ReadByte(),
            ClubId = r.ReadInt32(),
            Position = r.ReadByte(),
            Points = r.ReadByte(),
            Goal = r.ReadByte(),
            Champion = r.ReadBoolean(),
            Promoted = r.ReadBoolean(),
            Relegated = r.ReadBoolean(),
            Sacked = r.ReadBoolean(),
            ScorerId = r.ReadInt32(),
            ScorerGoals = r.ReadUInt16(),
        };
    }
}
