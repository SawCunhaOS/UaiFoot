using System;

namespace UaiFoot.Game
{
    /// <summary>
    /// The pixel grid rule of docs/design/art.md: the panel scale moves in quarters, so one art
    /// pixel (4 panel px) is always a whole number of screen pixels, and the panel is never
    /// smaller than 1600x900.
    /// </summary>
    public static class UiScale
    {
        public const int MinWidth = 1600, MinHeight = 900;
        /// <summary>A phone's browser may shrink the height to this on the screens whose lists give way.</summary>
        public const int PhoneMinHeight = 780;

        public static float For(int width, int height, int minHeight = MinHeight)
        {
            double fit = Math.Min(width / (double)MinWidth, height / (double)minHeight);
            // a window under 400x225 cannot hold the rule: keep the smallest step
            return (float)Math.Max(0.25, Math.Floor(fit * 4.0 + 1e-6) / 4.0);
        }
    }
}
