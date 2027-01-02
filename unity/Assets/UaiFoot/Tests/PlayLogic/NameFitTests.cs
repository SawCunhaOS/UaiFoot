using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using NUnit.Framework;
using UaiFoot.Core;

namespace UaiFoot.Tests
{
    /// <summary>
    /// Every club and stadium name against the boxes of UaiFoot.uss on the narrowest panel (1600x900),
    /// measured with the advance widths of the fonts the game ships.
    /// </summary>
    public class NameFitTests
    {
        // panel px; the margin covers raster sizes rounding up
        private const float Rounding = 1.04f;
        private const float ScoreboardPlate = 234f, SlotPlate = 256f, FullTimePlate = 488f;
        private const float TunnelSign = 392f, GroundName = 220f;

        private static string Root()
        {
            foreach (string start in new[] { Directory.GetCurrentDirectory(), TestContext.CurrentContext.TestDirectory })
            {
                for (var folder = new DirectoryInfo(start); folder != null; folder = folder.Parent)
                {
                    string root = Path.Combine(folder.FullName, "Assets", "UaiFoot");
                    if (Directory.Exists(root))
                        return root;
                }
            }
            throw new DirectoryNotFoundException("Assets/UaiFoot");
        }

        private static IReadOnlyList<Club> Clubs() =>
            FriendlyData.Parse(File.ReadAllText(Path.Combine(Root(), "Resources", "Data", "friendly.json"))).Clubs;

        // words onto lines, as the layout wraps them
        private static int Lines(Face face, string text, int size, float width)
        {
            int lines = 1;
            string line = "";
            foreach (string word in text.Split(' '))
            {
                Assert.LessOrEqual(face.Width(word, size) * Rounding, width, "one word too wide: " + text);
                string longer = line.Length == 0 ? word : line + " " + word;
                if (face.Width(longer, size) * Rounding <= width)
                {
                    line = longer;
                    continue;
                }
                lines++;
                line = word;
            }
            return lines;
        }

        [Test]
        public void EveryClubNameFitsItsPlatesInTwoLines()
        {
            var jersey = new Face(Path.Combine(Root(), "Resources", "UI", "Fonts", "Jersey15-Regular.ttf"));
            IReadOnlyList<Club> clubs = Clubs();
            Assert.Greater(clubs.Count, 300);
            foreach (Club club in clubs)
            {
                Assert.LessOrEqual(Lines(jersey, club.Name, 36, ScoreboardPlate), 2, club.Name);
                Assert.LessOrEqual(Lines(jersey, club.Name, 36, SlotPlate), 2, club.Name);
                Assert.LessOrEqual(Lines(jersey, club.Name, 48, FullTimePlate), 2, club.Name);
            }
        }

        [Test]
        public void EveryClubHasItsLineOnTheTunnelSignAndEveryStadiumTwoOnTheScoreboard()
        {
            string fonts = Path.Combine(Root(), "Resources", "UI", "Fonts");
            var bold = new Face(Path.Combine(fonts, "IBMPlexSans-Bold.ttf"));
            var regular = new Face(Path.Combine(fonts, "IBMPlexSans-Regular.ttf"));
            foreach (Club club in Clubs())
            {
                // the longer line of the sign is the away one
                Assert.LessOrEqual(bold.Width("× " + club.Name, 20) * Rounding, TunnelSign, club.Name);
                Assert.LessOrEqual(Lines(regular, club.StadiumName, 20, GroundName), 2, club.StadiumName);
            }
        }

        // the little of TrueType needed to add up a line: unitsPerEm, cmap format 4 and hmtx
        private sealed class Face
        {
            private readonly byte[] data;
            private readonly int unitsPerEm, metrics, hmtx, cmap;

            public Face(string path)
            {
                data = File.ReadAllBytes(path);
                unitsPerEm = U16(Table("head") + 18);
                metrics = U16(Table("hhea") + 34);
                hmtx = Table("hmtx");
                int table = Table("cmap");
                for (int i = 0; i < U16(table + 2) && cmap == 0; i++)
                {
                    int subtable = table + (int)U32(table + 4 + i * 8 + 4);
                    if (U16(subtable) == 4)
                        cmap = subtable;
                }
                Assert.AreNotEqual(0, cmap, path);
            }

            public float Width(string text, int size) =>
                text.Sum(c => (float)U16(hmtx + Math.Min(Glyph(c), metrics - 1) * 4)) * size / unitsPerEm;

            private int Glyph(char c)
            {
                int segments = U16(cmap + 6) / 2;
                int ends = cmap + 14, starts = ends + segments * 2 + 2, deltas = starts + segments * 2, offsets = deltas + segments * 2;
                for (int i = 0; i < segments; i++)
                {
                    if (c > U16(ends + i * 2))
                        continue;
                    int first = U16(starts + i * 2);
                    if (c < first)
                        return 0;
                    int delta = U16(deltas + i * 2), offset = U16(offsets + i * 2);
                    if (offset == 0)
                        return (c + delta) & 0xffff;
                    int glyph = U16(offsets + i * 2 + offset + (c - first) * 2);
                    return glyph == 0 ? 0 : (glyph + delta) & 0xffff;
                }
                return 0;
            }

            private int Table(string tag)
            {
                for (int i = 0; i < U16(4); i++)
                {
                    int record = 12 + i * 16;
                    if (System.Text.Encoding.ASCII.GetString(data, record, 4) == tag)
                        return (int)U32(record + 8);
                }
                throw new InvalidDataException("no table " + tag);
            }

            private int U16(int at) => data[at] << 8 | data[at + 1];
            private uint U32(int at) => (uint)(U16(at) << 16 | U16(at + 2));
        }
    }
}
