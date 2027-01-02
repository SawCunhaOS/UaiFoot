using System;
using UnityEngine;

namespace UaiFoot.Game
{
    /// <summary>Player options, kept between runs in PlayerPrefs (not in the save game). Volumes go from 0 to 10.</summary>
    public static class Settings
    {
        public const int MaxVolume = 10;

        private static readonly string[] Keys =
        {
            "fullscreen", "width", "height", "vsync", "volumeMaster", "volumeMusic", "volumeEffects",
            "volumeCrowd", "mute", "matchSpeed", "showIntro", "reducedMotion", "newspaper", "tips",
        };

        public static bool Fullscreen
        {
            get => Get("fullscreen", 1) != 0;
            set => Save("fullscreen", value ? 1 : 0);
        }

        /// <summary>0 until the player picks one: the monitor's own when full screen.</summary>
        public static int Width => Get("width", 0);
        public static int Height => Get("height", 0);

        public static void SetResolution(int width, int height)
        {
            PlayerPrefs.SetInt("width", width);
            Save("height", height);
        }

        public static bool VSync
        {
            get => Get("vsync", 1) != 0;
            set => Save("vsync", value ? 1 : 0);
        }

        public static int Master
        {
            get => Get("volumeMaster", MaxVolume);
            set => SaveVolume("volumeMaster", value);
        }

        public static int Music
        {
            get => Get("volumeMusic", 7);
            set => SaveVolume("volumeMusic", value);
        }

        public static int Effects
        {
            get => Get("volumeEffects", 8);
            set => SaveVolume("volumeEffects", value);
        }

        public static int Crowd
        {
            get => Get("volumeCrowd", 6);
            set => SaveVolume("volumeCrowd", value);
        }

        public static bool Mute
        {
            get => Get("mute", 0) != 0;
            set => Save("mute", value ? 1 : 0);
        }

        /// <summary>Speed a match starts at: 1, 2 or 4.</summary>
        public static int MatchSpeed
        {
            get => Get("matchSpeed", 1);
            set => Save("matchSpeed", value);
        }

        public static bool ShowIntro
        {
            get => Get("showIntro", 1) != 0;
            set => Save("showIntro", value ? 1 : 0);
        }

        public static bool ReducedMotion
        {
            get => Get("reducedMotion", 0) != 0;
            set => Save("reducedMotion", value ? 1 : 0);
        }

        /// <summary>When the front page comes up: 0 always, 1 only the big ones, 2 never.</summary>
        public static int Newspaper
        {
            get => Get("newspaper", 0);
            set => Save("newspaper", value);
        }

        /// <summary>0..1 of a channel after the general volume and mute.</summary>
        public static float Volume(int channel) => Mute ? 0f : Master * channel / (float)(MaxVolume * MaxVolume);

        public static void Restore()
        {
            foreach (string key in Keys)
                PlayerPrefs.DeleteKey(key);
            PlayerPrefs.Save();
        }

        private static int Get(string key, int fallback) => PlayerPrefs.GetInt(key, fallback);

        private static void SaveVolume(string key, int value) => Save(key, Math.Max(0, Math.Min(MaxVolume, value)));

        private static void Save(string key, int value)
        {
            PlayerPrefs.SetInt(key, value);
            PlayerPrefs.Save();
        }
    }
}
