using System;
using System.Collections.Generic;
using System.Globalization;
using Newtonsoft.Json.Linq;
using UaiFoot.Core;
using UnityEngine;

namespace UaiFoot.Game
{
    /// <summary>
    /// The words of Resources/Data/newspaper.json (source: docs/design/newspaper.md): the fronts, the notes of the city,
    /// the arrival, the farewell and the gallery. A front is chosen by the season; here it is only put into words.
    /// </summary>
    public static class Paper
    {
        private const int Notes = 2, RecentDays = 10;

        private static readonly string[] Numbers = { "três", "quatro", "cinco", "seis", "sete", "oito", "nove", "dez" };
        private static readonly string[] StepsUp = { "Uma divisão acima", "Duas divisões acima", "Três divisões acima" };

        private static JObject root;

        private static JObject Root
        {
            get
            {
                if (root != null)
                    return root;
                var json = Resources.Load<TextAsset>("Data/newspaper");
                if (json == null)
                    Debug.LogError("UaiFoot: Resources/Data/newspaper.json is missing.");
                return root = json == null ? new JObject() : JObject.Parse(json.text);
            }
        }

        /// <summary>Replaces the words read from Resources; the tests have no Resources.</summary>
        public static void Load(string json) => root = JObject.Parse(json);

        public static string Name => (string)Root["paper"]?["name"] ?? "";
        public static string Motto => (string)Root["paper"]?["motto"] ?? "";
        public static string Price(Clipping page) => Pick(Root["paper"]?["prices"], page.Date);
        public static string Ear(Clipping page) => Pick(Root["paper"]?["ears"], page.Date + (int)page.Front);

        /// <summary>"win-streak-5" for WinStreak5, as the JSON calls the situations.</summary>
        public static string Id(string name)
        {
            var id = new System.Text.StringBuilder();
            for (int i = 0; i < name.Length; i++)
            {
                if (i > 0 && (char.IsUpper(name[i]) || char.IsDigit(name[i]) && !char.IsDigit(name[i - 1])))
                    id.Append('-');
                id.Append(char.ToLowerInvariant(name[i]));
            }
            return id.ToString();
        }

        public static JToken Situation(Front front) => ById(Root["situations"], Id(front.ToString()));

        /// <summary>The words of the long career, for Tales.</summary>
        internal static JToken Tale(string group, string id) => Root["career"]?[group]?[id];

        public static (string Headline, string Subtitle) Story(SeasonContent content, Clipping page, string coach)
        {
            var stories = Situation(page.Front)?["stories"] as JArray;
            if (stories == null || stories.Count == 0)
                return ("", "");
            JToken story = stories[page.Variant % stories.Count];
            return (Fill((string)story["headline"], content, page, coach), Fill((string)story["subtitle"], content, page, coach));
        }

        public static string Fill(string text, SeasonContent content, Clipping page, string coach)
        {
            if (string.IsNullOrEmpty(text) || text.IndexOf('{') < 0)
                return text ?? "";
            string Club(int id) => id < 0 ? "" : content.Base.GetClub(id).Name;
            // the name of the day it was printed: the file may have another owner now
            string player = page.PlayerName ?? (page.PlayerId < 0 ? "" : content.Base.GetPlayer(page.PlayerId).Name);
            string minute = page.Stoppage > 0 ? page.Minute + "+" + page.Stoppage : page.Minute.ToString(CultureInfo.InvariantCulture);
            return text
                .Replace("{club}", Club(page.ClubId))
                .Replace("{opp}", Club(page.OpponentId))
                .Replace("{score}", Math.Max(page.GoalsFor, page.GoalsAgainst) + " a " + Math.Min(page.GoalsFor, page.GoalsAgainst))
                .Replace("{p}", player)
                .Replace("{coach}", coach)
                .Replace("{pos}", page.Position + "º")
                .Replace("{round}", page.Round.ToString(CultureInfo.InvariantCulture))
                .Replace("{minute}", minute)
                .Replace("{goals}", Numbers[Mathf.Clamp(page.PlayerGoals - 3, 0, Numbers.Length - 1)])
                .Replace("{speech}", page.Kind == PageKind.Presentation ? (string)Speech(page.Points, page.Level, page.Speech)?["quote"] ?? "" : "")
                .Replace("{phase}", page.Cup == Cup.None ? "" : Career.PhaseName(page.Cup, page.Round))
                .Replace("{steps}", page.Steps > 0 ? StepsUp[Mathf.Min(page.Steps, StepsUp.Length) - 1] : "")
                .Replace("{year}", page.Year.ToString(CultureInfo.InvariantCulture))
                .Replace("{points}", page.Points.ToString(CultureInfo.InvariantCulture))
                .Replace("{division}", CareerUi.DivisionName(content, page.Level));
        }

