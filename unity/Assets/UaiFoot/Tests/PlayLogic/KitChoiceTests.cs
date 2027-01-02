using System;
using System.IO;
using NUnit.Framework;
using UaiFoot.Core;
using UaiFoot.Game;
using UnityEngine;

namespace UaiFoot.Tests
{
    public class KitChoiceTests
    {
        private static FriendlyData Load()
        {
            var folder = new DirectoryInfo(Directory.GetCurrentDirectory());
            while (folder != null)
            {
                string path = Path.Combine(folder.FullName, "Assets/UaiFoot/Resources/Data/friendly.json");
                if (File.Exists(path))
                    return FriendlyData.Parse(File.ReadAllText(path));
                folder = folder.Parent;
            }
            throw new FileNotFoundException("friendly.json");
        }

        [Test]
        public void LightnessCountsMoreThanHue()
        {
            var black = new Color32(0, 0, 0, 255);
            var white = new Color32(255, 255, 255, 255);
            var red = new Color32(190, 40, 40, 255);
            var green = new Color32(40, 120, 40, 255);
            Assert.AreEqual(0.0, KitChoice.Separation(red, red), 1e-9);
            Assert.Greater(KitChoice.Separation(black, white), KitChoice.Separation(red, green));
        }

        [Test]
        public void EveryMatchGetsTheBestPairAndARingOnlyWhenNoneReads()
        {
            FriendlyData data = Load();
            foreach (Club home in data.Clubs)
            {
                foreach (Club away in data.Clubs)
                {
                    if (home.Id == away.Id)
                        continue;
                    KitChoice.Picked picked = KitChoice.Pick(home.Kits, away.Kits);
                    double chosen = Math.Min(1.0, KitChoice.Score(home.Kits[picked.Home], away.Kits[picked.Away]));
                    foreach (Kit h in home.Kits)
                    {
                        foreach (Kit a in away.Kits)
                            Assert.LessOrEqual(Math.Min(1.0, KitChoice.Score(h, a)), chosen + 1e-6, $"{home.Name} x {away.Name}");
                    }
                    if (chosen >= 1.0)
                    {
                        Assert.AreEqual(-1, picked.Ring);
                    }
                    else
                    {
                        double homeGrass = KitChoice.OnGrass(home.Kits[picked.Home]);
                        double awayGrass = KitChoice.OnGrass(away.Kits[picked.Away]);
                        Assert.AreEqual(homeGrass < awayGrass ? 0 : 1, picked.Ring);
                    }
                }
            }
        }
    }
}
