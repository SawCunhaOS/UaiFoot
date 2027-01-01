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

        public static JArray Golden(string name) => JArray.Parse(Read("Tests/EditMode/Golden/" + name));

        private static string Read(string path) => File.ReadAllText(Path.Combine(Root.Value, path));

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
