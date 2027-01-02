using Newtonsoft.Json;

namespace UaiFoot.Core.Tests
{
    /// <summary>Plays a career the way the screens do, for the season tests.</summary>
    internal static class SeasonPlay
    {
        public static FriendlyMatch Finish(FriendlyMatch match)
        {
            while (!match.Finished)
            {
                match.Step();
            }
            return match;
        }

        public static RoundReport Round(Career career)
        {
            LineupChoice usual = career.State.Lineup;
            Assert(career.SetLineup(career.AutoLineup(usual.Formation, usual.Posture)));
            career.FinishUserMatch(Finish(career.CreateUserMatch()));
            while (career.SimulateNext())
            {
            }
            return career.CloseRound();
        }

        private static void Assert(LineupCheck check) =>
            NUnit.Framework.Assert.IsTrue(check.Ok, string.Join(" ", check.Problems));

        /// <summary>One step of the season: a day, a round or a new job.</summary>
        public static void Step(Career career)
        {
            if (career.State.Phase == CareerPhase.Unemployed)
            {
                career.AcceptOffer(career.Offers[0].ClubId);
            }
            else if (career.AdvanceDay() == AdvanceStop.MatchDay)
            {
                Round(career);
            }
        }

        public static void ToTheEnd(Career career)
        {
            for (int i = 0; i < 400 && career.State.Phase != CareerPhase.SeasonOver; i++)
            {
                Step(career);
            }
            NUnit.Framework.Assert.AreEqual(CareerPhase.SeasonOver, career.State.Phase);
        }

        public static string Dump(CareerState state) => JsonConvert.SerializeObject(state);

        public static CareerState Copy(CareerState state) => JsonConvert.DeserializeObject<CareerState>(Dump(state));
    }
}
