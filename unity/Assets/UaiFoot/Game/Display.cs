using System.Collections.Generic;
using UnityEngine;

namespace UaiFoot.Game
{
    /// <summary>Puts the screen settings on the window. The browser owns its own window.</summary>
    public static class Display
    {
        public static bool IsWeb => Application.platform == RuntimePlatform.WebGLPlayer;

        public static (int Width, int Height) Desktop =>
            (UnityEngine.Display.main.systemWidth, UnityEngine.Display.main.systemHeight);

        public static List<(int Width, int Height)> Offered(bool fullscreen)
        {
            var modes = new List<(int Width, int Height)>();
            foreach (Resolution mode in Screen.resolutions)
                modes.Add((mode.width, mode.height));
            return DisplayRules.Resolutions(modes, Desktop.Width, Desktop.Height, !fullscreen);
        }

        /// <summary>The size the saved settings ask for.</summary>
        public static (int Width, int Height) Chosen(bool fullscreen)
        {
            List<(int, int)> offered = Offered(fullscreen);
            if (!fullscreen && Settings.Width == 0)
                return offered[offered.Count - 1];
            return DisplayRules.Choose(offered, Settings.Width, Settings.Height, Desktop.Width, Desktop.Height);
        }

        public static void Apply()
        {
            QualitySettings.vSyncCount = Settings.VSync ? 1 : 0;
            if (IsWeb || Application.isEditor)
                return;
            (int width, int height) = Chosen(Settings.Fullscreen);
            Screen.SetResolution(width, height,
                Settings.Fullscreen ? FullScreenMode.FullScreenWindow : FullScreenMode.Windowed);
        }
    }
}
