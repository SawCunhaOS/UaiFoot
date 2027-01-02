using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;

namespace SawCunha.PlaytestNotes
{
    /// <summary>
    /// Writes a note as a fix file in docs/, in the format that project.py and rounds.py read.
    /// Plain C#, without Unity, so that it can be tested outside the editor.
    /// </summary>
    public static class FixWriter
    {
        const int MaxCases = 15;
        static readonly UTF8Encoding Utf8 = new UTF8Encoding(false);

        /// <summary>The game folder: the closest one, from the project up, with docs/STATUS.md. Null if there is none.</summary>
        public static string FindRoot(string projectFolder)
        {
            DirectoryInfo folder = new DirectoryInfo(projectFolder);
            for (int i = 0; i < 3 && folder != null; i++, folder = folder.Parent)
                if (File.Exists(Path.Combine(folder.FullName, "docs", "STATUS.md")))
                    return folder.FullName;
            return null;
        }

        /// <summary>Creates the fix, links it to the open round of the same build and returns the path of the file.</summary>
        public static string Write(string root, PlaytestNote note, string imagePath, string commit)
        {
            string version = Version(root);
            string versions = Path.Combine(root, "docs", "versions");
            string id = NextId(versions);
            string evidence = SaveImage(root, id, imagePath);
            string folder = Path.Combine(versions, version, "fixes");
            Directory.CreateDirectory(folder);
            string file = Path.Combine(folder, id + "-" + Slug(note.text) + ".md");
            WriteFile(file, Text(id, note, evidence, commit, Portuguese(root)));
            AddToRound(Path.Combine(versions, version, "rounds"), id, note, evidence, commit);
            return file;
        }

        static string Version(string root)
        {
            Match m = Regex.Match(File.ReadAllText(Path.Combine(root, "docs", "STATUS.md")), @"^working_version:\s*(v\d+\.\d+\.\d+)\s*$", RegexOptions.Multiline);
            if (!m.Success)
                throw new InvalidDataException("docs/STATUS.md has no working_version. Run project.py status.");
            return m.Groups[1].Value;
        }

        static string NextId(string versions)
        {
            int last = 0;
            if (Directory.Exists(versions))
                foreach (string version in Directory.GetDirectories(versions))
                {
                    string fixes = Path.Combine(version, "fixes");
                    if (!Directory.Exists(fixes))
                        continue;
                    foreach (string file in Directory.GetFiles(fixes, "C*.md"))
                    {
                        Match m = Regex.Match(Path.GetFileName(file), @"^C(\d+)");
                        if (m.Success)
                            last = Math.Max(last, int.Parse(m.Groups[1].Value, CultureInfo.InvariantCulture));
                    }
                }
            return "C" + (last + 1).ToString("000", CultureInfo.InvariantCulture);
        }

        static bool Portuguese(string root)
        {
            // The language of the documents. The personal file wins over the project's.
            string language = "Português";
            foreach (string name in new[] { "config.toml", "config.user.toml" })
            {
                string file = Path.Combine(root, ".skills-jogo", name);
                if (!File.Exists(file))
                    continue;
                Match m = Regex.Match(File.ReadAllText(file), "^\\s*document_output_language\\s*=\\s*[\"']([^\"']+)", RegexOptions.Multiline);
                if (m.Success)
                    language = m.Groups[1].Value;
            }
            return language.StartsWith("pt", StringComparison.OrdinalIgnoreCase) || language.StartsWith("portug", StringComparison.OrdinalIgnoreCase);
        }

        static string SaveImage(string root, string id, string imagePath)
        {
            if (string.IsNullOrEmpty(imagePath) || !File.Exists(imagePath))
                return "";
            string folder = Path.Combine(root, ".skills-jogo", "evidence");
            Directory.CreateDirectory(folder);
            File.Copy(imagePath, Path.Combine(folder, id + ".png"), true);
            return ".skills-jogo/evidence/" + id + ".png";
        }

        static string Slug(string text)
        {
            var plain = new StringBuilder();
            foreach (char c in text.Normalize(NormalizationForm.FormD))
                if (CharUnicodeInfo.GetUnicodeCategory(c) != UnicodeCategory.NonSpacingMark)
                    plain.Append(char.ToLowerInvariant(c));
            string slug = Regex.Replace(plain.ToString(), "[^a-z0-9]+", "-").Trim('-');
            if (slug.Length > 50)
                slug = slug.Substring(0, 50).Trim('-');
            return slug.Length == 0 ? "unnamed" : slug;
        }

        static string OneLine(string text) => Regex.Replace(text ?? "", @"\s+", " ").Trim();

