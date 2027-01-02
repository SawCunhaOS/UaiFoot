using System;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    /// <summary>Lives a career one day at a time, as the screens do, for the inbox and save tests.</summary>
    internal static class SeasonDay
    {
        /// <summary>
        /// Advances, answers what <paramref name="answer"/> says (null answers nothing, an option below 0 waits) and
        /// plays the match. False once the season is over or the job is gone.
        /// </summary>
        public static bool Live(Career career, Func<InboxItem, int> answer)
        {
            AdvanceStop stop = career.AdvanceDay();
            if (answer != null)
            {
                foreach (InboxItem item in career.OpenDecisions.ToList())
                {
                    int option = answer(item);
                    if (option >= 0)
                    {
                        career.Decide(item.Id, option);
                    }
                }
            }
            if (stop == AdvanceStop.MatchDay)
            {
                PlayMatch(career);
            }
            return career.State.Phase == CareerPhase.Preseason || career.State.Phase == CareerPhase.InSeason;
        }

        /// <summary>Some option of the item, always the same for the same item.</summary>
        public static int AnyOption(Career career, InboxItem item) =>
            item.Id % career.Content.FindEvent(item.EventId).Options.Length;

        private static void PlayMatch(Career career)
        {
            if (!career.CheckLineup(career.State.Lineup).Ok)
            {
                LineupChoice usual = career.State.Lineup;
                Assert.IsTrue(career.SetLineup(career.AutoLineup(usual.Formation, usual.Posture)).Ok, "no valid lineup");
            }
            career.FinishUserMatch(SeasonPlay.Finish(career.CreateUserMatch()));
            while (career.SimulateNext())
            {
            }
            career.CloseRound();
        }
    }
}
