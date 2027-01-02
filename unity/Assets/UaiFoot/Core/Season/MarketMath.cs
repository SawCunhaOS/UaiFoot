// The accounts of the market as pure functions: the screens, the AI and the balance tool call the same ones
// (docs/design/market.md). Money is in thousands of reais, integers only.
using System;
using System.Collections.Generic;
using Newtonsoft.Json.Linq;

namespace UaiFoot.Core
{
    public enum PriceOffer { Bargain, Fair, Irresistible }

    public enum WageOffer { Fair, Raise, Promise }

    /// <summary>What the player weighs. Levels are 1..3, 1 the top one.</summary>
    public sealed class PlayerView
    {
        public int LevelNow, LevelNew, Reputation, Morale, BetterAtPosition;
        public bool ClearStarter;
    }

    public sealed class PlayerAnswer
    {
        public bool Yes;
        public int Score;
        /// <summary>In Portuguese, the heaviest first.</summary>
        public IReadOnlyList<(string Reason, int Points)> Reasons;
    }

    public static class MarketMath
    {
        /// <summary>Per round, by the strength in the natural position: a straight line between the points of the table.</summary>
        public static int Wage(MarketRules r, int strength, int level) =>
            Math.Max(1, Rounded(Curve(r.WageStrength, r.WageThousand, strength) * r.WageLevelPercent[level - 1], 100));

        // a straight line between the points of a table by strength
        private static int Curve(int[] at, int[] worth, int strength)
        {
            // past the top of the table the last slope goes on
            int i = 1;
            while (i < at.Length - 1 && strength > at[i])
            {
                i++;
            }
            int span = at[i] - at[i - 1];
            return strength <= at[0] ? worth[0]
                : Rounded(worth[i - 1] * span + (worth[i] - worth[i - 1]) * (strength - at[i - 1]), span);
        }

        /// <summary>From the price curve: 40 rounds of it, by age and contract, to the nearest step.</summary>
        public static int Value(MarketRules r, int strength, int age, bool lastYear)
        {
            int factor = r.AgeFactorPercent[r.AgeFactorPercent.Length - 1];
            for (int i = 0; i < r.AgeUpTo.Length; i++)
            {
                if (age <= r.AgeUpTo[i])
                {
                    factor = r.AgeFactorPercent[i];
                    break;
                }
            }
            long value = (long)Math.Max(1, Curve(r.WageStrength, r.ValueThousand, strength)) * r.ValueRounds * factor / 100;
            if (lastYear)
            {
                value = value * r.LastYearPercent / 100;
            }
            return Math.Max(r.ValueStep, Rounded(checked((int)value), r.ValueStep) * r.ValueStep);
        }

        /// <summary>What his club asks.</summary>
        public static int Asking(MarketRules r, int value, bool starterThere, bool benchedThere)
        {
            long asking = (long)value * r.AskingPercent / 100;
            if (starterThere)
            {
                asking = asking * r.StarterPercent / 100;
            }
            if (benchedThere)
            {
                asking = asking * r.BenchedPercent / 100;
            }
            return Rounded(checked((int)asking), r.ValueStep) * r.ValueStep;
        }

        /// <summary>The chance, shown as a number, that the club takes the offer.</summary>
        /// <param name="surplusThere">Points of strength they have to spare in the position.</param>
        public static int AcceptPercent(MarketRules r, PriceOffer offer, int surplusThere) =>
            offer == PriceOffer.Irresistible ? r.AcceptIrresistible
            : offer == PriceOffer.Fair ? r.AcceptFair
            : Math.Min(r.AcceptBargainMax, r.AcceptBargain + r.AcceptPerSurplus * Math.Max(0, surplusThere));

        /// <summary>No draw: who knows the account is never surprised.</summary>
        public static PlayerAnswer Answer(MarketRules r, PlayerView view, WageOffer offer)
        {
            var reasons = new List<(string Reason, int Points)>();
            int score = r.PlayerBase;
            void Add(string reason, int points)
            {
                score += points;
                reasons.Add((reason, points));
            }
            int steps = view.LevelNow - view.LevelNew;
            if (steps > 0)
            {
                Add("Vai subir de divisão", steps * r.LevelUpPoints);
            }
            else if (steps < 0)
            {
                Add("Não quer descer de divisão.", steps * r.LevelDownPoints);
            }
            if (view.Reputation / r.ReputationDivisor > 0)
            {
                Add("Gosta do seu trabalho", view.Reputation / r.ReputationDivisor);
            }
            if (view.ClearStarter)
            {
                Add("Tem vaga de titular", r.ClearStarterPoints);
            }
            if (view.BetterAtPosition >= r.BetterAtPosition)
            {
                Add("Quer jogar, e você tem dois melhores na posição.", -r.BetterPoints);
            }
            if (offer == WageOffer.Raise)
            {
                Add("O salário é melhor", r.RaisePoints);
            }
            if (offer == WageOffer.Promise)
            {
                Add("Você prometeu a vaga", r.PromisePoints);
            }
            if (view.Morale < r.LowMorale)
            {
                Add("Quer sair de onde está", r.LowMoralePoints);
            }
            bool yes = score > r.PlayerAbove;
            if (!yes && offer == WageOffer.Promise)
            {
                reasons.Add(("O salário ficou abaixo do que ele vale.", 0));
            }
            if (!yes && !reasons.Exists(x => x.Points < 0))
            {
                reasons.Add(("Ainda conhece pouco o seu trabalho.", 0));
            }
            // a stable order: by weight, then as added
            var ordered = new List<(string Reason, int Points)>(reasons.Count);
            foreach ((string Reason, int Points) item in reasons)
            {
                int i = ordered.Count;
                while (i > 0 && Math.Abs(ordered[i - 1].Points) < Math.Abs(item.Points))
                {
                    i--;
                }
                ordered.Insert(i, item);
            }
            return new PlayerAnswer { Yes = yes, Score = score, Reasons = ordered };
        }

