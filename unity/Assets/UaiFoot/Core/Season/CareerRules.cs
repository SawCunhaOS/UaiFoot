// career.json (docs/design/career.md): what the long career recalls. A missing or an extra key is an error.

namespace UaiFoot.Core
{
    public sealed class CareerRules
    {
        /// <summary>By season, the first first; the last holds from then on.</summary>
        public int[] RecallPercent;
        public int RecallEventPercent, RecapWinBy, RecapScorerGoals, RecapNewcomerAge, RecapNewcomerGames, LegendMinGames,
            LegendGoal, LegendKid, LegendsShown, CoachMinGames, CoachPercent, CoachPerYear, CoachMax, CoachYears;

        internal static CareerRules Parse(string json)
        {
            var root = new RuleFile(json, "career");
            var rules = new CareerRules
            {
                RecallPercent = root.Numbers("recallPercent", 5),
                RecallEventPercent = root.Number("recallEventPercent"),
                RecapWinBy = root.Number("recapWinBy"),
                RecapScorerGoals = root.Number("recapScorerGoals"),
                RecapNewcomerAge = root.Number("recapNewcomerAge"),
                RecapNewcomerGames = root.Number("recapNewcomerGames"),
                LegendMinGames = root.Number("legendMinGames"),
                LegendGoal = root.Number("legendGoal"),
                LegendKid = root.Number("legendKid"),
                LegendsShown = root.Number("legendsShown"),
                CoachMinGames = root.Number("coachMinGames"),
                CoachPercent = root.Number("coachPercent"),
                CoachPerYear = root.Number("coachPerYear"),
                CoachMax = root.Number("coachMax"),
                CoachYears = root.Number("coachYears"),
            };
            root.Done();
            return rules;
        }
    }
}
