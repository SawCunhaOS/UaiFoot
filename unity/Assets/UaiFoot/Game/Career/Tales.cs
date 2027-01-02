using System.Collections.Generic;
using System.Globalization;
using System.Text.RegularExpressions;
using Newtonsoft.Json.Linq;
using UaiFoot.Core;

namespace UaiFoot.Game
{
    /// <summary>
    /// The facts of the long career put into words (docs/technical/career.md): the "career" part of newspaper.json,
    /// written in docs/design/career.md. The same fact is always told the same way.
    /// </summary>
    public static class Tales
    {
        // "1 taças" would be the only wrong number the texts can make
        private static readonly Regex OneOf = new Regex(@"\b1 (temporadas|jogos|vitórias|taças|gols)\b");

        public static (string Title, string Text) Of(SeasonContent content, RecapPage page)
        {
            JToken tale = Paper.Tale("recap", page.Kind.ToString());
            if (!(tale?["texts"] is JArray texts) || texts.Count == 0)
                return ("", "");
            string words = (string)texts[((page.Year + (int)page.Kind) & 0x7fffffff) % texts.Count];
            var values = new Dictionary<string, string>
            {
                { "club", Club(content, page.ClubId) },
                { "opp", Club(content, page.OpponentId) },
                { "score", Number(page.GoalsFor) + " x " + Number(page.GoalsAgainst) },
                { "who", page.Name ?? "" },
                { "value", MarketUi.Money(page.Price) },
                { "goals", Number(page.Goals) },
                { "apps", Number(page.Apps) },
                { "year", Number(page.Year) },
                { "games", Number(page.Games) },
                { "wins", Number(page.Wins) },
                { "seasons", Number(page.Seasons) },
                { "titles", Number(page.Titles) },
            };
            return (Fill((string)tale["title"], values), Fill(words, values));
        }

        public static string Of(SeasonContent content, Meeting meeting) =>
            Fill((string)Paper.Tale("meeting", meeting.Kind.ToString()), new Dictionary<string, string>
            {
                { "them", Club(content, meeting.ClubId) },
                { "year", Number(meeting.Year) },
                { "who", meeting.Name ?? "" },
            });

        public static string Legend(SeasonContent content, Remarkable player) =>
            Fill((string)Paper.Tale("legend", player.Why.ToString()), new Dictionary<string, string>
            {
                { "them", Club(content, player.OtherClubId) },
                { "year", Number(player.Year) },
                { "goals", Number(player.Goals) },
                { "apps", Number(player.Apps) },
                { "from", Number(player.FromYear) },
                { "to", Number(player.ToYear) },
            });

        private static string Club(SeasonContent content, int id) => id < 0 ? "" : content.Base.GetClub(id).Name;

        private static string Number(int value) => value.ToString(CultureInfo.InvariantCulture);

        private static string Fill(string text, Dictionary<string, string> values)
        {
            if (string.IsNullOrEmpty(text))
                return "";
            foreach (KeyValuePair<string, string> value in values)
                text = text.Replace("{" + value.Key + "}", value.Value);
            // every word ending in "s" of the list loses it after a lone 1
            return OneOf.Replace(text, m => "1 " + m.Groups[1].Value.Substring(0, m.Groups[1].Length - 1));
        }
    }
}