        /// <summary>Notes of different kinds for one page, the same each time it is read. What just happened comes first.</summary>
        public static List<string> CityNotes(Clipping page, IEnumerable<InboxItem> inbox)
        {
            var lively = new List<JToken>();
            var free = new List<JToken>();
            foreach (JToken note in Root["notes"] as JArray ?? new JArray())
            {
                if (note["event"] == null)
                    free.Add(note);
                else if (Happened(note, page, inbox))
                    lively.Add(note);
            }
            var chosen = new List<string>();
            var kinds = new HashSet<string>();
            void Take(List<JToken> from, int start)
            {
                for (int i = 0; i < from.Count && chosen.Count < Notes; i++)
                {
                    JToken note = from[(start + i) % from.Count];
                    if (kinds.Add((string)note["kind"]))
                        chosen.Add((string)note["text"]);
                }
            }
            // a step that shares no factor with the list walks through all of it before repeating
            int seed = (page.Date * 31 + (int)page.Front * 7 + page.Variant) & 0x7fffffff;
            if (lively.Count > 0)
                Take(lively, seed % lively.Count);
            if (free.Count > 0)
            {
                Take(free, seed % free.Count);
                Take(free, (seed + free.Count / 2) % free.Count);
            }
            return chosen;
        }

        private static bool Happened(JToken note, Clipping page, IEnumerable<InboxItem> inbox)
        {
            foreach (InboxItem item in inbox)
            {
                if (item.EventId != (string)note["event"] || item.Created > page.Date || item.Created < page.Date - RecentDays)
                    continue;
                if (note["option"] != null && item.Chosen != (int)note["option"])
                    continue;
                if (note["outcome"] != null && item.Outcome != (int)note["outcome"])
                    continue;
                return true;
            }
            return false;
        }

        /// <summary>The talk of the arrival, by what the board asks for.</summary>
        public static JToken Arrival(int goal, int level) =>
            ById(Root["presentation"], goal <= 4 ? level == 1 ? "giant" : "favorite" : goal >= 16 ? "underdog" : "middle");

        public static JToken Speech(int goal, int level, int option)
        {
            var options = Arrival(goal, level)?["options"] as JArray;
            return options == null || option < 0 || option >= options.Count ? null : options[option];
        }

        /// <summary>How much a line moves one of the three: "Board", "Crowd" or "Squad".</summary>
        public static int Effect(JToken option, string kind)
        {
            int sum = 0;
            foreach (JToken effect in option?["effects"] as JArray ?? new JArray())
            {
                if ((string)effect["kind"] == kind)
                    sum += (int)effect["amount"];
            }
            return sum;
        }

        /// <summary>The words of the farewell: the first variant that fits the spell.</summary>
        public static JToken Farewell(Career career)
        {
            CareerState state = career.State;
            SeasonRecord last = state.History[state.History.Count - 1];
            string id = state.History.Exists(r => r.Champion && r.ClubId == last.ClubId) ? "champion"
                : last.Relegated ? "relegated"
                : state.Crowd >= career.Content.Tuning.ProtestCrowd ? "loved"
                : state.GamesInCharge <= 10 ? "few-games"
                : state.Phase == CareerPhase.SeasonOver ? "year-end"
                : "common";
            return ById(Root["sacking"], id);
        }

        public static JToken Achievement(Medal medal) => ById(Root["gallery"]?["achievements"], Id(medal.ToString()));

        public static string RecordLabel(string id) => (string)ById(Root["gallery"]?["records"], id)?["label"] ?? id;

        public static string Plaque(string id) => (string)ById(Root["gallery"]?["plaques"], id)?["text"] ?? "";

        public static string EmptyShelf(string id, int seed)
        {
            var lines = new List<string>();
            foreach (JToken shelf in Root["gallery"]?["emptyShelves"] as JArray ?? new JArray())
            {
                if ((string)shelf["id"] == id)
                    lines.Add((string)shelf["text"]);
            }
            return lines.Count == 0 ? "" : lines[(seed & 0x7fffffff) % lines.Count];
        }

        private static JToken ById(JToken list, string id)
        {
            foreach (JToken item in list as JArray ?? new JArray())
            {
                if ((string)item["id"] == id)
                    return item;
            }
            return null;
        }

        private static string Pick(JToken list, int seed) =>
            list is JArray lines && lines.Count > 0 ? (string)lines[(seed & 0x7fffffff) % lines.Count] : "";
    }
}
