using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using UnityEditor;
using UnityEditor.Build;
using UnityEditor.Build.Reporting;
using UnityEngine;

namespace SawCunha.PlaytestNotes
{
    /// <summary>Turns the notes left by the game, in the editor or in a build, into fix files.</summary>
    [InitializeOnLoad]
    public static class NotesInbox
    {
        const double SecondsBetweenChecks = 2;
        static double nextCheck;

        public static readonly List<string> Created = new List<string>();
        public static string Problem = "";

        static NotesInbox()
        {
            EditorApplication.update += Check;
        }

        public static string ProjectFolder => Path.GetDirectoryName(Application.dataPath);

        static void Check()
        {
            if (EditorApplication.timeSinceStartup < nextCheck)
                return;
            nextCheck = EditorApplication.timeSinceStartup + SecondsBetweenChecks;
            Import(PlaytestOverlay.InboxFolder);
        }

        static string[] Pending(string folder)
        {
            return Directory.Exists(folder) ? Directory.GetFiles(folder, "*.json").OrderBy(f => f).ToArray() : new string[0];
        }

        /// <summary>Imports every note of the folder. A note that fails stays there, so that nothing is lost.</summary>
        public static int Import(string folder)
        {
            string[] files = Pending(folder);
            if (files.Length == 0)
                return 0;
            string root = FixWriter.FindRoot(ProjectFolder);
            if (root == null)
            {
                Problem = "docs/STATUS.md";
                return 0;
            }
            int count = 0;
            Problem = "";
            foreach (string file in files)
            {
                try
                {
                    var note = JsonUtility.FromJson<PlaytestNote>(File.ReadAllText(file));
                    string image = string.IsNullOrEmpty(note.image) ? "" : Path.Combine(folder, Path.GetFileName(note.image));
                    string commit = note.fromBuild ? BuildLog.Commit(ProjectFolder, note.buildGuid) : GitHead.Read(ProjectFolder);
                    string created = FixWriter.Write(root, note, image, commit);
                    string done = Path.Combine(folder, "imported");
                    Directory.CreateDirectory(done);
                    Archive(file, done);
                    Archive(image, done);
                    Created.Insert(0, created);
                    count++;
                    Debug.Log("Playtest Notes: " + created);
                }
                catch (Exception e)
                {
                    Problem = Path.GetFileName(file) + ": " + e.Message;
                }
            }
            return count;
        }

        static void Archive(string file, string folder)
        {
            if (!File.Exists(file))
                return;
            string target = Path.Combine(folder, Path.GetFileName(file));
            File.Delete(target);
            File.Move(file, target);
        }
    }

    /// <summary>Remembers which commit each build came from. The game itself only knows its build id.</summary>
    public class BuildLog : IPostprocessBuildWithReport
    {
        public int callbackOrder => 0;

        static string FileIn(string project) => Path.Combine(project, ".skills-jogo", "evidence", "builds.txt");

        public void OnPostprocessBuild(BuildReport report)
        {
            string file = FileIn(NotesInbox.ProjectFolder);
            Directory.CreateDirectory(Path.GetDirectoryName(file));
            File.AppendAllText(file, report.summary.guid + " " + GitHead.Read(NotesInbox.ProjectFolder) + " " + report.summary.platform + "\n");
        }

        public static string Commit(string project, string guid)
        {
            string file = FileIn(project);
            if (string.IsNullOrEmpty(guid) || !File.Exists(file))
                return "";
            string line = File.ReadAllLines(file).LastOrDefault(x => x.StartsWith(guid + " "));
            string[] parts = line == null ? new string[0] : line.Split(' ');
            return parts.Length > 2 ? parts[1] : "";
        }
    }
}