        /// <summary>"R$ 35 mil", "R$ 1,2 mi"; the millions round up, so a shortfall is never understated.</summary>
        public static string Money(int thousand)
        {
            string sign = thousand < 0 ? "-" : "";
            int value = Math.Abs(thousand);
            if (value < 1000)
            {
                return sign + "R$ " + value + " mil";
            }
            int tenths = (value + 99) / 100;
            return sign + "R$ " + tenths / 10 + (tenths % 10 == 0 ? "" : "," + tenths % 10) + " mi";
        }

        // half up; only for values that are not negative
        private static int Rounded(int value, int by) => (value + by / 2) / by;
    }

    /// <summary>market.json, one field per key.</summary>
    public sealed class MarketRules
    {
        public int[] WageStrength, WageThousand, WageLevelPercent, AgeUpTo, AgeFactorPercent, PricePercent, Tv,
            GateLevelPercent, GateCrowdPercent, WinBonus, PrizeLevelPercent, ListedPercent, ListedDays, BidPercent,
            ContractYearsChance, PositionNeeds, GrowthAgeUpTo, GrowthMin, GrowthMax, TalentOver, RetirePercent,
            NewcomerAge, NewcomerBelow, NewcomerTalent, ValueThousand, StartWagePercent;
        public int HighCashRounds, RecentDays, NewcomerDays;
        public int BidDays, RescueDays, RescueOffers;
        public int ValueRounds, LastYearPercent, ValueStep, AskingPercent, StarterPercent, BenchedPercent, BenchedGames,
            AcceptBargain, AcceptPerSurplus, AcceptBargainMax, AcceptFair, AcceptIrresistible, PlayerBase, PlayerAbove,
            LevelUpPoints, LevelDownPoints, ReputationDivisor, ClearStarterPoints, BetterAtPosition, BetterPoints,
            RaisePoints, PromisePoints, LowMorale, LowMoralePoints, FairYears, RaiseYears, RaisePercent,
            PromiseWagePercent, GateBase, GatePerStrength, GateFromStrength, PrizePerPlace, StartCashRounds,
            MaxWagePercent, LowCashRounds, RedBoard, RedRounds, RefuseRescueBoard, ExpectedWinPercent, FirstWindowClosesRound,
            SecondWindowOpensAfterRound, SecondWindowClosesRound, LastDays, DoorDays, LoanFeePercent, LoanWagePercent,
            LoanMaxAge, LoanStrengthBelow, LoanMax, BidEveryDays, AskMorePercent, AskMoreChance, RefuseUpMorale,
            RefuseUpQuietMorale, SellStarterCrowd, SellIdolCrowd, ReleasePercent, ReleaseMinSquad, RenewRaisePercent,
            RenewMorale, RenewNeverBelow, AiBuyBelow, AiSearchPercent, AiStrengthSpread, AiCashRounds, AiWagePercent,
            AiSellAbove, SquadMin, SquadMax, KeeperMin, KeeperAgeShift, GamesForBonus, RatingForBonus, YoungUpTo,
            YoungFewGames, RetireFromAge, KeeperRetireShift;

