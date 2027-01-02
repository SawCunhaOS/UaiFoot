using System;
using System.IO;
using Newtonsoft.Json.Linq;

namespace UaiFoot.Core.Tests
{
    /// <summary>
    /// Finds the project files by walking up from the test assembly, the same in Unity (Library/ScriptAssemblies)
    /// and in `dotnet test` (tools/dotnet/Tests/bin).
    /// </summary>
    internal static class TestFiles
    {
        private static readonly Lazy<string> Root = new Lazy<string>(FindRoot);
        private static readonly Lazy<string> Json = new Lazy<string>(() => Read("Resources/Data/friendly.json"));
        private static readonly Lazy<FriendlyData> Shared = new Lazy<FriendlyData>(NewData);

        /// <summary>One parsed copy for the tests that do not change it.</summary>
        public static FriendlyData Data => Shared.Value;

        /// <summary>A private copy, for a test that changes players, referees or laws.</summary>
        public static FriendlyData NewData() => FriendlyData.Parse(Json.Value);

        private static readonly Lazy<SeasonContent> Season = new Lazy<SeasonContent>(() => SeasonContent.Parse(
            Json.Value, Read("Resources/Data/season.json"), Read("Resources/Data/events.json"), Read("Resources/Data/season-tuning.json"),
            Read("Resources/Data/tactics.json"), Read("Resources/Data/market.json")));

        /// <summary>The season data; never changed by a career.</summary>
        public static SeasonContent Content => Season.Value;

        private static readonly Lazy<SeasonContent> Cups = new Lazy<SeasonContent>(() => SeasonContent.Parse(
            Json.Value, Read("Resources/Data/season.json"), Read("Resources/Data/events.json"), Read("Resources/Data/season-tuning.json"),
            Read("Resources/Data/tactics.json"), Read("Resources/Data/market.json"), Read("Resources/Data/cups.json")));

        /// <summary>With the cups, as the game runs. Content leaves them out, for the tests of the league alone.</summary>
        public static SeasonContent WithCups => Cups.Value;

        private static readonly Lazy<SeasonContent> Club = new Lazy<SeasonContent>(() => SeasonContent.Parse(
            Json.Value, Read("Resources/Data/season.json"), Read("Resources/Data/events.json"), Read("Resources/Data/season-tuning.json"),
            Read("Resources/Data/tactics.json"), Read("Resources/Data/market.json"), Read("Resources/Data/cups.json"),
            Read("Resources/Data/club.json")));

        /// <summary>Cups, works, sponsor and youth: everything the game loads.</summary>
        public static SeasonContent WithClub => Club.Value;

        private static readonly Lazy<SeasonContent> All = new Lazy<SeasonContent>(() => SeasonContent.Parse(
            Json.Value, Read("Resources/Data/season.json"), Read("Resources/Data/events.json"), Read("Resources/Data/season-tuning.json"),
            Read("Resources/Data/tactics.json"), Read("Resources/Data/market.json"), Read("Resources/Data/cups.json"),
            Read("Resources/Data/club.json"), Read("Resources/Data/continental.json"), Read("Resources/Data/career.json")));

        /// <summary>As the game loads it, with the continental cup and the long career.</summary>
        public static SeasonContent Everything => All.Value;

        public static Career NewCareer(ulong seed, int clubId) => Career.Start(Content, seed, "Téc. Uai", clubId);

        public static JArray Golden(string name) => JArray.Parse(Read("Tests/EditMode/Golden/" + name));

        /// <summary>The full path of a file of Assets/UaiFoot.</summary>
        public static string PathOf(string path) => Path.Combine(Root.Value, path);

        public static string Text(string path) => Read(path);

        private static string Read(string path) => File.ReadAllText(PathOf(path));

        private static string FindRoot()
        {
            string[] starts = { Path.GetDirectoryName(typeof(TestFiles).Assembly.Location), Directory.GetCurrentDirectory() };
            foreach (string start in starts)
            {
                for (var dir = string.IsNullOrEmpty(start) ? null : new DirectoryInfo(start); dir != null; dir = dir.Parent)
                {
                    string root = Path.Combine(dir.FullName, "Assets", "UaiFoot");
                    if (File.Exists(Path.Combine(root, "Resources", "Data", "friendly.json")))
                    {
                        return root;
                    }
                }
            }
            throw new DirectoryNotFoundException("Assets/UaiFoot not found above the test assembly.");
        }
    }
}
