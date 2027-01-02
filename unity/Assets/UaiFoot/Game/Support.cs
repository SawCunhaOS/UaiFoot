using System;
using System.IO;
using System.Text;
#if UNITY_WEBGL && !UNITY_EDITOR
using System.Runtime.InteropServices;
#endif
using UnityEngine;

namespace UaiFoot.Game
{
    /// <summary>
    /// Files the player takes out or brings in (E08-04 and E08-05) and what only the browser page can answer.
    /// Nothing here sends anything anywhere.
    /// </summary>
    public static class Support
    {
        public const string SaveExtension = ".uaisave";
        /// <summary>Far larger than any save.</summary>
        public const int LargestSave = 4 * 1024 * 1024;

        /// <summary>The state of <see cref="Picked"/> while the player is still choosing.</summary>
        public const int Choosing = -1, Cancelled = -2, Unreadable = -3;

        /// <summary>Where the files go on the PC; in the browser they are downloaded.</summary>
        public static string Folder(string name) => Path.Combine(Application.persistentDataPath, name);

        /// <summary>The report the player saves or copies: their words, the version and the save.</summary>
        public static string Report(string words, string version, string where, DateTime now, string error, int slot, byte[] save,
            string numbers = null)
        {
            var report = new StringBuilder()
                .AppendLine("UaiFoot: relato de problema")
                .AppendLine("Versão: " + version)
                .AppendLine("Onde: " + where)
                .AppendLine("Quando: " + now.ToString("yyyy-MM-dd HH:mm"))
                .AppendLine()
                .AppendLine("O que aconteceu:")
                .AppendLine(string.IsNullOrWhiteSpace(words) ? "(nada escrito)" : words.Trim());
            if (!string.IsNullOrEmpty(error))
                report.AppendLine().AppendLine("Último erro:").AppendLine(error);
            if (!string.IsNullOrEmpty(numbers))
                report.AppendLine().AppendLine(numbers.TrimEnd());
            report.AppendLine();
            if (save == null)
                report.AppendLine("Sem save.");
            else
                report.AppendLine($"Save do espaço {slot} (base64):").AppendLine(Convert.ToBase64String(save));
            return report.ToString();
        }

        /// <summary>Writes the file and returns where; in the browser downloads it and returns null.</summary>
        public static string Deliver(string folder, string name, byte[] bytes)
        {
#if UNITY_WEBGL && !UNITY_EDITOR
            UaiFootDownload(name, bytes, bytes.Length);
            return null;
#else
            Directory.CreateDirectory(Folder(folder));
            string path = Path.Combine(Folder(folder), name);
            File.WriteAllBytes(path, bytes);
            return path;
#endif
        }

        public static void Copy(string text)
        {
#if UNITY_WEBGL && !UNITY_EDITOR
            UaiFootCopy(text);
#else
            GUIUtility.systemCopyBuffer = text;
#endif
        }

        public static void OpenFolder(string name)
        {
            Directory.CreateDirectory(Folder(name));
            Application.OpenURL(new Uri(Folder(name)).AbsoluteUri);
        }

#if UNITY_WEBGL && !UNITY_EDITOR
        [DllImport("__Internal")] private static extern void UaiFootDownload(string name, byte[] data, int length);
        [DllImport("__Internal")] private static extern void UaiFootCopy(string text);
        [DllImport("__Internal")] private static extern void UaiFootPickFile();
        [DllImport("__Internal")] private static extern int UaiFootPickState();
        [DllImport("__Internal")] private static extern void UaiFootPickRead(byte[] into);
        [DllImport("__Internal")] private static extern void UaiFootStorageProbe();
        [DllImport("__Internal")] private static extern int UaiFootStorageState();
        [DllImport("__Internal")] private static extern void UaiFootReload();

        public static void Pick() => UaiFootPickFile();

        /// <summary><see cref="Choosing"/>, <see cref="Cancelled"/>, <see cref="Unreadable"/> or the length read.</summary>
        public static int Picked(out byte[] bytes)
        {
            bytes = null;
            int state = UaiFootPickState();
            if (state >= 0)
            {
                bytes = new byte[state];
                UaiFootPickRead(bytes);
            }
            return state;
        }

        public static void ProbeStorage() => UaiFootStorageProbe();

        /// <summary>The tab refuses to keep anything.</summary>
        public static bool StorageRefused => UaiFootStorageState() == 2;

        public static void Reload() => UaiFootReload();

        [DllImport("__Internal")] private static extern string UaiFootPageVersion();
        [DllImport("__Internal")] private static extern string UaiFootUpdateReady();
        [DllImport("__Internal")] private static extern int UaiFootOffline();
        [DllImport("__Internal")] private static extern int UaiFootInstall();
        [DllImport("__Internal")] private static extern void UaiFootAskInstall();
        [DllImport("__Internal")] private static extern void UaiFootApplyUpdate();
        [DllImport("__Internal")] private static extern int UaiFootApplyFailed();
        [DllImport("__Internal")] private static extern int UaiFootOnline();
        [DllImport("__Internal")] private static extern void UaiFootKeepStorage();
        [DllImport("__Internal")] private static extern int UaiFootStorageKept();

        public static string PageVersion => UaiFootPageVersion();
        public static string UpdateReady => UaiFootUpdateReady();
        public static int Offline => UaiFootOffline();
        public static int Install => UaiFootInstall();
        public static void AskInstall() => UaiFootAskInstall();
        public static void ApplyUpdate() => UaiFootApplyUpdate();
        public static bool ApplyFailed => UaiFootApplyFailed() != 0;
        public static bool Online => UaiFootOnline() != 0;
        public static void KeepStorage() => UaiFootKeepStorage();
        public static int StorageKept => UaiFootStorageKept();
#else
        // the PC takes files from a folder: there is nothing to pick, probe or reload
        public static void Pick() { }

        public static int Picked(out byte[] bytes)
        {
            bytes = null;
            return Cancelled;
        }

        public static void ProbeStorage() { }

        public static bool StorageRefused => false;

        public static void Reload() { }

        public static string PageVersion => "";
        public static string UpdateReady => "";
        public static int Offline => -1;
        public static int Install => 0;
        public static void AskInstall() { }
        public static void ApplyUpdate() { }
        public static bool ApplyFailed => false;
        public static bool Online => Application.internetReachability != NetworkReachability.NotReachable;
        public static void KeepStorage() { }
        public static int StorageKept => 0;
#endif
    }
}