        public static MarketRules Parse(string json)
        {
            JObject root = JObject.Parse(json ?? throw new ArgumentNullException(nameof(json)));
            if (root.Int("version") != 1)
            {
                throw new FormatException("Unknown market data version.");
            }
            root.Remove("version");
            // each key is taken out as it is read: what is left over is a mistake in the file
            int Take(string name)
            {
                int value = root.Int(name);
                root.Remove(name);
                return value;
            }
            int[] List(string name)
            {
                int[] values = root.Need(name).Ints();
                root.Remove(name);
                return values;
            }

            var rules = new MarketRules
            {
                WageStrength = List("wageStrength"), WageThousand = List("wageThousand"), WageLevelPercent = List("wageLevelPercent"), ValueThousand = List("valueThousand"), StartWagePercent = List("startWagePercent"),
                ValueRounds = Take("valueRounds"), AgeUpTo = List("ageUpTo"), AgeFactorPercent = List("ageFactorPercent"),
                LastYearPercent = Take("lastYearPercent"), ValueStep = Take("valueStep"), AskingPercent = Take("askingPercent"),
                StarterPercent = Take("starterPercent"), BenchedPercent = Take("benchedPercent"), BenchedGames = Take("benchedGames"),
                PricePercent = List("pricePercent"), AcceptBargain = Take("acceptBargain"), AcceptPerSurplus = Take("acceptPerSurplus"),
                AcceptBargainMax = Take("acceptBargainMax"), AcceptFair = Take("acceptFair"), AcceptIrresistible = Take("acceptIrresistible"),
                PlayerBase = Take("playerBase"), PlayerAbove = Take("playerAbove"), LevelUpPoints = Take("levelUpPoints"),
                LevelDownPoints = Take("levelDownPoints"), ReputationDivisor = Take("reputationDivisor"),
                ClearStarterPoints = Take("clearStarterPoints"), BetterAtPosition = Take("betterAtPosition"),
                BetterPoints = Take("betterPoints"), RaisePoints = Take("raisePoints"), PromisePoints = Take("promisePoints"),
                LowMorale = Take("lowMorale"), LowMoralePoints = Take("lowMoralePoints"), FairYears = Take("fairYears"),
                RaiseYears = Take("raiseYears"), RaisePercent = Take("raisePercent"), PromiseWagePercent = Take("promiseWagePercent"),
                Tv = List("tv"), GateBase = Take("gateBase"), GatePerStrength = Take("gatePerStrength"),
                GateFromStrength = Take("gateFromStrength"), GateLevelPercent = List("gateLevelPercent"),
                GateCrowdPercent = List("gateCrowdPercent"), WinBonus = List("winBonus"), PrizePerPlace = Take("prizePerPlace"),
                PrizeLevelPercent = List("prizeLevelPercent"), StartCashRounds = Take("startCashRounds"),
                MaxWagePercent = Take("maxWagePercent"), LowCashRounds = Take("lowCashRounds"), RedBoard = Take("redBoard"),
                RedRounds = Take("redRounds"), RefuseRescueBoard = Take("refuseRescueBoard"), ExpectedWinPercent = Take("expectedWinPercent"),
                FirstWindowClosesRound = Take("firstWindowClosesRound"),
                SecondWindowOpensAfterRound = Take("secondWindowOpensAfterRound"),
                SecondWindowClosesRound = Take("secondWindowClosesRound"), LastDays = Take("lastDays"), DoorDays = Take("doorDays"),
                LoanFeePercent = Take("loanFeePercent"), LoanWagePercent = Take("loanWagePercent"), LoanMaxAge = Take("loanMaxAge"),
                LoanStrengthBelow = Take("loanStrengthBelow"), LoanMax = Take("loanMax"), ListedPercent = List("listedPercent"),
                ListedDays = List("listedDays"), BidEveryDays = Take("bidEveryDays"), BidPercent = List("bidPercent"),
                AskMorePercent = Take("askMorePercent"), AskMoreChance = Take("askMoreChance"),
                RefuseUpMorale = Take("refuseUpMorale"), RefuseUpQuietMorale = Take("refuseUpQuietMorale"),
                SellStarterCrowd = Take("sellStarterCrowd"), SellIdolCrowd = Take("sellIdolCrowd"),
                ReleasePercent = Take("releasePercent"), ReleaseMinSquad = Take("releaseMinSquad"),
                ContractYearsChance = List("contractYearsChance"), RenewRaisePercent = Take("renewRaisePercent"),
                RenewMorale = Take("renewMorale"), RenewNeverBelow = Take("renewNeverBelow"), PositionNeeds = List("positionNeeds"),
                AiBuyBelow = Take("aiBuyBelow"), AiSearchPercent = Take("aiSearchPercent"),
                AiStrengthSpread = Take("aiStrengthSpread"), AiCashRounds = Take("aiCashRounds"), AiWagePercent = Take("aiWagePercent"),
                AiSellAbove = Take("aiSellAbove"), SquadMin = Take("squadMin"), SquadMax = Take("squadMax"),
                KeeperMin = Take("keeperMin"), GrowthAgeUpTo = List("growthAgeUpTo"), GrowthMin = List("growthMin"),
                GrowthMax = List("growthMax"), KeeperAgeShift = Take("keeperAgeShift"), GamesForBonus = Take("gamesForBonus"),
                RatingForBonus = Take("ratingForBonus"), YoungUpTo = Take("youngUpTo"), YoungFewGames = Take("youngFewGames"),
                TalentOver = List("talentOver"), RetireFromAge = Take("retireFromAge"), RetirePercent = List("retirePercent"),
                KeeperRetireShift = Take("keeperRetireShift"), NewcomerAge = List("newcomerAge"),
                NewcomerBelow = List("newcomerBelow"), NewcomerTalent = List("newcomerTalent"),
                BidDays = Take("bidDays"), RescueDays = Take("rescueDays"), RescueOffers = Take("rescueOffers"),
                HighCashRounds = Take("highCashRounds"), RecentDays = Take("recentDays"), NewcomerDays = Take("newcomerDays"),
            };
            if (root.Count != 0)
            {
                throw new FormatException("Unknown market keys: " + root.ToString());
            }
            return rules;
        }
    }
}
