using System;
using System.Collections.Generic;

namespace UaiFoot.Game
{
    /// <summary>The choices of the screen settings, free of the engine so they can be tested.</summary>
    public static class DisplayRules
    {
        public const int MinWidth = 1280, MinHeight = 720;

        /// <summary>
        /// The monitor's sizes once each (refresh rates merged), at least 1280x720, largest first.
        /// A window only gets the sizes that fit on the desktop beside its frame.
        /// </summary>
        public static List<(int Width, int Height)> Resolutions(IEnumerable<(int Width, int Height)> modes,
            int desktopWidth, int desktopHeight, bool windowed)
        {
            var result = new List<(int Width, int Height)>();
            void Offer((int Width, int Height) size)
            {
                if (size.Width < MinWidth || size.Height < MinHeight || result.Contains(size))
                    return;
                if (windowed && (size.Width > desktopWidth || size.Height > desktopHeight
                    || size.Width == desktopWidth && size.Height == desktopHeight))
                    return;
                result.Add(size);
            }

            foreach ((int Width, int Height) mode in modes)
                Offer(mode);
            Offer((desktopWidth, desktopHeight));
            // a tiny monitor still has one choice
            if (result.Count == 0)
                result.Add((MinWidth, MinHeight));
            result.Sort((a, b) => a.Width != b.Width ? b.Width - a.Width : b.Height - a.Height);
            return result;
        }

        /// <summary>The saved size if it is still on offer, else the recommended one, else the largest.</summary>
        public static (int Width, int Height) Choose(List<(int Width, int Height)> offered,
            int savedWidth, int savedHeight, int desktopWidth, int desktopHeight)
        {
            if (offered.Contains((savedWidth, savedHeight)))
                return (savedWidth, savedHeight);
            return offered.Contains((desktopWidth, desktopHeight)) ? (desktopWidth, desktopHeight) : offered[0];
        }
    }

    /// <summary>A change that undoes itself unless confirmed in time.</summary>
    public sealed class Countdown
    {
        private float left;

        public Countdown(float seconds) => left = seconds;

        public bool Expired => left <= 0f;
        /// <summary>Whole seconds to show.</summary>
        public int Seconds => (int)Math.Ceiling(Math.Max(0f, left));

        public void Tick(float dt) => left -= dt;
    }
}
