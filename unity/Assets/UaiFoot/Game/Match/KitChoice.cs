using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;

namespace UaiFoot.Game
{
    /// <summary>
    /// Which kit each club wears on screen: the pair that stands apart best, from each other and
    /// from the grass. Lightness counts most, as it is what the eye separates first at this size.
    /// The engine has its own clash rule (kept for parity); this one is only the drawing.
    /// </summary>
    public static class KitChoice
    {
        public struct Picked
        {
            public int Home, Away;
            /// <summary>Side drawn with a light ring underneath; -1 when both read well.</summary>
            public int Ring;
        }

        // the two stripe greens of pitch.png
        private static readonly Color32[] Grass = { new Color32(70, 150, 63, 255), new Color32(62, 138, 60, 255) };

        public const double TeamsNeed = 40.0, GrassNeed = 30.0;

        public static Picked Pick(IReadOnlyList<Kit> home, IReadOnlyList<Kit> away)
        {
            var best = new Picked { Home = 0, Away = 0, Ring = -1 };
            double bestScore = -1.0;
            // in order of preference: the first kits win a tie
            for (int sum = 0; sum < home.Count + away.Count - 1; sum++)
            {
                for (int h = 0; h < home.Count; h++)
                {
                    int a = sum - h;
                    if (a < 0 || a >= away.Count)
                        continue;
                    double score = Math.Min(1.0, Score(home[h], away[a]));
                    if (score > bestScore + 1e-9)
                    {
                        bestScore = score;
                        best.Home = h;
                        best.Away = a;
                    }
                }
            }
            if (bestScore < 1.0)
                best.Ring = OnGrass(home[best.Home]) < OnGrass(away[best.Away]) ? 0 : 1;
            return best;
        }

        /// <summary>1 or more when the two kits read well.</summary>
        public static double Score(Kit home, Kit away)
        {
            double teams = Separation(KitPainter.Hex(home.Shirt), KitPainter.Hex(away.Shirt)) * 0.8
                + Separation(KitPainter.Hex(home.Shorts), KitPainter.Hex(away.Shorts)) * 0.2;
            return Math.Min(teams / TeamsNeed, Math.Min(OnGrass(home), OnGrass(away)) / GrassNeed);
        }

        /// <summary>How far a kit is from the pitch: mostly the shirt, the shorts help.</summary>
        public static double OnGrass(Kit kit)
        {
            Color32 shirt = KitPainter.Hex(kit.Shirt), shorts = KitPainter.Hex(kit.Shorts);
            double worst = double.MaxValue;
            foreach (Color32 green in Grass)
                worst = Math.Min(worst, Separation(shirt, green) * 0.75 + Separation(shorts, green) * 0.25);
            return worst;
        }

        /// <summary>CIELAB distance with lightness weighted up and hue and chroma down.</summary>
        public static double Separation(Color32 a, Color32 b)
        {
            Lab(a, out double l1, out double a1, out double b1);
            Lab(b, out double l2, out double a2, out double b2);
            double da = a1 - a2, db = b1 - b2;
            return Math.Abs(l1 - l2) * 1.2 + Math.Sqrt(da * da + db * db) * 0.4;
        }

        private static void Lab(Color32 c, out double l, out double a, out double b)
        {
            double r = Linear(c.r), g = Linear(c.g), bl = Linear(c.b);
            double x = F((0.4124 * r + 0.3576 * g + 0.1805 * bl) / 0.95047);
            double y = F(0.2126 * r + 0.7152 * g + 0.0722 * bl);
            double z = F((0.0193 * r + 0.1192 * g + 0.9505 * bl) / 1.08883);
            l = 116.0 * y - 16.0;
            a = 500.0 * (x - y);
            b = 200.0 * (y - z);
        }

        private static double Linear(byte channel)
        {
            double v = channel / 255.0;
            return v <= 0.04045 ? v / 12.92 : Math.Pow((v + 0.055) / 1.055, 2.4);
        }

        private static double F(double t) => t > 0.008856 ? Math.Pow(t, 1.0 / 3.0) : 7.787 * t + 16.0 / 116.0;
    }
}