        static string Cell(string text) => OneLine(text).Replace("|", "/");

        static string Title(string text)
        {
            string title = OneLine(text);
            return title.Length <= 80 ? title : title.Substring(0, 77).TrimEnd() + "...";
        }

        static string Seconds(PlaytestNote note) => note.gameTime.ToString("0.0", CultureInfo.InvariantCulture) + " s";

        static string Text(string id, PlaytestNote note, string evidence, string commit, bool pt)
        {
            var t = new StringBuilder();
            Action<string> add = line => t.Append(line).Append('\n');
            Func<string, string, string> say = (a, b) => pt ? a : b;
            string where = note.fromBuild ? say("jogo compilado", "compiled game") : "editor";
            add("---");
            add("id: " + id);
            add("status: backlog");
            add("severity: " + note.severity);
            add("skills: to choose");
            add("created: " + (note.date.Length >= 10 ? note.date.Substring(0, 10) : note.date));
            add("source: panel");
            add("---");
            add("# " + id + " " + Title(note.text));
            add("");
            add("## " + say("O que acontece", "What happens"));
            add(OneLine(note.text));
            add("");
            add(say("Versão, plataforma e onde: ", "Version, platform and where: ") + note.version + ", " + where + ", " + note.platform + ", " + say("cena ", "scene ") + note.scenes);
            add("");
            add("## " + say("O que deveria acontecer", "What should happen"));
            add("");
            add("## " + say("Como repetir", "How to reproduce"));
            add("1.");
            add("");
            add("## " + say("Causa", "Cause"));
            add("");
            add("## " + say("Conserto", "Correction"));
            add("");
            add("## " + say("Evidência", "Evidence"));
            if (evidence.Length > 0)
                add("- " + say("Imagem: ", "Image: ") + evidence);
            add("- " + say("Quando: ", "When: ") + note.date + ", " + Seconds(note) + " " + say("de cena, quadro ", "of scene, frame ") + note.frame);
            add("- Commit: " + (string.IsNullOrEmpty(commit) ? say("não sei", "unknown") : commit));
            add("- Unity " + note.unity + ", " + note.device + ", " + note.graphics + ", " + note.screen);
            if (!string.IsNullOrEmpty(note.camera))
                add("- " + say("Câmera: ", "Camera: ") + note.camera);
            foreach (string error in note.errors ?? new string[0])
                add("- " + say("Erro no log: ", "Error in the log: ") + OneLine(error));
            return t.ToString();
        }

        /// <summary>A round tests one build, so a note from another build stays out of it.</summary>
        static void AddToRound(string rounds, string id, PlaytestNote note, string evidence, string commit)
        {
            if (string.IsNullOrEmpty(commit) || !Directory.Exists(rounds))
                return;
            foreach (string file in Directory.GetFiles(rounds, "R*.md").OrderBy(f => f))
            {
                List<string> lines = File.ReadAllText(file).Replace("\r\n", "\n").Split('\n').ToList();
                string build = Field(lines, "build");
                if (Field(lines, "status") != "doing" || build.Length < 7 || !(commit.StartsWith(build) || build.StartsWith(commit)))
                    continue;
                int last = -1, highest = 0, count = 0;
                for (int i = 0; i < lines.Count; i++)
                {
                    Match m = Regex.Match(lines[i], @"^\|\s*K(\d+)\s*\|");
                    if (m.Success)
                    {
                        last = i;
                        count++;
                        highest = Math.Max(highest, int.Parse(m.Groups[1].Value, CultureInfo.InvariantCulture));
                    }
                    else if (last < 0 && Regex.IsMatch(lines[i], @"^\|(-+\|){8}\s*$"))
                        last = i;
                }
                if (last < 0 || count >= MaxCases)
                    return;
                string seen = Cell(note.text) + (evidence.Length > 0 ? ", " + evidence : "");
                lines.Insert(last + 1, "| K" + (highest + 1) + " | human | explore | " + Cell(note.scenes + ", " + Seconds(note)) + " |  | fail | " + seen + " | " + id + " |");
                WriteFile(file, string.Join("\n", lines.ToArray()));
                return;
            }
        }

        static string Field(List<string> lines, string key)
        {
            for (int i = 1; i < lines.Count && lines[i].Trim() != "---"; i++)
                if (lines[i].StartsWith(key + ":", StringComparison.Ordinal))
                    return lines[i].Substring(key.Length + 1).Trim();
            return "";
        }

        static void WriteFile(string file, string text)
        {
            File.WriteAllText(file, text, Utf8);
        }
    }
}
