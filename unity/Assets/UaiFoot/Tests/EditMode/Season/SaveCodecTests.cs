using System;
using System.Collections;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class SaveCodecTests
    {
        [Test]
        public void Crc32_MatchesTheKnownValue()
        {
            byte[] bytes = System.Text.Encoding.ASCII.GetBytes("123456789");
            Assert.AreEqual(0xCBF43926u, SaveCodec.Crc32(bytes, bytes.Length));
        }

        [Test]
        public void HandBuiltState_HasNoFieldLeftAtItsDefault()
        {
            // a new field in the state fails here first, and then in the round trip if the codec forgets it
            AssertNothingDefault(State(), "state");
            AssertNothingDefault(Summary(), "summary");
        }

        [Test]
        public void WriteThenRead_KeepsEveryField()
        {
            byte[] bytes = SaveCodec.Write(State(), Summary());

            Assert.AreEqual(LoadError.None, SaveCodec.Read(bytes, out CareerState state));
            Assert.AreEqual(LoadError.None, SaveCodec.ReadSummary(bytes, out SaveSummary summary));

            CollectionAssert.AreEqual(Dump(State()), Dump(state));
            CollectionAssert.AreEqual(Dump(Summary()), Dump(summary));
            CollectionAssert.AreEqual(bytes, SaveCodec.Write(state, summary));
        }

        [Test]
        public void AnyByteChanged_IsRefused()
        {
            byte[] bytes = SaveCodec.Write(State(), Summary());
            Assert.Greater(bytes.Length, 500);

            for (int i = 0; i < 500; i++)
            {
                byte[] broken = (byte[])bytes.Clone();
                int at = i * bytes.Length / 500;
                broken[at] ^= 0x5A;

                Assert.AreNotEqual(LoadError.None, SaveCodec.Read(broken, out CareerState state), "byte " + at);
                Assert.IsNull(state);
                Assert.AreNotEqual(LoadError.None, SaveCodec.ReadSummary(broken, out _), "byte " + at);
            }
        }

        [Test]
        public void CutShort_IsRefused()
        {
            byte[] bytes = SaveCodec.Write(State(), Summary());

            for (int i = 0; i < 20; i++)
            {
                byte[] cut = bytes.Take(i * bytes.Length / 20).ToArray();
                Assert.AreEqual(i == 0 ? LoadError.Empty : LoadError.Damaged, SaveCodec.Read(cut, out _), cut.Length + " bytes");
            }
            Assert.AreEqual(LoadError.Damaged, SaveCodec.Read(bytes.Take(bytes.Length - 1).ToArray(), out _));
        }

        [Test]
        public void NewerFormat_SaysTooNew()
        {
            byte[] bytes = SaveCodec.Write(State(), Summary());
            BitConverter.GetBytes(999).CopyTo(bytes, 4);

            Assert.AreEqual(LoadError.TooNew, SaveCodec.Read(Sealed(bytes), out CareerState state));
            Assert.IsNull(state);
            Assert.AreEqual(LoadError.TooNew, SaveCodec.ReadSummary(bytes, out _));
        }

        [Test]
        public void GoodChecksumOverABadBody_IsDamaged_NotACrash()
        {
            byte[] bytes = SaveCodec.Write(State(), Summary());
            // the coach name's length, first byte of the body
            bytes[12] = 0xFF;
            bytes[13] = 0xFF;

            Assert.AreEqual(LoadError.Damaged, SaveCodec.Read(Sealed(bytes), out _));
        }

        [Test]
        public void SaveAndOpenEveryDay_EndsTheSeasonWithTheSameBytes()
        {
            Career straight = TestFiles.NewCareer(11, TestFiles.Content.Divisions[2].ClubIds[0]);
            Career reopened = TestFiles.NewCareer(11, TestFiles.Content.Divisions[2].ClubIds[0]);
            bool running = true;
            for (int day = 0; running; day++)
            {
                Assert.Less(day, 400, "the season does not end");
                running = SeasonDay.Live(straight, i => SeasonDay.AnyOption(straight, i));
                SeasonDay.Live(reopened, i => SeasonDay.AnyOption(reopened, i));
                Assert.AreEqual(LoadError.None, SaveCodec.Read(SaveCodec.Write(reopened.State, Summary()), out CareerState state));
                reopened = Career.Resume(TestFiles.Content, state);
            }

            byte[] end = SaveCodec.Write(straight.State, Summary());
            CollectionAssert.AreEqual(end, SaveCodec.Write(reopened.State, Summary()));
            TestContext.WriteLine("Save at the end of a season: " + end.Length + " bytes");
            Assert.LessOrEqual(end.Length, 170000);
        }

        [Test]
        public void WithCups_SaveAndOpenEveryDay_EndsTheSeasonWithTheSameBytes()
        {
            int club = TestFiles.WithCups.Divisions[2].ClubIds[0];
            Career straight = Career.Start(TestFiles.WithCups, 11, "Téc. Uai", club);
            Career reopened = Career.Start(TestFiles.WithCups, 11, "Téc. Uai", club);
            bool running = true;
            for (int day = 0; running; day++)
            {
                Assert.Less(day, 400, "the season does not end");
                running = SeasonDay.Live(straight, i => SeasonDay.AnyOption(straight, i));
                SeasonDay.Live(reopened, i => SeasonDay.AnyOption(reopened, i));
                Assert.AreEqual(LoadError.None, SaveCodec.Read(SaveCodec.Write(reopened.State, Summary()), out CareerState state));
                reopened = Career.Resume(TestFiles.WithCups, state);
            }

            byte[] end = SaveCodec.Write(straight.State, Summary());
            CollectionAssert.AreEqual(end, SaveCodec.Write(reopened.State, Summary()));
            TestContext.WriteLine("Save with cups at the end of a season: " + end.Length + " bytes");
            Assert.LessOrEqual(end.Length, 170000);
        }

        /// <summary>Puts the checksum back after a change made on purpose.</summary>
        private static byte[] Sealed(byte[] bytes)
        {
            BitConverter.GetBytes(SaveCodec.Crc32(bytes, bytes.Length - 4)).CopyTo(bytes, bytes.Length - 4);
            return bytes;
        }

        private static SaveSummary Summary() => new SaveSummary
        {
            CoachName = "Zé Uai", ClubId = 52, Level = 3, Position = 7, Year = 2027, Date = 20900, Round = 9, Retired = true, Titles = 3,
            FirstYear = 2027,
        };

        /// <summary>Every field with a value that is not what a new object has.</summary>
        private static CareerState State()
        {
            Fixture Game(int id) => new Fixture
            {
                Id = 2027400 + id, Level = 3, Round = 19, Date = 21000 + id, Home = 52, Away = 61,
                HomeGoals = 4, AwayGoals = 1, HomeYellows = 2, AwayYellows = 3, HomeReds = 1, AwayReds = 2,
                Cup = Cup.National, HomePens = 4, AwayPens = 3, ExtraTime = true,
            };
            PlayerState Man(int id) => new PlayerState
            {
                Id = id, Condition = 80, Morale = 55, InjuredUntil = 20910, Suspended = 1, Yellows = 2, Streak = 3,
                LastPlayed = 20899, Apps = 12, Goals = 5, Assists = 4, RatingSum = 90, RatingCount = 12, UnusedInRow = 1,
                LastGoals = 2, LastRating = 7, OnLeave = true, ClubId = 52, OwnerId = 61, Wage = 12, ContractYear = 2028,
                Growth = -3, Talent = 9, Generation = 1, BornYear = 2010, Name = "Garoto Novo", Joined = 20880, PaidPrice = 580,
                CupGoals = 3, UncountedApps = 2, UncountedGoals = 1, Homegrown = true, Debuted = true,
            };
            return new CareerState
            {
                Seed = ulong.MaxValue - 5, CoachName = "Zé Uai", Reputation = 35, Year = 2027, Date = 20900,
                Phase = CareerPhase.Unemployed, ClubId = 52, Board = 61, Crowd = 49, Pressure = BoardPressure.Ultimatum,
                PressurePoints = 4, PressureGames = 3, GamesInCharge = 8, Goal = 16, ResultStreak = -3,
                Lineup = new LineupChoice
                {
                    Formation = "4-4-2",
                    Posture = Posture.Ofensiva,
                    Starters = new[] { new SlotChoice { PlayerId = 7, Row = -1, Col = -1 }, new SlotChoice { PlayerId = 8, Row = 2, Col = 3 } },
                    Bench = new[] { 9, 10 },
                    Approach = Approach.Wings,
                },
                Divisions = new[] { new DivisionState { Level = 3, ClubIds = new[] { 52, 61 }, Fixtures = new[] { Game(1), Game(2) } } },
                Pool = new[] { 3, 4 },
                Clubs = new[] { new ClubState { Id = 52, Cohesion = 55, LastEleven = new[] { 7, 8 }, Cash = -40, TvPlus = 5, NextSearch = 20905 } },
                Players = Enumerable.Range(1, 40).Select(Man).ToArray(),
                Inbox = new List<InboxItem>
                {
                    new InboxItem
                    {
                        Id = 3, EventId = "vaca", PlayerId = -1, OpponentId = 61, Created = 20898, Deadline = 20901,
                        Chosen = -2, Outcome = 14, Read = true, PastLine = 4,
                        Past = new Memory
                        {
                            Kind = MemoryKind.Sold, Date = 20500, Year = 2026, ClubId = 52, OtherClubId = 61, PlayerId = 7,
                            A = 3, B = 1, PlayerName = "Ronto",
                        },
                    },
                },
                Scheduled = new List<Scheduled> { new Scheduled { EventId = "promessa", Date = 20905, PlayerId = 7 } },
                Seen = new List<Seen> { new Seen { EventId = "vaca", Date = 20898 } },
                History = new List<SeasonRecord>
                {
                    new SeasonRecord
                    {
                        Year = 2027, Level = 3, ClubId = 52, Position = 2, Points = 41, Goal = 16, Champion = true,
                        Promoted = true, Relegated = true, Sacked = true, ScorerId = 7, ScorerGoals = 13, ScorerName = "Ronto",
                        CoachOfYear = true,
                    },
                },
                NextItemId = 4,
                OfferClubIds = new[] { 61, 62 },
                CoachFace = 5,
                PresentationDue = true,
                FarewellDue = true,
                Spells = new List<Spell>
                {
                    new Spell
                    {
                        ClubId = 52, FromYear = 2027, ToYear = 2028, Ended = true, Games = 20, Wins = 9, Draws = 5,
                        Losses = 6, GoalsFor = 30, GoalsAgainst = 22, CleanSheets = 4, WinRun = 1,
                        UnbeatenRun = 3, BestWinRun = 4, BestUnbeaten = 7, ScorerId = 7, ScorerGoals = 11,
                        ScorerYear = 2027, ScorerName = "Ronto",
                        BestWin = new MatchMark { OpponentId = 61, Year = 2027, GoalsFor = 5, GoalsAgainst = 1 },
                        WorstLoss = new MatchMark { OpponentId = 62, Year = 2028, GoalsFor = 1, GoalsAgainst = 4 },
                    },
                },
                Medals = new List<MedalState> { new MedalState { Medal = Medal.Derby, Date = 20899, ClubId = 52 } },
                Clippings = new List<Clipping>
                {
                    new Clipping
                    {
                        Kind = PageKind.SeasonEnd, Front = Front.Title, Variant = 3, Minute = 90, Stoppage = 2, Points = 41, Date = 20899, Year = 2027, Round = 19, Level = 3, ClubId = 52,
                        OpponentId = 61, Home = true, Derby = true, GoalsFor = 2, GoalsAgainst = 1, PositionBefore = 3,
                        Position = 1, Streak = -2, PlayerId = 7, PlayerName = "Ronto", PlayerGoals = 2, Speech = 2, TableFrom = 1,
                        Table = new[] { 52, 41 }, Scores = new[] { 61, 62, 0, 1 },
                        Cup = Cup.National, Steps = -2,
                    },
                },
                FrontUses = new[] { 1, 2 },
                Rehearsal = new[] { 60, 40, 20, 20, 100 },
                RecentApproaches = new[] { -1, 4, 4, 2 },
                Focus = Focus.Rest,
                FocusApproach = Approach.LongBall,
                FocusDays = 11,
                PhysicalDays = 3,
                LastDuel = -1,
                LastDuelDate = 20897,
                RehearsedWeek = 18,
                Promises = new List<Promise>
                {
                    new Promise { Id = 1, PlayerId = 7, Made = 20890, Done = 1, Needed = 2, RoundsLeft = 3, Kind = PromiseKind.Place },
                    new Promise { Id = 2, PlayerId = 8, Made = 20891, Done = 1, Needed = 1, RoundsLeft = 1, Kind = PromiseKind.Rest },
                    new Promise { Id = 3, PlayerId = 9, Made = 20892, Done = 1, Needed = 2, RoundsLeft = 4, Kind = PromiseKind.Renew },
                },
                NextPromiseId = 4,
                WornFocus = 2,
                LastRound = new MoneyLine { Tv = 125, Gate = 196, WinBonus = 30, Wages = 249, Other = -5 },
                RoundsInRed = 2,
                Bids = new List<Bid>
                {
                    new Bid { Id = 4, PlayerId = 7, ClubId = 61, Price = 580, Created = 20895, Deadline = 20902, Raised = true, Loan = true, Rescue = true, Agreed = true },
                },
                Doors = new List<ClosedDoor> { new ClosedDoor { PlayerId = 8, Until = 20910 } },
                Listings = new List<Listing> { new Listing { PlayerId = 9, Since = 20899 } },
                Deals = new List<Deal>
                {
                    new Deal { Date = 20890, PlayerId = 10, From = 61, To = 52, Price = 435, Kind = DealKind.Loan },
                },
                NextBidId = 5,
                MarketOn = true,
                Cups = new List<CupState>
                {
                    new CupState
                    {
                        Cup = Cup.State, State = "MG", Phase = 2, Alive = new[] { 52, 61 }, Ties = new[] { Game(3) },
                        ChampionId = 52, Groups = new[] { 1 },
                    },
                },
                DrawDue = true,
                SeasonStart = 20850,
                CupHistory = new List<CupRecord>
                {
                    new CupRecord
                    {
                        Cup = Cup.National, Year = 2027, ClubId = 52, Phase = 3, OpponentId = 61, GoalsFor = 2,
                        GoalsAgainst = 1, Won = true, ByPens = true, State = "MG",
                    },
                },
                Leagues = new List<LeagueSummary>
                {
                    new LeagueSummary
                    {
                        Year = 2027, Level = 3, ChampionId = 52, Points = 41, ScorerId = 7, ScorerClubId = 61,
                        ScorerGoals = 13, ScorerName = "Ronto",
                    },
                },
                Legends = new List<Legend>
                {
                    new Legend
                    {
                        PlayerId = 7, Generation = 1, ClubId = 52, FromYear = 2027, ToYear = 2030, Apps = 90, Goals = 44,
                        Look = 5, Name = "Ronto",
                    },
                },
                Memories = new List<Memory>
                {
                    new Memory
                    {
                        Kind = MemoryKind.Signed, Date = 20899, Year = 2027, ClubId = 52, OtherClubId = 61, PlayerId = 7,
                        A = 2, B = 1, PlayerName = "Ronto",
                    },
                },
                Books = new List<ClubBook>
                {
                    new ClubBook
                    {
                        ClubId = 52, Levels = new[] { 1, 2, 3, 1, 2 }, Building = 3, RoundsLeft = 2, Owed = 225, Stopped = true, Delivered = 20890,
                        Plaques = new List<Plaque> { new Plaque { Work = Work.Training, Level = 2, Year = 2028 } },
                    },
                },
                Sponsor = Deal(1),
                SponsorOffers = new List<SponsorDeal> { Deal(2), Deal(3), Deal(4) },
                OffersUntilRound = 6,
                House = Enumerable.Range(1, 6).Select(i => new Youngster
                {
                    PlayerId = 900 + i, Growth = -12, Talent = 15, BornYear = 2011, Hint = 2, Name = "Menino " + i, Bonus = -3,
                }).ToList(),
                TrialYear = 2028,
                Candidates = new List<Youngster>
                {
                    new Youngster { PlayerId = 950, Growth = 1, Talent = 9, BornYear = 2010, Hint = 1, Name = "Candidato", Bonus = 2 },
                },
                Coaches = new List<ExCoach>
                {
                    new ExCoach
                    {
                        ClubId = 61, PlayerId = 7, Generation = 1, Since = 2028, Look = 33, Apps = 80, Goals = 12,
                        Name = "Ronto",
                    },
                },
            };
        }

        [Test]
        public void AFormatSixSave_Opens_PlaysARound_AndSavesInSeven()
        {
            byte[] old = System.IO.File.ReadAllBytes(TestFiles.PathOf("Tests/EditMode/Saves/format6.bytes"));
            Assert.AreEqual(6, BitConverter.ToInt32(old, 4));

            Assert.AreEqual(LoadError.None, SaveCodec.ReadSummary(old, out SaveSummary summary));
            Assert.AreEqual((false, 0, 0), (summary.Retired, summary.Titles, summary.FirstYear));
            Assert.AreEqual(LoadError.None, SaveCodec.Read(old, out CareerState state));
            Assert.AreEqual(0, state.Coaches.Count);
            Assert.IsTrue(state.Inbox.All(i => i.Past == null && i.PastLine == -1));
            Assert.IsTrue(state.Inbox.Any(i => i.Chosen == -1), "the file was written with messages open");

            Career career = Career.Resume(TestFiles.Everything, state);
            int played = career.State.Divisions[2].Fixtures.Count(f => f.Played);
            for (int day = 0; career.State.Divisions[2].Fixtures.Count(f => f.Played) == played; day++)
            {
                Assert.Less(day, 30);
                Assert.IsTrue(SeasonDay.Live(career, i => SeasonDay.AnyOption(career, i)));
            }

            byte[] now = SaveCodec.Write(career.State, summary);
            Assert.AreEqual(7, BitConverter.ToInt32(now, 4));
            Assert.AreEqual(LoadError.None, SaveCodec.Read(now, out _));
        }

        [Test]
        public void ARetiredCareer_DoesNotGoOn()
        {
            Career career = TestFiles.NewCareer(1, TestFiles.Content.Divisions[2].ClubIds[0]);
            career.State.Phase = CareerPhase.Retired;

            Assert.Throws<InvalidOperationException>(() => career.AdvanceDay());
            Assert.Throws<InvalidOperationException>(() => career.AcceptOffer(career.State.ClubId));
            Assert.Throws<InvalidOperationException>(() => career.StartNextSeason());
            Assert.Throws<InvalidOperationException>(() => career.Retire());
        }

        private static SponsorDeal Deal(int brand) => new SponsorDeal
        {
            Brand = brand, PerRound = 24, Target = 20, Progress = 7, LastYear = 2028, Kind = SponsorKind.Bold,
            Demand = Demand.TwentyGoalsByRound12, Met = true, Failed = true,
        };

        private static bool IsLeaf(Type type) => type.IsPrimitive || type.IsEnum || type == typeof(string);

        private static FieldInfo[] Fields(object o) => o.GetType().GetFields(BindingFlags.Public | BindingFlags.Instance);

        private static List<string> Dump(object root)
        {
            var lines = new List<string>();
            void Walk(object o, string path)
            {
                if (o == null || IsLeaf(o.GetType()))
                {
                    lines.Add(path + "=" + (o ?? "null"));
                }
                else if (o is IList list)
                {
                    lines.Add(path + ".Count=" + list.Count);
                    for (int i = 0; i < list.Count; i++)
                    {
                        Walk(list[i], path + "[" + i + "]");
                    }
                }
                else
                {
                    foreach (FieldInfo f in Fields(o))
                    {
                        Walk(f.GetValue(o), path + "." + f.Name);
                    }
                }
            }
            Walk(root, "");
            return lines;
        }

        private static void AssertNothingDefault(object o, string path)
        {
            object fresh = Activator.CreateInstance(o.GetType());
            foreach (FieldInfo f in Fields(o))
            {
                object value = f.GetValue(o);
                Assert.IsNotNull(value, path + "." + f.Name);
                if (value is IList list)
                {
                    Assert.Greater(list.Count, 0, path + "." + f.Name);
                    if (!IsLeaf(list[0].GetType()))
                    {
                        AssertNothingDefault(list[0], path + "." + f.Name);
                    }
                }
                else if (IsLeaf(f.FieldType))
                {
                    Assert.AreNotEqual(f.GetValue(fresh), value, path + "." + f.Name);
                }
                else
                {
                    AssertNothingDefault(value, path + "." + f.Name);
                }
            }
        }
    }
}
