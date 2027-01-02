// The works of the user's club (docs/design/club.md): one job at a time, half paid at the start and half on delivery.
// Their effects are for the user's club only; each one is a function called in one place.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const int ClubTag = 45;
        private const uint LevelDraw = 1;

        // E06 does not exist without club.json or without the market
        private ClubRules ClubData => Market == null ? null : Content.ClubRules;

        /// <summary>From the book of the club, or worked out from division, strength and year.</summary>
        public int WorkLevel(int clubId, Work work)
        {
            if (ClubData == null)
            {
                return 0;
            }
            ClubBook book = State.Books.Find(b => b.ClubId == clubId);
            return book != null ? book.Levels[(int)work] : UsualLevels(clubId)[(int)work];
        }

        /// <summary>Of the next level of the user's club, in thousands; 0 at the top.</summary>
        public int WorkCost(Work work)
        {
            int division = ClubData == null ? 0 : LevelOf(State.ClubId);
            int level = division == 0 ? ClubRules.MaxLevel : WorkLevel(State.ClubId, work);
            return level >= ClubRules.MaxLevel ? 0
                : ClubData.Works[(int)work].Cost[level] * ClubData.CostLevelPercent[division - 1] / 100;
        }

        /// <summary>Half is paid now.</summary>
        public MarketResult StartWork(Work work)
        {
            if (ClubData == null || LevelOf(State.ClubId) == 0)
            {
                return MarketResult.No("Não há obras por aqui.");
            }
            ClubBook book = OpenBook();
            if (book.Building != 0)
            {
                return MarketResult.No("Uma obra por vez.");
            }
            int level = book.Levels[(int)work];
            if (level >= ClubRules.MaxLevel)
            {
                return MarketResult.No("Aqui não cabe mais nada.");
            }
            if (Cash < 0)
            {
                return MarketResult.No("Com o caixa no vermelho, nenhuma obra começa.");
            }
            int cost = WorkCost(work), half = cost / 2;
            if (Cash < half)
            {
                return MarketResult.No("Faltam " + MarketMath.Money(half - Cash) + " no caixa.");
            }
            Spend(State.ClubId, half);
            book.Building = (int)work + 1;
            book.RoundsLeft = ClubData.Works[(int)work].Rounds[level];
            book.Owed = cost - half;
            book.Stopped = false;
            return MarketResult.Yes("Obra começada. Faltam " + MarketMath.Money(book.Owed) + " na entrega.");
        }

        /// <summary>The user's club; null without works.</summary>
        public ClubBook Book => ClubData == null ? null : State.Books.Find(b => b.ClubId == State.ClubId);

        /// <summary>One round of the job: after the round's money, or on a Monday with no league (report null).</summary>
        internal void TickWorks(RoundReport report)
        {
            ClubBook book = Book;
            if (book == null || book.Building == 0)
            {
                return;
            }
            // in the red nothing moves
            book.Stopped = Cash < 0;
            if (book.Stopped)
            {
                return;
            }
            book.RoundsLeft = Math.Max(0, book.RoundsLeft - ClubData.IdleWeekRounds);
            if (book.RoundsLeft > 0)
            {
                return;
            }
            book.Stopped = Cash < book.Owed;
            if (book.Stopped)
            {
                return;
            }
            Spend(State.ClubId, book.Owed);
            var work = (Work)(book.Building - 1);
            Deliver(book);
            if (report != null)
            {
                report.Opened = work;
            }
            else
            {
                ClubNotice("obra-pronta");
            }
        }

        private void Deliver(ClubBook book)
        {
            var work = (Work)(book.Building - 1);
            int level = ++book.Levels[(int)work];
            book.Plaques.Add(new Plaque { Work = work, Level = level, Year = State.Year });
            book.Building = book.RoundsLeft = book.Owed = 0;
            book.Stopped = false;
            book.Delivered = State.Date;
        }

        /// <summary>The book is born with the levels the club had, and is saved from then on.</summary>
        private ClubBook OpenBook()
        {
            ClubBook book = State.Books.Find(b => b.ClubId == State.ClubId);
            if (book == null)
            {
                book = new ClubBook { ClubId = State.ClubId, Levels = UsualLevels(State.ClubId) };
                State.Books.Add(book);
            }
            return book;
        }

        // a sum in the range of the division by the place in strength, one more every few years, spread by a draw of the
        // club: the same draws come first every year, so a level never moves from one work to another
        private int[] UsualLevels(int clubId)
        {
            var levels = new int[ClubData.Works.Length];
            int division = LevelOf(clubId);
            if (division == 0)
            {
                return levels;
            }
            int[] clubs = State.Divisions[division - 1].ClubIds;
            int strength = Strength(clubId), weaker = 0;
            foreach (int other in clubs)
            {
                int theirs = Strength(other);
                weaker += theirs < strength || (theirs == strength && other > clubId) ? 1 : 0;
            }
            int[] range = ClubData.StartLevels[division - 1];
            int sum = range[0] + (range[1] - range[0]) * weaker / (clubs.Length - 1)
                + (State.Year - Content.SeasonYear) / ClubData.AiYearsPerLevel;
            ChaCha8Rng rng = SeedTree.Stream(State.Seed, ClubTag, LevelDraw, 0, (uint)clubId, null);
            var open = new List<int>();
            for (int point = 0; point < Math.Min(sum, levels.Length * ClubRules.MaxLevel); point++)
            {
                open.Clear();
                for (int i = 0; i < levels.Length; i++)
                {
                    if (levels[i] < ClubRules.MaxLevel)
                    {
                        open.Add(i);
                    }
                }
                levels[open[rng.RangeInclusive(0, open.Count - 1)]]++;
            }
            return levels;
        }

        /// <summary>Before the user leaves a club: the club finishes the job, and keeps its sponsor and its kids.</summary>
        private void LeaveClub()
        {
            ClubBook book = Book;
            if (book != null && book.Building != 0)
            {
                Deliver(book);
            }
            State.Sponsor = null;
            State.SponsorOffers.Clear();
            State.House.Clear();
            State.Candidates.Clear();
        }

        /// <summary>The first day of a year at the user's club: its book and the three sponsor offers.</summary>
        private void StartClubYear()
        {
            if (ClubData == null || LevelOf(State.ClubId) == 0)
            {
                return;
            }
            // a contract lasts one year
            State.Sponsor = null;
            State.SponsorOffers.Clear();
            OpenBook();
            OfferSponsors();
            if (Talk != TalkTopic.None)
            {
                ClubNotice("conversa-mes");
            }
        }

        // the texts of these notices come with the events of E06: until then nothing is posted
        private void ClubNotice(string eventId)
        {
            if (Content.FindEvent(eventId)?.Notice == true)
            {
                PostNotice(eventId);
            }
        }

        private int UserLevel(Work work) => LevelOf(State.ClubId) == 0 ? 0 : WorkLevel(State.ClubId, work);

        /// <summary>Of the takings: 100 for everyone but the user's club.</summary>
        internal int GatePercent(int clubId)
        {
            if (ClubData == null || clubId != State.ClubId)
            {
                return 100;
            }
            bool building = Book?.Building == (int)Work.Stands + 1;
            return 100 + ClubData.GatePerStands * UserLevel(Work.Stands) + (building ? ClubData.GateWhileBuilding : 0);
        }

        /// <summary>Of the injury risk of the user's players, at home.</summary>
        internal int InjuryPercent(Fixture fixture, int clubId) =>
            ClubData == null || clubId != State.ClubId || fixture.Home != clubId
                ? 100
                : 100 + ClubData.InjuryPerPitch * UserLevel(Work.Pitch);

        /// <summary>Extra rehearsal of a day of tactical focus.</summary>
        internal int DrillBonusToday()
        {
            int every = ClubData == null ? 0 : ClubData.DrillEveryDays[UserLevel(Work.Training)];
            return every > 0 && State.FocusDays % every == 0 ? 1 : 0;
        }

        /// <summary>Extra condition of a day without a match.</summary>
        internal int ConditionBonus() =>
            ClubData != null && UserLevel(Work.Training) >= ClubData.TrainingConditionLevel ? 1 : 0;

        /// <summary>Added to the morale the user's squad drifts back to.</summary>
        internal int MoraleBonus() => ClubData == null ? 0 : ClubData.MoralePerLockers * UserLevel(Work.Lockers);
    }
}
