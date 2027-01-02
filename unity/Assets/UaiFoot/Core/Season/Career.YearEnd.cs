// The end of the season and of a job: awards, reputation, promotion and relegation, offers and the next season.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const int DivisionSize = 20;

        /// <summary>3 offers, strong to weak.</summary>
        public static IReadOnlyList<JobOffer> OpeningOffers(SeasonContent content, ulong seed)
        {
            Tuning t = content.Tuning;
            DivisionInfo bottom = content.Divisions[content.Divisions.Count - 1];
            List<int> ranked = ByStrength(content, bottom.ClubIds);
            ChaCha8Rng rng = SeedTree.Stream(seed, SeasonTag, OfferDraw, Schedule.Day(content.SeasonYear, 1, 1), 0, null);
            JobOffer Pick(int from, int to)
            {
                int rank = rng.RangeInclusive(from, to);
                return new JobOffer { ClubId = ranked[rank - 1], Level = bottom.Level, Goal = Confidence.Goal(t, rank), StrengthRank = rank };
            }
            return new[]
            {
                Pick(t.OfferStrongFrom, t.OfferStrongTo),
                Pick(t.OfferStrongTo + 1, t.OfferMidTo),
                Pick(t.OfferMidTo + 1, t.OfferWeakTo),
            };
        }

        public IReadOnlyList<JobOffer> Offers
        {
            get
            {
                if (State.OfferClubIds.Length == 0)
                {
                    return Array.Empty<JobOffer>();
                }
                // after the season the offer is for the division the club will be in
                DivisionState[] divisions = State.Phase == CareerPhase.SeasonOver ? NextSeason().Divisions : State.Divisions;
                return Array.ConvertAll(State.OfferClubIds, id =>
                {
                    int rank = StrengthRank(divisions, id);
                    return new JobOffer { ClubId = id, Level = LevelIn(divisions, id), Goal = Confidence.Goal(Tuning, rank), StrengthRank = rank };
                });
            }
        }

        /// <summary>Takes over today, or next season after SeasonOver.</summary>
        public void AcceptOffer(int clubId)
        {
            StillWorking();
            if (Array.IndexOf(State.OfferClubIds, clubId) < 0)
            {
                throw new InvalidOperationException("No offer from club " + clubId);
            }
            DropDecisions();
            DropPromises();
            State.Bids.Clear();
            State.Doors.Clear();
            State.Listings.Clear();
            State.RoundsInRed = 0;
            if (State.ClubId != clubId)
            {
                LeaveClub();
            }
            State.ClubId = clubId;
            State.OfferClubIds = Array.Empty<int>();
            // StartNextSeason does the rest
            if (State.Phase == CareerPhase.SeasonOver)
            {
                return;
            }
            // what these players did before today was not for us
            foreach (int id in Squad(clubId))
            {
                SkipForLegend(Player(id));
            }
            State.Phase = CareerPhase.InSeason;
            State.PresentationDue = true;
            State.FarewellDue = false;
            ArriveAtClub();
            State.Goal = Confidence.Goal(Tuning, StrengthRank(State.Divisions, clubId));
            State.Lineup = DefaultChoice();
            StartWeeks();
            if (ClubData != null)
            {
                OpenBook();
            }
            PostNotice("bem-vindo", -1, State.Goal);
        }

        /// <summary>Null unless Phase is SeasonOver.</summary>
        public SeasonSummary Summary
        {
            get
            {
                if (State.Phase != CareerPhase.SeasonOver)
                {
                    return null;
                }
                SeasonRecord record = State.History[State.History.Count - 1];
                Next next = NextSeason();
                return new SeasonSummary
                {
                    Record = record,
                    Champions = Array.ConvertAll(State.Divisions, d => Table(d.Level)[0].ClubId),
                    Promoted = next.Promoted,
                    Relegated = next.Relegated,
                    BestPlayerId = BestPlayer(record.Level),
                    CoachOfYearClubId = CoachOfYear(record.Level),
                    ReputationChange = ReputationChange(record),
                    Sacked = record.Sacked,
                };
            }
        }

        /// <summary>Throws if the user was sacked and has no club.</summary>
        public void StartNextSeason()
        {
            StillWorking();
            if (State.Phase != CareerPhase.SeasonOver || State.ClubId < 0)
            {
                throw new InvalidOperationException("No next season to start.");
            }
            SeasonRecord record = State.History[State.History.Count - 1];
            Next next = NextSeason();
            ContinentalPlaces();
            TurnYear();
            State.Divisions = next.Divisions;
            State.Pool = next.Pool;
            State.Year++;
            State.Date = Schedule.StartOf(State.Year, Content.Cups);
            State.SeasonStart = State.Date;
            State.Phase = CareerPhase.Preseason;
            State.OfferClubIds = Array.Empty<int>();
            // the days drawn and the follow-ups belong to the season that ended
            State.Scheduled.Clear();
            bool stayed = State.ClubId == record.ClubId && !record.Sacked;
            if (stayed)
            {
                State.Board = record.Champion ? Tuning.BoardChampion
                    : record.Promoted ? Tuning.BoardPromoted
                    : record.Relegated ? Tuning.BoardRelegated
                    : record.Position <= record.Goal ? Tuning.BoardGoal
                    : Tuning.BoardMissed;
            }
            else
            {
                State.PresentationDue = true;
                State.FarewellDue = false;
                ArriveAtClub();
            }
            var stayedUp = new HashSet<int>();
            foreach (ClubState club in State.Clubs)
            {
                stayedUp.Add(club.Id);
            }
            EnrolClubs();
            StartContracts();
            RescueSquads();
            foreach (ClubState club in State.Clubs)
            {
                if (!stayedUp.Contains(club.Id))
                {
                    StartMoney(club.Id);
                }
            }
            SyncData();
            BuildSeason();
            ResetPeople(false);
            BuildCups();
            DropPromises();
            if (stayed)
            {
                AgeRehearsal();
            }
            else
            {
                StartWeeks();
            }
            SyncData();
            if (stayed)
            {
                Print(NewPage(PageKind.Opening, Front.SeasonOpening, State.ClubId));
            }
            AppointCoaches();
            if (!stayed)
            {
                PostNotice("bem-vindo", -1, State.Goal);
            }
            StartClubYear();
            AnnounceStateCup();
        }

        /// <summary>Phase = SeasonOver, Summary, History, reputation, offers.</summary>
        internal void CloseSeason()
        {
            CloseYearBook();
            DropDecisions();
            SeasonRecord record = Record();
            record.Champion = record.Position == 1;
            record.Promoted = record.Level > 1 && record.Position <= Tuning.PromotedCount;
            record.Relegated = record.Position > DivisionSize - Tuning.PromotedCount;
            record.Sacked = MustSack
                || (record.Relegated && record.Goal <= Tuning.SackRelegatedGoal)
                || record.Position - record.Goal >= Tuning.SackPositionsBelow;
            record.CoachOfYear = CoachOfYear(record.Level) == record.ClubId;
            PayYearEnd();
            State.History.Add(record);
            State.Reputation = Bar(State.Reputation + ReputationChange(record));
            State.Phase = CareerPhase.SeasonOver;
            State.Pressure = BoardPressure.None;
            State.PressurePoints = State.PressureGames = 0;
            State.OfferClubIds = Array.Empty<int>();

            RecordSeason(record);

            DivisionState[] next = NextSeason().Divisions;
            ChaCha8Rng rng = OfferRng();
            // out of the last division there is no championship to play: offers from it
            bool dropped = record.Relegated && record.Level == next.Length;
            if (record.Sacked)
            {
                PostNotice("demissao");
                RecordSacking(record);
                State.OfferClubIds = DrawOffers(rng, next, LevelsByReputation(), Tuning.OffersWhenSacked);
            }
            else if (dropped)
            {
                State.OfferClubIds = DrawOffers(rng, next, new[] { next.Length }, Tuning.OffersWhenSacked);
            }
            else if (record.Position <= record.Goal)
            {
                int level = LevelIn(next, State.ClubId);
                int[] levels = Array.FindAll(LevelsByReputation(), l => l <= level);
                State.OfferClubIds = DrawOffers(rng, next, levels, rng.RangeInclusive(0, Tuning.MaxYearEndOffers));
            }
            if (record.Sacked || dropped)
            {
                CurrentSpell().Ended = true;
                LeaveClub();
                State.ClubId = -1;
            }
        }

        /// <summary>Phase = Unemployed, offers, reputation.</summary>
        internal void SackUser()
        {
            DropDecisions();
            DropPromises();
            CountSquad();
            State.Bids.Clear();
            State.Doors.Clear();
            State.Listings.Clear();
            State.RoundsInRed = 0;
            SeasonRecord record = Record();
            record.Sacked = true;
            State.History.Add(record);
            State.Reputation = Bar(State.Reputation + Tuning.ReputationSacked);
            PostNotice("demissao");
            RecordSacking(record);
            State.OfferClubIds = DrawOffers(OfferRng(), State.Divisions, LevelsByReputation(), Tuning.OffersWhenSacked);
            LeaveClub();
            State.ClubId = -1;
            State.Phase = CareerPhase.Unemployed;
            State.Pressure = BoardPressure.None;
            State.PressurePoints = State.PressureGames = 0;
        }

        private void ArriveAtClub()
        {
            State.Board = Tuning.BoardStart;
            State.Crowd = Tuning.CrowdStart;
            State.GamesInCharge = 0;
            State.Pressure = BoardPressure.None;
            State.PressurePoints = State.PressureGames = State.ResultStreak = 0;
        }

        /// <summary>The user's season at the club so far; the scorer is the division's.</summary>
        private SeasonRecord Record()
        {
            int level = LevelOf(State.ClubId);
            var record = new SeasonRecord { Year = State.Year, Level = level, ClubId = State.ClubId, Goal = State.Goal };
            foreach (TableRow row in Table(level))
            {
                if (row.ClubId == State.ClubId)
                {
                    record.Position = row.Position;
                    record.Points = row.Points;
                }
            }
            IReadOnlyList<ScorerRow> scorers = Scorers(level, 1);
            record.ScorerId = scorers.Count > 0 ? scorers[0].PlayerId : -1;
            record.ScorerName = record.ScorerId < 0 ? null : NameOf(record.ScorerId);
            record.ScorerGoals = scorers.Count > 0 ? scorers[0].Goals : 0;
            return record;
        }

        /// <summary>Only the highest line of the table that fits.</summary>
        private int ReputationChange(SeasonRecord r) =>
            r.Sacked ? Tuning.ReputationSacked
            : r.Champion ? Tuning.ReputationChampion
            : r.Promoted ? Tuning.ReputationPromoted
            : r.Relegated ? Tuning.ReputationRelegated
            : r.Position <= r.Goal ? Tuning.ReputationGoal
            : Tuning.ReputationMissed;

        private int[] LevelsByReputation() =>
            State.Reputation < Tuning.OfferReputationB ? new[] { 3 }
            : State.Reputation < Tuning.OfferReputationA ? new[] { 2, 3 }
            : new[] { 1, 2 };

        private ChaCha8Rng OfferRng() => SeedTree.Stream(State.Seed, SeasonTag, OfferDraw, State.Date, 0, null);

        /// <summary>Clubs of those levels, never the user's own, strong to weak.</summary>
        private int[] DrawOffers(ChaCha8Rng rng, DivisionState[] divisions, int[] levels, int count)
        {
            var candidates = new List<int>();
            foreach (int level in levels)
            {
                candidates.AddRange(divisions[level - 1].ClubIds);
            }
            candidates.Remove(State.ClubId);
            var offers = new List<int>();
            while (offers.Count < count && candidates.Count > 0)
            {
                int i = (int)rng.Below((uint)candidates.Count);
                offers.Add(candidates[i]);
                candidates.RemoveAt(i);
            }
            return ByStrengthToday(offers).ToArray();
        }

        private sealed class Next
        {
            public DivisionState[] Divisions;
            public int[] Pool, Promoted, Relegated;
        }

        /// <summary>
        /// Who plays where next year, from the final tables: four down and four up; four of the strongest of the pool
        /// come into the last division. Changes nothing and always answers the same.
        /// </summary>
        private Next NextSeason()
        {
            int moving = Tuning.PromotedCount;
            var tables = Array.ConvertAll(State.Divisions, d => Table(d.Level));
            var clubs = Array.ConvertAll(State.Divisions, d => new List<int>(d.ClubIds));
            var promoted = new List<int>();
            var relegated = new List<int>();
            for (int i = 0; i < tables.Length; i++)
            {
                for (int k = 0; k < moving; k++)
                {
                    if (i > 0)
                    {
                        int up = tables[i][k].ClubId;
                        promoted.Add(up);
                        clubs[i].Remove(up);
                        clubs[i - 1].Add(up);
                    }
                    int down = tables[i][tables[i].Count - moving + k].ClubId;
                    relegated.Add(down);
                    clubs[i].Remove(down);
                    if (i + 1 < tables.Length)
                    {
                        clubs[i + 1].Add(down);
                    }
                }
            }
            List<int> strongest = ByStrengthToday(State.Pool);
            strongest.RemoveRange(Tuning.PoolTop, strongest.Count - Tuning.PoolTop);
            ChaCha8Rng rng = SeedTree.Stream(State.Seed, SeasonTag, PoolDraw, Schedule.Day(State.Year, 1, 1), 0, null);
            var pool = new List<int>(State.Pool);
            for (int k = 0; k < moving; k++)
            {
                int i = (int)rng.Below((uint)strongest.Count);
                int up = strongest[i];
                strongest.RemoveAt(i);
                promoted.Add(up);
                pool.Remove(up);
                clubs[clubs.Length - 1].Add(up);
            }
            pool.AddRange(relegated.GetRange(relegated.Count - moving, moving));
            pool.Sort();
            var divisions = new DivisionState[clubs.Length];
            for (int i = 0; i < clubs.Length; i++)
            {
                clubs[i].Sort();
                divisions[i] = new DivisionState { Level = i + 1, ClubIds = clubs[i].ToArray() };
            }
            return new Next { Divisions = divisions, Pool = pool.ToArray(), Promoted = promoted.ToArray(), Relegated = relegated.ToArray() };
        }

        /// <summary>The best mean rating with enough games; -1 if nobody has them.</summary>
        private int BestPlayer(int level)
        {
            int best = -1;
            long sum = 0, count = 1;
            foreach (int club in State.Divisions[level - 1].ClubIds)
            {
                foreach (int id in Squad(club))
                {
                    PlayerState p = Player(id);
                    // means compared without division
                    if (p.Apps >= Tuning.BestPlayerMinApps && p.RatingCount > 0 && p.RatingSum * count > sum * p.RatingCount)
                    {
                        best = id;
                        sum = p.RatingSum;
                        count = p.RatingCount;
                    }
                }
            }
            return best;
        }

        /// <summary>The club that finished furthest above where its strength put it; the better placed on a tie.</summary>
        private int CoachOfYear(int level)
        {
            int best = -1, gain = int.MinValue;
            foreach (TableRow row in Table(level))
            {
                int own = StrengthRank(State.Divisions, row.ClubId) - row.Position;
                if (own > gain)
                {
                    best = row.ClubId;
                    gain = own;
                }
            }
            return best;
        }

        /// <summary>1 = the strongest of its division.</summary>
        private int StrengthRank(DivisionState[] divisions, int clubId)
        {
            int level = LevelIn(divisions, clubId);
            return level == 0 ? 0 : ByStrengthToday(divisions[level - 1].ClubIds).IndexOf(clubId) + 1;
        }

        /// <summary>As <see cref="ByStrength"/>, by the squads of today.</summary>
        private List<int> ByStrengthToday(IEnumerable<int> clubs)
        {
            var list = new List<int>(clubs);
            list.Sort((a, b) =>
            {
                int difference = Strength(b).CompareTo(Strength(a));
                return difference != 0 ? difference : a.CompareTo(b);
            });
            return list;
        }

        /// <summary>Strongest first in the data; the lowest id on a tie.</summary>
        private static List<int> ByStrength(SeasonContent content, IEnumerable<int> clubs)
        {
            var list = new List<int>(clubs);
            list.Sort((a, b) =>
            {
                int difference = content.Base.GetClub(b).Strength.CompareTo(content.Base.GetClub(a).Strength);
                return difference != 0 ? difference : a.CompareTo(b);
            });
            return list;
        }
    }
}
