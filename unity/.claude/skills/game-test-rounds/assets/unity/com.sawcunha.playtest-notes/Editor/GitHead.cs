using System.IO;
using System.Linq;

namespace SawCunha.PlaytestNotes
{
    /// <summary>Reads the current commit from the .git folder. Running git would fail where it is not in the editor's PATH.</summary>
    public static class GitHead
    {
        public static string Read(string start)
        {
            try
            {
                for (var folder = new DirectoryInfo(start); folder != null; folder = folder.Parent)
                {
                    string git = Path.Combine(folder.FullName, ".git");
                    if (File.Exists(git)) // a worktree or submodule: the file points to the real folder
                        git = Path.GetFullPath(Path.Combine(folder.FullName, File.ReadAllText(git).Replace("gitdir:", "").Trim()));
                    if (Directory.Exists(git))
                        return Resolve(git);
                }
            }
            catch (IOException) { }
            return "";
        }

        static string Resolve(string git)
        {
            string head = File.ReadAllText(Path.Combine(git, "HEAD")).Trim();
            if (!head.StartsWith("ref:"))
                return head;
            string name = head.Substring(4).Trim();
            string common = Path.Combine(git, "commondir");
            string shared = File.Exists(common) ? Path.GetFullPath(Path.Combine(git, File.ReadAllText(common).Trim())) : git;
            foreach (string folder in new[] { git, shared })
                if (File.Exists(Path.Combine(folder, name)))
                    return File.ReadAllText(Path.Combine(folder, name)).Trim();
            string packed = Path.Combine(shared, "packed-refs");
            string line = File.Exists(packed) ? File.ReadAllLines(packed).FirstOrDefault(x => x.EndsWith(" " + name)) : null;
            return line == null ? "" : line.Split(' ')[0];
        }
    }
}
