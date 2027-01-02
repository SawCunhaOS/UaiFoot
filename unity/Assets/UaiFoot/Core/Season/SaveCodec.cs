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
        public const int Format = 7;
        // no save of an older format was ever released; once one is, its number stays here and new fields are read by format
        private const int MinFormat = 6;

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
                int format = BitConverter.ToInt32(bytes, 4);
                ReadHead(r, format);
                read = ReadState(r, format);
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
            LoadError error = Open(bytes, r => read = ReadHead(r, BitConverter.ToInt32(bytes, 4)));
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
            if (format < MinFormat || BitConverter.ToInt32(bytes, 8) != end - HeaderSize)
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
            w.Write(s.Retired);
            U16(w, s.Titles);
            w.Write(s.FirstYear);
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
            U8(w, s.CoachFace);
            w.Write(s.PresentationDue);
            w.Write(s.FarewellDue);
            Many(w, s.Spells, WriteSpell);
            Many(w, s.Medals, (o, x) =>
            {
                U8(o, (int)x.Medal);
                o.Write(x.Date);
                o.Write(x.ClubId);
            });
            Many(w, s.Clippings, WriteClipping);
            Ints(w, s.FrontUses);
            Ints(w, s.Rehearsal);
            Ints(w, s.RecentApproaches);
            U8(w, (int)s.Focus);
            U8(w, (int)s.FocusApproach);
            U16(w, s.FocusDays);
            U16(w, s.PhysicalDays);
            S8(w, s.LastDuel);
            w.Write(s.LastDuelDate);
            U8(w, s.RehearsedWeek);
            Many(w, s.Promises, (o, x) =>
            {
                o.Write(x.Id);
                o.Write(x.PlayerId);
                o.Write(x.Made);
                U8(o, x.Done);
                U8(o, x.Needed);
                U8(o, x.RoundsLeft);
                U8(o, (int)x.Kind);
            });
            w.Write(s.NextPromiseId);
            U8(w, s.WornFocus);
            w.Write(s.LastRound.Tv);
            w.Write(s.LastRound.Gate);
            w.Write(s.LastRound.WinBonus);
            w.Write(s.LastRound.Wages);
            w.Write(s.LastRound.Other);
            U16(w, s.RoundsInRed);
            Many(w, s.Bids, (o, x) =>
            {
                o.Write(x.Id);
                o.Write(x.PlayerId);
                o.Write(x.ClubId);
                o.Write(x.Price);
                o.Write(x.Created);
                o.Write(x.Deadline);
                o.Write(x.Raised);
                o.Write(x.Loan);
                o.Write(x.Rescue);
                o.Write(x.Agreed);
            });
            Many(w, s.Doors, (o, x) =>
            {
                o.Write(x.PlayerId);
                o.Write(x.Until);
            });
            Many(w, s.Listings, (o, x) =>
            {
                o.Write(x.PlayerId);
                o.Write(x.Since);
            });
            Many(w, s.Deals, (o, x) =>
            {
                o.Write(x.Date);
                o.Write(x.PlayerId);
                o.Write(x.From);
                o.Write(x.To);
                o.Write(x.Price);
                U8(o, (int)x.Kind);
            });
            w.Write(s.NextBidId);
            w.Write(s.MarketOn);
            WriteCups(w, s);
            WriteClubWork(w, s);
            Many(w, s.Coaches, (o, x) =>
            {
                o.Write(x.ClubId);
                o.Write(x.PlayerId);
                o.Write(x.Generation);
                o.Write(x.Since);
                o.Write(x.Look);
                o.Write(x.Apps);
                o.Write(x.Goals);
                Text(o, x.Name);
            });
        }

        // ---- the user's club (docs/technical/club.md) ----

        private static void WriteClubWork(BinaryWriter w, CareerState s)
        {
            Many(w, s.Books, (o, b) =>
            {
                o.Write(b.ClubId);
                Many(o, b.Levels, (l, v) => U8(l, v));
                U8(o, b.Building);
                U8(o, b.RoundsLeft);
                o.Write(b.Owed);
                o.Write(b.Stopped);
                o.Write(b.Delivered);
                Many(o, b.Plaques, (p, x) =>
                {
                    U8(p, (int)x.Work);
                    U8(p, x.Level);
                    p.Write(x.Year);
                });
            });
            w.Write(s.Sponsor != null);
            if (s.Sponsor != null)
            {
                WriteDeal(w, s.Sponsor);
            }
            Many(w, s.SponsorOffers, WriteDeal);
            U8(w, s.OffersUntilRound);
            Many(w, s.House, WriteKid);
            w.Write(s.TrialYear);
            Many(w, s.Candidates, WriteKid);
        }

        private static void WriteKid(BinaryWriter w, Youngster x)
        {
            w.Write(x.PlayerId);
            S8(w, x.Growth);
            S8(w, x.Talent);
            w.Write(x.BornYear);
            U8(w, x.Hint);
            Text(w, x.Name);
            S8(w, x.Bonus);
        }

        private static void WriteDeal(BinaryWriter w, SponsorDeal d)
        {
            U8(w, d.Brand);
            w.Write(d.PerRound);
            U16(w, d.Target);
            U16(w, d.Progress);
            w.Write(d.LastYear);
            U8(w, (int)d.Kind);
            U8(w, (int)d.Demand);
            w.Write(d.Met);
            w.Write(d.Failed);
        }

        private static ClubBook ReadBook(BinaryReader r) => new ClubBook
        {
            ClubId = r.ReadInt32(),
            Levels = Array(r, o => (int)o.ReadByte()),
            Building = r.ReadByte(),
            RoundsLeft = r.ReadByte(),
            Owed = r.ReadInt32(),
            Stopped = r.ReadBoolean(),
            Delivered = r.ReadInt32(),
            Plaques = new List<Plaque>(Array(r, o => new Plaque { Work = (Work)o.ReadByte(), Level = o.ReadByte(), Year = o.ReadInt32() })),
        };

        private static SponsorDeal ReadDeal(BinaryReader r) => new SponsorDeal
        {
            Brand = r.ReadByte(),
            PerRound = r.ReadInt32(),
            Target = r.ReadUInt16(),
            Progress = r.ReadUInt16(),
            LastYear = r.ReadInt32(),
            Kind = (SponsorKind)r.ReadByte(),
            Demand = (Demand)r.ReadByte(),
            Met = r.ReadBoolean(),
            Failed = r.ReadBoolean(),
        };

        private static Youngster ReadKid(BinaryReader r) => new Youngster
        {
            PlayerId = r.ReadInt32(),
            Growth = r.ReadSByte(),
            Talent = r.ReadSByte(),
            BornYear = r.ReadInt32(),
            Hint = r.ReadByte(),
            Name = Maybe(r),
            Bonus = r.ReadSByte(),
        };

        private static void WriteSpell(BinaryWriter w, Spell s)
        {
            w.Write(s.ClubId);
            w.Write(s.FromYear);
            w.Write(s.ToYear);
            w.Write(s.Ended);
            U16(w, s.Games);
            U16(w, s.Wins);
            U16(w, s.Draws);
            U16(w, s.Losses);
            U16(w, s.GoalsFor);
            U16(w, s.GoalsAgainst);
            U16(w, s.CleanSheets);
            U16(w, s.WinRun);
            U16(w, s.UnbeatenRun);
            U16(w, s.BestWinRun);
            U16(w, s.BestUnbeaten);
            WriteMark(w, s.BestWin);
            WriteMark(w, s.WorstLoss);
            w.Write(s.ScorerId);
            U16(w, s.ScorerGoals);
            w.Write(s.ScorerYear);
            Text(w, s.ScorerName);
        }

        private static void WriteMark(BinaryWriter w, MatchMark m)
        {
            w.Write(m.OpponentId);
            w.Write(m.Year);
            U8(w, m.GoalsFor);
            U8(w, m.GoalsAgainst);
        }

        private static void WriteClipping(BinaryWriter w, Clipping c)
        {
            U8(w, (int)c.Kind);
            U8(w, (int)c.Front);
            U16(w, c.Variant);
            U8(w, c.Minute);
            U8(w, c.Stoppage);
            U8(w, c.Points);
            w.Write(c.Date);
            w.Write(c.Year);
            U8(w, c.Round);
            U8(w, c.Level);
            w.Write(c.ClubId);
            w.Write(c.OpponentId);
            w.Write(c.Home);
            w.Write(c.Derby);
            U8(w, c.GoalsFor);
            U8(w, c.GoalsAgainst);
            U8(w, c.PositionBefore);
            U8(w, c.Position);
            w.Write(c.Streak);
            w.Write(c.PlayerId);
            U8(w, c.PlayerGoals);
            Text(w, c.PlayerName);
            U8(w, c.Speech);
            U8(w, c.TableFrom);
            Ints(w, c.Table);
            Ints(w, c.Scores);
            U8(w, (int)c.Cup);
            S8(w, c.Steps);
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
            U8(w, (int)l.Approach);
        }

        private static void WriteCupFields(BinaryWriter w, Fixture f)
        {
            U8(w, (int)f.Cup);
            S8(w, f.HomePens);
            S8(w, f.AwayPens);
            w.Write(f.ExtraTime);
        }

        private static void WriteCups(BinaryWriter w, CareerState s)
        {
            Many(w, s.Cups, (o, c) =>
            {
                U8(o, (int)c.Cup);
                Text(o, c.State);
                U8(o, c.Phase);
                Ints(o, c.Alive);
                Many(o, c.Ties, (t, f) =>
                {
                    t.Write(f.Id);
                    U8(t, f.Level);
                    U8(t, f.Round);
                    t.Write(f.Date);
                    t.Write(f.Home);
                    t.Write(f.Away);
                    S8(t, f.HomeGoals);
                    S8(t, f.AwayGoals);
                    U8(t, f.HomeYellows);
                    U8(t, f.AwayYellows);
                    U8(t, f.HomeReds);
                    U8(t, f.AwayReds);
                    WriteCupFields(t, f);
                });
                o.Write(c.ChampionId);
                o.Write(c.Groups != null);
                if (c.Groups != null)
                {
                    Ints(o, c.Groups);
                }
            });
            w.Write(s.DrawDue);
            w.Write(s.SeasonStart);
            Many(w, s.CupHistory, (o, x) =>
            {
                U8(o, (int)x.Cup);
                o.Write(x.Year);
                o.Write(x.ClubId);
                U8(o, x.Phase);
                o.Write(x.OpponentId);
                U8(o, x.GoalsFor);
                U8(o, x.GoalsAgainst);
                o.Write(x.Won);
                o.Write(x.ByPens);
                Text(o, x.State);
            });
            Many(w, s.Leagues, (o, x) =>
            {
                o.Write(x.Year);
                U8(o, x.Level);
                o.Write(x.ChampionId);
                o.Write(x.Points);
                o.Write(x.ScorerId);
                o.Write(x.ScorerClubId);
                o.Write(x.ScorerGoals);
                Text(o, x.ScorerName);
            });
            Many(w, s.Legends, (o, x) =>
            {
                o.Write(x.PlayerId);
                o.Write(x.Generation);
                o.Write(x.ClubId);
                o.Write(x.FromYear);
                o.Write(x.ToYear);
                o.Write(x.Apps);
                o.Write(x.Goals);
                o.Write(x.Look);
                Text(o, x.Name);
            });
            Many(w, s.Memories, WriteMemory);
        }

        private static void WriteMemory(BinaryWriter w, Memory x)
        {
            U8(w, (int)x.Kind);
            w.Write(x.Date);
            w.Write(x.Year);
            w.Write(x.ClubId);
            w.Write(x.OtherClubId);
            w.Write(x.PlayerId);
            w.Write(x.A);
            w.Write(x.B);
            Text(w, x.PlayerName);
        }

        private static Memory ReadMemory(BinaryReader r) => new Memory
        {
            Kind = (MemoryKind)r.ReadByte(), Date = r.ReadInt32(), Year = r.ReadInt32(), ClubId = r.ReadInt32(),
            OtherClubId = r.ReadInt32(), PlayerId = r.ReadInt32(), A = r.ReadInt32(), B = r.ReadInt32(),
            PlayerName = Maybe(r),
        };

        private static CupState ReadCup(BinaryReader r) => new CupState
        {
            Cup = (Cup)r.ReadByte(),
            State = r.ReadString(),
            Phase = r.ReadByte(),
            Alive = Ints(r),
            Ties = Array(r, o => new Fixture
            {
                Id = o.ReadInt32(), Level = o.ReadByte(), Round = o.ReadByte(), Date = o.ReadInt32(), Home = o.ReadInt32(), Away = o.ReadInt32(),
                HomeGoals = o.ReadSByte(), AwayGoals = o.ReadSByte(), HomeYellows = o.ReadByte(),
                AwayYellows = o.ReadByte(), HomeReds = o.ReadByte(), AwayReds = o.ReadByte(), Cup = (Cup)o.ReadByte(),
                HomePens = o.ReadSByte(), AwayPens = o.ReadSByte(), ExtraTime = o.ReadBoolean(),
            }),
            ChampionId = r.ReadInt32(),
            Groups = r.ReadBoolean() ? Ints(r) : null,
        };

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
                WriteCupFields(o, f);
            });
        }

        private static void WriteClub(BinaryWriter w, ClubState c)
        {
            w.Write(c.Id);
            U8(w, c.Cohesion);
            Ints(w, c.LastEleven);
            w.Write(c.Cash);
            w.Write(c.TvPlus);
            w.Write(c.NextSearch);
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
            w.Write(p.OnLeave);
            w.Write(p.ClubId);
            w.Write(p.OwnerId);
            U16(w, p.Wage);
            w.Write(p.ContractYear);
            S8(w, p.Growth);
            S8(w, p.Talent);
            U8(w, p.Generation);
            w.Write(p.BornYear);
            Text(w, p.Name);
            w.Write(p.Joined);
            w.Write(p.PaidPrice);
            w.Write(p.CupGoals);
            w.Write(p.UncountedApps);
            w.Write(p.UncountedGoals);
            w.Write(p.Homegrown);
            w.Write(p.Debuted);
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
            w.Write(i.Past != null);
            if (i.Past != null)
            {
                WriteMemory(w, i.Past);
            }
            S8(w, i.PastLine);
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
            Text(w, r.ScorerName);
            w.Write(r.CoachOfYear);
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

        // an empty text was a null one
        private static string Maybe(BinaryReader r)
        {
            string text = r.ReadString();
            return text.Length == 0 ? null : text;
        }

        private static SaveSummary ReadHead(BinaryReader r, int format) => new SaveSummary
        {
            CoachName = r.ReadString(),
            ClubId = r.ReadInt32(),
            Level = r.ReadInt32(),
            Position = r.ReadInt32(),
            Year = r.ReadInt32(),
            Date = r.ReadInt32(),
            Round = r.ReadInt32(),
            Retired = format >= 7 && r.ReadBoolean(),
            Titles = format >= 7 ? r.ReadUInt16() : 0,
            FirstYear = format >= 7 ? r.ReadInt32() : 0,
        };

        // object initializers run top to bottom, so the order here is the order in the file
        // every field since MinFormat is there; a later one is read as: format >= N ? ... : default
        private static CareerState ReadState(BinaryReader r, int format) => new CareerState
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
            Clubs = Array(r, o => new ClubState
            {
                Id = o.ReadInt32(),
                Cohesion = o.ReadByte(),
                LastEleven = Ints(o),
                Cash = o.ReadInt32(),
                TvPlus = o.ReadInt32(),
                NextSearch = o.ReadInt32(),
            }),
            Players = Array(r, ReadPlayer),
            Inbox = new List<InboxItem>(Array(r, o => ReadItem(o, format))),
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
            CoachFace = r.ReadByte(),
            PresentationDue = r.ReadBoolean(),
            FarewellDue = r.ReadBoolean(),
            Spells = new List<Spell>(Array(r, ReadSpell)),
            Medals = new List<MedalState>(Array(r, o => new MedalState
            {
                Medal = (Medal)o.ReadByte(),
                Date = o.ReadInt32(),
                ClubId = o.ReadInt32(),
            })),
            Clippings = new List<Clipping>(Array(r, ReadClipping)),
            FrontUses = Ints(r),
            Rehearsal = Ints(r),
            RecentApproaches = Ints(r),
            Focus = (Focus)r.ReadByte(),
            FocusApproach = (Approach)r.ReadByte(),
            FocusDays = r.ReadUInt16(),
            PhysicalDays = r.ReadUInt16(),
            LastDuel = r.ReadSByte(),
            LastDuelDate = r.ReadInt32(),
            RehearsedWeek = r.ReadByte(),
            Promises = new List<Promise>(Array(r, o => new Promise
            {
                Id = o.ReadInt32(),
                PlayerId = o.ReadInt32(),
                Made = o.ReadInt32(),
                Done = o.ReadByte(),
                Needed = o.ReadByte(),
                RoundsLeft = o.ReadByte(),
                Kind = (PromiseKind)o.ReadByte(),
            })),
            NextPromiseId = r.ReadInt32(),
            WornFocus = r.ReadByte(),
            LastRound = new MoneyLine
            {
                Tv = r.ReadInt32(),
                Gate = r.ReadInt32(),
                WinBonus = r.ReadInt32(),
                Wages = r.ReadInt32(),
                Other = r.ReadInt32(),
            },
            RoundsInRed = r.ReadUInt16(),
            Bids = new List<Bid>(Array(r, o => new Bid
            {
                Id = o.ReadInt32(),
                PlayerId = o.ReadInt32(),
                ClubId = o.ReadInt32(),
                Price = o.ReadInt32(),
                Created = o.ReadInt32(),
                Deadline = o.ReadInt32(),
                Raised = o.ReadBoolean(),
                Loan = o.ReadBoolean(),
                Rescue = o.ReadBoolean(),
                Agreed = o.ReadBoolean(),
            })),
            Doors = new List<ClosedDoor>(Array(r, o => new ClosedDoor { PlayerId = o.ReadInt32(), Until = o.ReadInt32() })),
            Listings = new List<Listing>(Array(r, o => new Listing { PlayerId = o.ReadInt32(), Since = o.ReadInt32() })),
            Deals = new List<Deal>(Array(r, o => new Deal
            {
                Date = o.ReadInt32(),
                PlayerId = o.ReadInt32(),
                From = o.ReadInt32(),
                To = o.ReadInt32(),
                Price = o.ReadInt32(),
                Kind = (DealKind)o.ReadByte(),
            })),
            NextBidId = r.ReadInt32(),
            MarketOn = r.ReadBoolean(),
            Cups = new List<CupState>(Array(r, ReadCup)),
            DrawDue = r.ReadBoolean(),
            SeasonStart = r.ReadInt32(),
            CupHistory = new List<CupRecord>(Array(r, o => new CupRecord
            {
                Cup = (Cup)o.ReadByte(), Year = o.ReadInt32(), ClubId = o.ReadInt32(), Phase = o.ReadByte(),
                OpponentId = o.ReadInt32(), GoalsFor = o.ReadByte(), GoalsAgainst = o.ReadByte(), Won = o.ReadBoolean(),
                ByPens = o.ReadBoolean(), State = o.ReadString(),
            })),
            Leagues = new List<LeagueSummary>(Array(r, o => new LeagueSummary
            {
                Year = o.ReadInt32(), Level = o.ReadByte(), ChampionId = o.ReadInt32(), Points = o.ReadInt32(),
                ScorerId = o.ReadInt32(), ScorerClubId = o.ReadInt32(), ScorerGoals = o.ReadInt32(),
                ScorerName = Maybe(o),
            })),
            Legends = new List<Legend>(Array(r, o => new Legend
            {
                PlayerId = o.ReadInt32(), Generation = o.ReadInt32(), ClubId = o.ReadInt32(), FromYear = o.ReadInt32(),
                ToYear = o.ReadInt32(), Apps = o.ReadInt32(), Goals = o.ReadInt32(), Look = o.ReadInt32(), Name = Maybe(o),
            })),
            Memories = new List<Memory>(Array(r, ReadMemory)),
            Books = new List<ClubBook>(Array(r, ReadBook)),
            Sponsor = r.ReadBoolean() ? ReadDeal(r) : null,
            SponsorOffers = new List<SponsorDeal>(Array(r, ReadDeal)),
            OffersUntilRound = r.ReadByte(),
            House = new List<Youngster>(Array(r, ReadKid)),
            TrialYear = r.ReadInt32(),
            Candidates = new List<Youngster>(Array(r, ReadKid)),
            Coaches = format >= 7 ? new List<ExCoach>(Array(r, o => new ExCoach
            {
                ClubId = o.ReadInt32(), PlayerId = o.ReadInt32(), Generation = o.ReadInt32(), Since = o.ReadInt32(),
                Look = o.ReadInt32(), Apps = o.ReadInt32(), Goals = o.ReadInt32(), Name = Maybe(o),
            })) : new List<ExCoach>(),
        };

        private static Spell ReadSpell(BinaryReader r) => new Spell
        {
            ClubId = r.ReadInt32(),
            FromYear = r.ReadInt32(),
            ToYear = r.ReadInt32(),
            Ended = r.ReadBoolean(),
            Games = r.ReadUInt16(),
            Wins = r.ReadUInt16(),
            Draws = r.ReadUInt16(),
            Losses = r.ReadUInt16(),
            GoalsFor = r.ReadUInt16(),
            GoalsAgainst = r.ReadUInt16(),
            CleanSheets = r.ReadUInt16(),
            WinRun = r.ReadUInt16(),
            UnbeatenRun = r.ReadUInt16(),
            BestWinRun = r.ReadUInt16(),
            BestUnbeaten = r.ReadUInt16(),
            BestWin = ReadMark(r),
            WorstLoss = ReadMark(r),
            ScorerId = r.ReadInt32(),
            ScorerGoals = r.ReadUInt16(),
            ScorerYear = r.ReadInt32(),
            ScorerName = Maybe(r),
        };

        private static MatchMark ReadMark(BinaryReader r) => new MatchMark
        {
            OpponentId = r.ReadInt32(),
            Year = r.ReadInt32(),
            GoalsFor = r.ReadByte(),
            GoalsAgainst = r.ReadByte(),
        };

        private static Clipping ReadClipping(BinaryReader r) => new Clipping
        {
            Kind = (PageKind)r.ReadByte(),
            Front = (Front)r.ReadByte(),
            Variant = r.ReadUInt16(),
            Minute = r.ReadByte(),
            Stoppage = r.ReadByte(),
            Points = r.ReadByte(),
            Date = r.ReadInt32(),
            Year = r.ReadInt32(),
            Round = r.ReadByte(),
            Level = r.ReadByte(),
            ClubId = r.ReadInt32(),
            OpponentId = r.ReadInt32(),
            Home = r.ReadBoolean(),
            Derby = r.ReadBoolean(),
            GoalsFor = r.ReadByte(),
            GoalsAgainst = r.ReadByte(),
            PositionBefore = r.ReadByte(),
            Position = r.ReadByte(),
            Streak = r.ReadInt32(),
            PlayerId = r.ReadInt32(),
            PlayerGoals = r.ReadByte(),
            PlayerName = Maybe(r),
            Speech = r.ReadByte(),
            TableFrom = r.ReadByte(),
            Table = Ints(r),
            Scores = Ints(r),
            Cup = (Cup)r.ReadByte(),
            Steps = r.ReadSByte(),
        };

        private static LineupChoice ReadLineup(BinaryReader r) => new LineupChoice
        {
            Formation = r.ReadString(),
            Posture = (Posture)r.ReadByte(),
            Starters = Array(r, o => new SlotChoice { PlayerId = o.ReadInt32(), Row = o.ReadSByte(), Col = o.ReadSByte() }),
            Bench = Ints(r),
            Approach = (Approach)r.ReadByte(),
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
                Cup = (Cup)o.ReadByte(),
                HomePens = o.ReadSByte(),
                AwayPens = o.ReadSByte(),
                ExtraTime = o.ReadBoolean(),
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
            OnLeave = r.ReadBoolean(),
            ClubId = r.ReadInt32(),
            OwnerId = r.ReadInt32(),
            Wage = r.ReadUInt16(),
            ContractYear = r.ReadInt32(),
            Growth = r.ReadSByte(),
            Talent = r.ReadSByte(),
            Generation = r.ReadByte(),
            BornYear = r.ReadInt32(),
            Name = Maybe(r),
            Joined = r.ReadInt32(),
            PaidPrice = r.ReadInt32(),
            CupGoals = r.ReadInt32(),
            UncountedApps = r.ReadInt32(),
            UncountedGoals = r.ReadInt32(),
            Homegrown = r.ReadBoolean(),
            Debuted = r.ReadBoolean(),
        };

        private static InboxItem ReadItem(BinaryReader r, int format) => new InboxItem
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
            Past = format >= 7 && r.ReadBoolean() ? ReadMemory(r) : null,
            PastLine = format >= 7 ? r.ReadSByte() : -1,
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
            ScorerName = Maybe(r),
            CoachOfYear = r.ReadBoolean(),
        };
    }
}
