// The sponsor of the user's club (docs/design/club.md): three offers, one with no demand, one with a demand that
// halves the pay when missed and a bold one that leaves. Demands are judged on league rounds.
using System;
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        private const uint SponsorDraw = 2;
        private const int CidaBrand = 7;
        private const int PositionRound = 10, GoalsRound = 12, WinsInARow = 3, GoalsWanted = 20, AttackGames = 3,
            HomegrownGames = 5, CleanRounds = 5;

        private static readonly Demand[] MetaDemands =
            { Demand.PositionByRound10, Demand.AttackAtHome, Demand.HomegrownFive, Demand.NoRedFiveRounds, Demand.CupPhaseOne };

        private static readonly Demand[] BoldDemands =
            { Demand.ThreeWinsInARow, Demand.TwentyGoalsByRound12, Demand.PositionByRound10 };

        /// <summary>The 8 invented brands; SponsorDeal.Brand is the index.</summary>
        public static IReadOnlyList<Brand> Brands { get; } = new[]
        {
            new Brand { Name = "Guaraná do Bigode", Art = "bigode" },
            new Brand { Name = "Colchões Soneca", Art = "soneca" },
            new Brand { Name = "Funerária Boa Viagem", Art = "boaviagem" },
            new Brand { Name = "Parafusos Aperta Mais", Art = "parafuso" },
            new Brand { Name = "Rádio Roça", Art = "radioroca" },
            new Brand { Name = "Supermercado Leve Dois", Art = "levedois" },
            new Brand { Name = "Tratores Devagar", Art = "devagar" },
            new Brand { Name = "Pão de Queijo da Cida", Art = "cida" },
        };

        /// <param name="index">In State.SponsorOffers.</param>
        public MarketResult SignSponsor(int index)
        {
            if (ClubData == null || State.Sponsor != null || index < 0 || index >= State.SponsorOffers.Count)
            {
                return MarketResult.No("Não há proposta.");
            }
            SponsorDeal deal = State.SponsorOffers[index];
            State.Sponsor = deal;
            State.SponsorOffers.Clear();
            if (deal.Brand == CidaBrand)
            {
                foreach (int id in Squad(State.ClubId))
                {
                    PlayerState p = Player(id);
                    p.Morale = Morale(p.Morale + ClubData.CidaSquad);
                }
                SyncData();
            }
            return MarketResult.Yes("Fechado com " + Brands[deal.Brand].Name + ".");
        }

        /// <summary>How far the demand of the contract is; Text is empty without a sponsor.</summary>
        public (int Done, int Target, string Text) SponsorProgress
        {
            get
            {
                SponsorDeal deal = State.Sponsor;
                if (deal == null)
                {
                    return (0, 0, "");
                }
                int need = Need(deal.Demand);
                int done = deal.Met ? need : Math.Min(need, deal.Progress);
                return (done, need, DemandText(deal.Demand, deal.Target));
            }
        }

        /// <summary>The demand as the player reads it; target is SponsorDeal.Target.</summary>
        public static string DemandText(Demand demand, int target)
        {
            switch (demand)
            {
                case Demand.PositionByRound10: return $"Estar até o {target}º lugar na rodada {PositionRound}.";
                case Demand.ThreeWinsInARow: return $"Vencer {WinsInARow} seguidas.";
                case Demand.TwentyGoalsByRound12: return $"Fazer {GoalsWanted} gols até a rodada {GoalsRound}.";
                case Demand.AttackAtHome: return $"Começar {AttackGames} jogos em casa no ataque.";
                case Demand.HomegrownFive: return $"Usar alguém da base em {HomegrownGames} jogos.";
                case Demand.NoRedFiveRounds: return $"Passar {CleanRounds} rodadas sem cartão vermelho.";
                case Demand.CupPhaseOne: return "Passar da 1ª fase da copa.";
                default: return "Sem exigência.";
            }
        }

        private static int Need(Demand demand)
        {
            switch (demand)
            {
                case Demand.ThreeWinsInARow: return WinsInARow;
                case Demand.TwentyGoalsByRound12: return GoalsWanted;
                case Demand.AttackAtHome: return AttackGames;
                case Demand.HomegrownFive: return HomegrownGames;
                case Demand.NoRedFiveRounds: return CleanRounds;
                case Demand.None: return 0;
                default: return 1;
            }
        }

        /// <summary>A league round of the user: the pay, the demand, the offers' time and the monthly talk.</summary>
        internal void TickSponsor(Fixture fixture, FriendlyMatch match, RoundReport report)
        {
            if (ClubData == null || LevelOf(State.ClubId) == 0)
            {
                return;
            }
            SponsorDeal deal = State.Sponsor;
            if (deal != null)
            {
                // the round that misses is still paid in full
                int pay = deal.Failed ? deal.PerRound * ClubData.MissedPayPercent / 100 : deal.PerRound;
                Spend(State.ClubId, -pay);
                State.LastRound.Other = checked(State.LastRound.Other + pay);
                report.Sponsor = pay;
                if (!deal.Met && !deal.Failed && deal.Demand != Demand.None)
                {
                    Judge(deal, fixture, match);
                }
            }
            if (fixture.Round >= State.OffersUntilRound)
            {
                State.SponsorOffers.Clear();
            }
            if (!LeagueOver && fixture.Round % ClubData.TalkEveryRounds == 0)
            {
                if (State.Sponsor == null && State.SponsorOffers.Count == 0)
                {
                    OfferSponsors();
                }
                if (Talk != TalkTopic.None)
                {
                    ClubNotice("conversa-mes");
                }
            }
        }

        private void Judge(SponsorDeal deal, Fixture fixture, FriendlyMatch match)
        {
            bool home = fixture.Home == State.ClubId;
            int round = fixture.Round;
            // what is not settled by its date is settled by the last round
            bool late = LeagueOver;
            bool met = false, missed = false;
            switch (deal.Demand)
            {
                case Demand.PositionByRound10:
                    if (round >= PositionRound)
                    {
                        met = UserPosition() <= deal.Target;
                        missed = !met;
                    }
                    break;
                case Demand.ThreeWinsInARow:
                    deal.Progress = fixture.Winner == State.ClubId ? deal.Progress + 1 : 0;
                    met = deal.Progress >= WinsInARow;
                    break;
                case Demand.TwentyGoalsByRound12:
                    foreach (TableRow row in Table(fixture.Level))
                    {
                        if (row.ClubId == State.ClubId)
                        {
                            deal.Progress = row.GoalsFor;
                        }
                    }
                    met = deal.Progress >= GoalsWanted;
                    late |= round >= GoalsRound;
                    break;
                case Demand.AttackAtHome:
                    deal.Progress += home && State.Lineup.Posture >= Posture.Ofensiva ? 1 : 0;
                    met = deal.Progress >= AttackGames;
                    break;
                case Demand.HomegrownFive:
                    foreach (int id in Squad(State.ClubId))
                    {
                        if (Player(id).Homegrown && match.Live.State.Performances.ContainsKey(id))
                        {
                            deal.Progress++;
                            break;
                        }
                    }
                    met = deal.Progress >= HomegrownGames;
                    break;
                case Demand.NoRedFiveRounds:
                    missed = (home ? fixture.HomeReds : fixture.AwayReds) > 0;
                    deal.Progress += missed ? 0 : 1;
                    met = deal.Progress >= CleanRounds;
                    break;
                case Demand.CupPhaseOne:
                    Fixture tie = FirstNationalTie();
                    if (tie != null && tie.Played)
                    {
                        met = tie.Winner == State.ClubId;
                        missed = !met;
                    }
                    break;
            }
            deal.Met = met;
            deal.Failed = !met && (missed || late);
            if (deal.Failed && deal.Kind == SponsorKind.Bold)
            {
                State.Sponsor = null;
                State.Board = Bar(State.Board + ClubData.BoldBoard);
            }
        }

        private Fixture FirstNationalTie()
        {
            foreach (Fixture f in Ties(Cup.National, 1))
            {
                if (f.Home == State.ClubId || f.Away == State.ClubId)
                {
                    return f;
                }
            }
            return null;
        }

        private int LeagueRoundsPlayed()
        {
            int last = 0;
            foreach (Fixture f in State.Divisions[LevelOf(State.ClubId) - 1].Fixtures)
            {
                last = f.Played && f.Round > last ? f.Round : last;
            }
            return last;
        }

        // only what can still happen this season is asked for
        private bool CanAsk(Demand demand, int round)
        {
            switch (demand)
            {
                case Demand.PositionByRound10: return round < PositionRound;
                case Demand.TwentyGoalsByRound12: return round <= GoalsRound / 2;
                case Demand.HomegrownFive:
                    return round <= 14 && (State.House.Count > 0 || Array.Exists(State.Players, p => p.ClubId == State.ClubId && p.Homegrown));
                case Demand.CupPhaseOne: return AliveIn(Cup.National) && !(FirstNationalTie()?.Played ?? false);
                default: return round <= 13;
            }
        }

        /// <summary>One offer of each kind, from three different brands.</summary>
        internal void OfferSponsors()
        {
            if (ClubData == null || State.Sponsor != null || LevelOf(State.ClubId) == 0)
            {
                return;
            }
            ChaCha8Rng rng = SeedTree.Stream(State.Seed, ClubTag, SponsorDraw, State.Date, (uint)State.ClubId, null);
            var brands = new List<int>();
            for (int i = 0; i < Brands.Count; i++)
            {
                brands.Add(i);
            }
            int division = LevelOf(State.ClubId), round = LeagueRoundsPlayed();
            int fame = 100 + Math.Max(0, State.Reputation - ClubData.SponsorReputationFrom);
            State.SponsorOffers.Clear();
            foreach (SponsorKind kind in Enum.GetValues(typeof(SponsorKind)))
            {
                int pick = rng.RangeInclusive(0, brands.Count - 1);
                var deal = new SponsorDeal
                {
                    Brand = brands[pick],
                    Kind = kind,
                    PerRound = ClubData.SponsorPay[(int)kind] * ClubData.SponsorLevelPercent[division - 1] / 100 * fame / 100,
                    LastYear = State.Year,
                };
                brands.RemoveAt(pick);
                if (kind != SponsorKind.Calm)
                {
                    var possible = new List<Demand>();
                    foreach (Demand demand in kind == SponsorKind.Goal ? MetaDemands : BoldDemands)
                    {
                        if (CanAsk(demand, round))
                        {
                            possible.Add(demand);
                        }
                    }
                    // late in the season neither list may have one left: a run is always asked for
                    deal.Demand = possible.Count > 0 ? possible[rng.RangeInclusive(0, possible.Count - 1)]
                        : kind == SponsorKind.Goal ? Demand.NoRedFiveRounds : Demand.ThreeWinsInARow;
                    deal.Target = deal.Demand == Demand.PositionByRound10 ? State.Goal : Need(deal.Demand);
                }
                State.SponsorOffers.Add(deal);
            }
            State.OffersUntilRound = round + ClubData.SponsorOfferRounds;
        }
    }
}
