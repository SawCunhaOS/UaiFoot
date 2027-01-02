using System;
using System.IO;
using System.Linq;
using NUnit.Framework;
using UaiFoot.Game;
using UnityEngine;

namespace UaiFoot.Tests
{
    public class SpriteSheetTests
    {
        private static string Root()
        {
            // the project folder in the editor, a folder below it in the plain runner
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

        [Test]
        public void EveryFrameOfEveryClipLiesOnTheSheet()
        {
            string sprites = Path.Combine(Root(), "Resources", "Sprites");
            SpriteSheet sheet = SpriteSheet.Parse(File.ReadAllText(Path.Combine(sprites, "player.json")));
            // width and height sit big-endian in the PNG header
            byte[] png = File.ReadAllBytes(Path.Combine(sprites, "player.png"));
            int Read(int at) => png[at] << 24 | png[at + 1] << 16 | png[at + 2] << 8 | png[at + 3];
            int width = Read(16), height = Read(20);

            Assert.IsNotEmpty(sheet.All().ToList());
            foreach ((string name, Facing facing, SpriteSheet.Clip clip) in sheet.All())
            {
                for (int frame = 0; frame < clip.Count; frame++)
                {
                    Assert.AreEqual(frame, clip.Frame((frame + 0.5f) / clip.Fps), name);
                    Rect area = sheet.Area(clip, frame);
                    Assert.AreEqual(new Rect(frame * sheet.Cell, clip.Row * sheet.Cell, sheet.Cell, sheet.Cell), area);
                    Assert.LessOrEqual(area.xMax, width, $"{name} {facing} {frame}");
                    Assert.LessOrEqual(area.yMax, height, $"{name} {facing} {frame}");
                }
            }
        }

        // Image.sourceRect keeps the old mesh on screen: ScreenTour's sprite proof reads the pixels,
        // and this keeps new code from going around Art.Crop.
        [Test]
        public void OnlyArtCropSetsASourceRect()
        {
            var setters = Directory.GetFiles(Path.Combine(Root(), "Game"), "*.cs", SearchOption.AllDirectories)
                .SelectMany(File.ReadAllLines)
                .Where(line => line.Contains("sourceRect =", StringComparison.Ordinal))
                .Select(line => line.Trim())
                .ToArray();
            CollectionAssert.AreEqual(new[] { "image.sourceRect = pixels;" }, setters);
        }
    }
}
