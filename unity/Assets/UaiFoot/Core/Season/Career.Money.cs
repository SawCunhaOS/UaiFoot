// The cash of the clubs (docs/design/market.md). T017-P2 fills it; until then nothing comes in or goes out.
using System.Collections.Generic;

namespace UaiFoot.Core
{
    public sealed partial class Career
    {
        /// <summary>The user's club, in thousands of reais.</summary>
        public int Cash => Club(State.ClubId)?.Cash ?? 0;

        public int WageBill(int clubId)
        {
            int sum = 0;
            foreach (int id in Squad(clubId))
            {
                sum = checked(sum + (FindPlayer(id)?.Wage ?? 0));
            }
            return sum;
        }

        public int MaxWageBill(int clubId) => 0;

        public int ExpectedIncome(int clubId) => 0;

        internal void PayRound(IReadOnlyList<Fixture> played)
        {
        }

        internal void PayYearEnd()
        {
        }

        /// <summary>A negative amount is money received.</summary>
        internal void Spend(int clubId, int amount)
        {
        }

        internal void StartMoney()
        {
        }

        private ClubState Club(int clubId) => System.Array.Find(State.Clubs, c => c.Id == clubId);
    }
}
