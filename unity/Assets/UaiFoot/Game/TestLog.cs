using System;
using System.Collections.Generic;
using System.Globalization;
using System.Text;
using UnityEngine;

namespace UaiFoot.Game
{
    /// <summary>The first time each of these happened, in seconds of play.</summary>
    public enum TestMark { Menu, FirstMatchStart, FirstMatchEnd, CareerStart, FirstDecision, SeasonEnd }

    public enum TestCount { Opens, OfflineOpens, Matches, Seasons, Errors, SaveFailures }

    /// <summary>
    /// The numbers of the open test (docs/technical/web.md). They stay on the device and leave only inside the report
    /// the player saves or copies.
    /// </summary>
    public static class TestLog
    {
        private const string Key = "testlog";

        /// <summary>Where the numbers live; tests swap it.</summary>
        public static Func<string> Read = () => PlayerPrefs.GetString(Key, "");
        public static Action<string> Write = text => PlayerPrefs.SetString(Key, text);

        private static readonly string[] Marks =
            { "Menu", "Primeira partida começada", "Primeira partida acabada", "Carreira começada", "Primeira decisão",
                "Fim da primeira temporada" };

        // played since the last write
        private static float played;

        /// <summary>Time with the game on the screen; written with the next thing that happens.</summary>
        public static void Play(float seconds) => played += seconds;

        public static void Mark(TestMark mark) => Change(values =>
        {
            string key = "mark." + mark;
            if (!values.ContainsKey(key))
                values[key] = Text(Number(values, "played"));
        });

        public static void Count(TestCount count) =>
            Change(values => values["count." + count] = Text(Number(values, "count." + count) + 1));

        /// <summary>The last screen, to know where who stopped was.</summary>
        public static void Seen(string screen) => Change(values => values["screen"] = screen);

        public static string Summary()
        {
            Dictionary<string, string> values = Load();
            int Of(TestCount count) => Number(values, "count." + count);
            var text = new StringBuilder("Números do jogo neste aparelho:\n")
                .Append("Vezes aberto: " + Of(TestCount.Opens) + " (sem internet: " + Of(TestCount.OfflineOpens) + ")\n")
                .Append("Tempo de jogo: " + Time(Number(values, "played") + (int)played) + "\n");
            for (int i = 0; i < Marks.Length; i++)
            {
                string key = "mark." + (TestMark)i;
                text.Append(Marks[i] + ": " + (values.ContainsKey(key) ? "aos " + Time(Number(values, key)) : "ainda não") + "\n");
            }
            return text
                .Append("Partidas: " + Of(TestCount.Matches) + " · Temporadas: " + Of(TestCount.Seasons)
                    + " · Erros: " + Of(TestCount.Errors) + " · Saves que falharam: " + Of(TestCount.SaveFailures) + "\n")
                .Append("Última tela: " + (values.TryGetValue("screen", out string screen) ? screen : "nenhuma"))
                .ToString();
        }

        public static void Clear()
        {
            played = 0f;
            Write("");
        }

        private static string Time(int seconds) => seconds < 60 ? seconds + " s" : seconds / 60 + " min " + seconds % 60 + " s";

        private static string Text(int number) => number.ToString(CultureInfo.InvariantCulture);

        private static int Number(Dictionary<string, string> values, string key) =>
            values.TryGetValue(key, out string value) && int.TryParse(value, out int number) ? number : 0;

        // "key=value" lines
        private static Dictionary<string, string> Load()
        {
            var values = new Dictionary<string, string>();
            foreach (string line in Read().Split('\n'))
            {
                int at = line.IndexOf('=');
                if (at > 0)
                    values[line.Substring(0, at)] = line.Substring(at + 1);
            }
            return values;
        }

        private static void Change(Action<Dictionary<string, string>> act)
        {
            Dictionary<string, string> values = Load();
            int whole = (int)played;
            played -= whole;
            values["played"] = Text(Number(values, "played") + whole);
            act(values);
            var text = new StringBuilder();
            foreach (KeyValuePair<string, string> pair in values)
                text.Append(pair.Key).Append('=').Append(pair.Value).Append('\n');
            Write(text.ToString());
        }
    }
}
