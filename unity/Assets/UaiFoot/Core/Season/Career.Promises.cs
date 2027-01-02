// Personalities and the word given to a player (docs/design/tactics.md). Without tactics.json both do nothing.
using System;
using System.Collections.Generic;
using System.Linq;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const string PromiseKeptEvent = "promessa-cumprida";
        private const string PromiseChaseEvent = "cobranca-promessa";
        private const uint ChaseDraw = 2;
        private const int LeaderHigh = 70;
        private const int LeaderLow = 30;
        private const int LeaderPull = 3;
        private const int PartyMorale = 2;
        private const int PartyCondition = 3;

        // the user's players who could not play today, noted before the match changes bans and injuries
        private readonly HashSet<int> _sidelined = new HashSet<int>();

        public Trait TraitOf(int playerId) => Content.TraitOf(playerId);

        /// <summary>By rounds left, then Id.</summary>
        public IReadOnlyList<Promise> OpenPromises =>
            State.Promises.OrderBy(p => p.RoundsLeft).ThenBy(p => p.Id).ToList();

        /// <summary>The players whose promise this lineup breaks today: only in the last round of the term.</summary>
        public IReadOnlyList<int> PromisesAtRisk(LineupChoice choice)
        {
            var risk = new List<int>();
            if (choice?.Starters == null)
            {
                return risk;
            }
            foreach (Promise p in OpenPromises)
            {
                // no lineup breaks a word about the contract
                if (p.Kind == PromiseKind.Renew || p.RoundsLeft > 1 || !IsAvailable(p.PlayerId))
                {
                    continue;
                }
                // who sits on the bench may still come on
                bool breaks = p.Kind == PromiseKind.Rest
                    ? choice.Starters.Any(s => s.PlayerId == p.PlayerId) || (choice.Bench?.Contains(p.PlayerId) ?? false)
                    : p.Done + (StartsFor(p, choice) ? 1 : 0) < p.Needed;
                if (breaks && !risk.Contains(p.PlayerId))
                {
                    risk.Add(p.PlayerId);
                }
            }
            return risk;
        }

        private bool StartsFor(Promise promise, LineupChoice choice)
        {
            foreach (SlotChoice s in choice.Starters)
            {
                if (s.PlayerId == promise.PlayerId)
                {
                    return promise.Kind != PromiseKind.Place
                        || Positions.FamiliarityOf(Data.GetPlayer(s.PlayerId), SlotPosition(s.Row, s.Col)) == 0;
                }
            }
            return false;
        }

        internal enum MoraleCause { Result, Goal, Bench, Focus, Event, Promise }

        /// <summary>Every automatic morale change goes through here.</summary>
        internal int TraitMorale(int playerId, int change, MoraleCause cause)
        {
            if (Data.Plan == null)
            {
                return change;
            }
            switch (TraitOf(playerId))
            {
                case Trait.Hothead:
                    return cause == MoraleCause.Result ? change * 2 : change;
                case Trait.Vain:
                    return cause == MoraleCause.Goal || (cause == MoraleCause.Bench && change < 0) ? change * 2 : change;
                case Trait.Quiet:
                    // half of everything, but a broken word weighs a third more
                    return cause == MoraleCause.Promise && change < 0 ? change * 4 / 3 : change / 2;
                default:
                    return change;
            }
        }

        /// <summary>The morale the user's squad drifts back to: its leaders pull it up or down.</summary>
        internal int MoraleTargetFor(int clubId)
        {
            int target = Tuning.MoraleTarget;
            if (Data.Plan == null || clubId != State.ClubId)
            {
                return target;
            }
            bool high = false, low = false;
            foreach (int id in Squad(clubId))
            {
                if (TraitOf(id) == Trait.Leader)
                {
                    int morale = Player(id).Morale;
                    high |= morale >= LeaderHigh;
                    low |= morale <= LeaderLow;
                }
            }
            return target + (high ? LeaderPull : 0) - (low ? LeaderPull : 0);
        }

        /// <summary>Who likes a party celebrates the user's win of today.</summary>
        internal void TraitAfterWin()
        {
            if (Data.Plan == null || LevelOf(State.ClubId) == 0)
            {
                return;
            }
            Fixture today = Array.Find(State.Divisions[LevelOf(State.ClubId) - 1].Fixtures,
                f => f.Date == State.Date && f.Played && (f.Home == State.ClubId || f.Away == State.ClubId));
            if (today == null || (today.Home == State.ClubId) != today.HomeGoals > today.AwayGoals
                || today.HomeGoals == today.AwayGoals)
            {
                return;
            }
            foreach (int id in Squad(State.ClubId))
            {
                if (TraitOf(id) == Trait.Partygoer)
                {
                    PlayerState p = Player(id);
                    p.Morale = Morale(p.Morale + PartyMorale);
                    if (p.InjuredUntil == 0)
                    {
                        p.Condition = Bar(p.Condition - PartyCondition);
                    }
                }
            }
        }

        private static PromiseKind KindOf(string word) =>
            word == "starter" ? PromiseKind.Starter : word == "place" ? PromiseKind.Place
            : word == "renew" ? PromiseKind.Renew : PromiseKind.Rest;

        /// <summary>A free slot, and no open word to this player that the new one repeats or contradicts.</summary>
        internal bool CanPromise(int playerId, PromiseKind kind) =>
            Data.Plan != null && (kind != PromiseKind.Renew || CanRenew(playerId)) && LevelOf(State.ClubId) != 0
            && State.Promises.Count < Data.Plan.PromiseMax && Contains(Squad(State.ClubId), playerId)
            && !State.Promises.Exists(p => p.PlayerId == playerId
                && (p.Kind == kind || p.Kind == PromiseKind.Rest || kind == PromiseKind.Rest));

        // a word to renew only makes sense for who is ours and in the last year
        private bool CanRenew(int playerId)
        {
            PlayerState p = FindPlayer(playerId);
            return Market != null && p != null && p.OwnerId == State.ClubId && p.ContractYear <= State.Year;
        }

        // kept the day the contract is signed
        private void KeepRenewal(int playerId)
        {
            Promise promise = State.Promises.Find(x => x.PlayerId == playerId && x.Kind == PromiseKind.Renew);
            if (promise != null)
            {
                State.Promises.Remove(promise);
                KeepWord(promise);
            }
        }

        internal void AddPromise(int playerId, PromiseKind kind)
        {
            if (!CanPromise(playerId, kind))
            {
                return;
            }
            bool starts = kind == PromiseKind.Starter || kind == PromiseKind.Place;
            State.Promises.Add(new Promise
            {
                Id = State.NextPromiseId++,
                PlayerId = playerId,
                Kind = kind,
                Made = State.Date,
                Needed = starts ? Data.Plan.PromiseStarts : 1,
                RoundsLeft = kind == PromiseKind.Rest ? 1 : Data.Plan.PromiseRounds,
            });
        }

        private void NoteSidelined()
        {
            _sidelined.Clear();
            foreach (Promise p in State.Promises)
            {
                if (!IsAvailable(p.PlayerId))
                {
                    _sidelined.Add(p.PlayerId);
                }
            }
        }

        internal void CheckPromises(Fixture userFixture, FriendlyMatch match, RoundReport report)
        {
            if (Data.Plan == null || State.Promises.Count == 0)
            {
                return;
            }
            var kept = new List<Promise>();
            var broken = new List<Promise>();
            foreach (Promise p in State.Promises.ToArray())
            {
                // a round he could not play does not count against the word
                if (p.Kind != PromiseKind.Renew && _sidelined.Contains(p.PlayerId))
                {
                    continue;
                }
                match.Live.State.Performances.TryGetValue(p.PlayerId, out Performance played);
                if (p.Kind == PromiseKind.Rest)
                {
                    p.Done = played == null ? 1 : 0;
                }
                else if (p.Kind != PromiseKind.Renew && played != null && played.Starter && StartsFor(p, State.Lineup))
                {
                    p.Done++;
                }
                p.RoundsLeft--;
                if (p.Done >= p.Needed)
                {
                    kept.Add(p);
                    State.Promises.Remove(p);
                    KeepWord(p);
                }
                else if (p.RoundsLeft <= 0)
                {
                    broken.Add(p);
                    State.Promises.Remove(p);
                    BreakWord(p);
                }
            }
            report.Kept = kept;
            report.Broken = broken;
        }

        private void KeepWord(Promise promise)
        {
            foreach (int id in Squad(State.ClubId))
            {
                bool him = id == promise.PlayerId;
                PlayerState p = Player(id);
                p.Morale = Morale(p.Morale + TraitMorale(id,
                    him ? Data.Plan.PromiseKeptPlayer : Data.Plan.PromiseKeptSquad, him ? MoraleCause.Promise : MoraleCause.Event));
            }
            State.Scheduled.Add(new Scheduled { EventId = PromiseKeptEvent, Date = State.Date + 1, PlayerId = promise.PlayerId });
        }

        private void BreakWord(Promise promise)
        {
            bool leader = TraitOf(promise.PlayerId) == Trait.Leader;
            foreach (int id in Squad(State.ClubId))
            {
                PlayerState p = Player(id);
                if (id == promise.PlayerId)
                {
                    p.Morale = Morale(p.Morale + TraitMorale(id, Data.Plan.PromiseBrokenPlayer, MoraleCause.Promise));
                }
                else if (leader)
                {
                    p.Morale = Morale(p.Morale + TraitMorale(id, Data.Plan.PromiseBrokenSquadLeader, MoraleCause.Event));
                }
            }
            int[] days = Data.Plan.PromiseChaseDays;
            int date = State.Date
                + SeedTree.Stream(State.Seed, TacticsTag, ChaseDraw, State.Date, (uint)promise.Id, null).RangeInclusive(days[0], days[1]);
            // nothing arrives on a match day: the eve keeps him within the term
            if (Array.Exists(State.Divisions[LevelOf(State.ClubId) - 1].Fixtures, f => f.Date == date))
            {
                date--;
            }
            State.Scheduled.Add(new Scheduled { EventId = PromiseChaseEvent, Date = date, PlayerId = promise.PlayerId });
        }

        /// <summary>A new club or a new season: the words given are forgotten, at no cost.</summary>
        internal void DropPromises() => State.Promises.Clear();
    }
}
