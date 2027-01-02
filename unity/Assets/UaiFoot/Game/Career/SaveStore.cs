// The save slots on disk, or on IndexedDB in the browser (T008-P2). The rule: what cannot be read is never deleted,
// and the last good file survives any write that fails half way.
using System;
using System.IO;
#if UNITY_WEBGL && !UNITY_EDITOR
using System.Runtime.InteropServices;
#endif
using UaiFoot.Core;
using UnityEngine;

namespace UaiFoot.Game
{
    public sealed class SaveStore
    {
        public const int Slots = 3;

        private static SaveStore _default;
        private readonly string _folder;

        /// <param name="folder">Tests pass a temporary folder.</param>
        public SaveStore(string folder) => _folder = folder ?? throw new ArgumentNullException(nameof(folder));

        public static SaveStore Default => _default ??= new SaveStore(Path.Combine(Application.persistentDataPath, "saves"));

        /// <param name="fromBackup">The .sav is missing or unreadable and the answer comes from the .bak.</param>
        public LoadError Summary(int slot, out SaveSummary summary, out bool fromBackup) =>
            FromEither(slot, SaveCodec.ReadSummary, out summary, out fromBackup);

        /// <param name="fromBackup">The .sav is missing or unreadable and the answer comes from the .bak.</param>
        public LoadError Load(int slot, out CareerState state, out bool fromBackup) =>
            FromEither(slot, SaveCodec.Read, out state, out fromBackup);

        /// <summary>False: could not write; the previous file stays.</summary>
        public bool Save(int slot, Career career)
        {
            string path = PathOf(slot);
            byte[] bytes = SaveCodec.Write(career.State, SummaryOf(career));
            try
            {
                Directory.CreateDirectory(_folder);
                string temp = path + ".tmp";
                File.WriteAllBytes(temp, bytes);
                if (!File.ReadAllBytes(temp).AsSpan().SequenceEqual(bytes))
                {
                    return false;
                }
                if (File.Exists(path))
                {
                    if (SaveCodec.ReadSummary(File.ReadAllBytes(path), out _) == LoadError.None)
                    {
                        File.Copy(path, path + ".bak", true);
                        // netstandard 2.1 has no Move with overwrite; a crash between the two lines leaves the .bak
                        File.Delete(path);
                    }
                    else
                    {
                        // damaged or from a newer game: set it aside, it must not replace the good .bak
                        File.Move(path, FreeName(path + ".bad"));
                    }
                }
                File.Move(temp, path);
            }
            catch (Exception e) when (e is IOException || e is UnauthorizedAccessException)
            {
                // the caller tells the player; no engine log, so this runs in the tests outside the editor too
                return false;
            }
            Sync();
            return true;
        }

        /// <summary>The player asked to erase the slot: the save and its backup. Files set aside stay.</summary>
        public void Delete(int slot)
        {
            string path = PathOf(slot);
            if (!Directory.Exists(_folder))
            {
                return;
            }
            File.Delete(path + ".tmp");
            File.Delete(path + ".bak");
            File.Delete(path);
            Sync();
        }

        private delegate LoadError Reader<T>(byte[] bytes, out T value);

        private LoadError FromEither<T>(int slot, Reader<T> read, out T value, out bool fromBackup) where T : class
        {
            string path = PathOf(slot);
            fromBackup = false;
            LoadError error = FromFile(path, read, out value);
            if (error == LoadError.None)
            {
                return error;
            }
            LoadError backup = FromFile(path + ".bak", read, out T old);
            if (backup == LoadError.None)
            {
                value = old;
                fromBackup = true;
                return LoadError.None;
            }
            return error != LoadError.Empty ? error : backup;
        }

        private static LoadError FromFile<T>(string path, Reader<T> read, out T value) where T : class
        {
            value = null;
            try
            {
                return File.Exists(path) ? read(File.ReadAllBytes(path), out value) : LoadError.Empty;
            }
            catch (Exception e) when (e is IOException || e is UnauthorizedAccessException)
            {
                return LoadError.Damaged;
            }
        }

        // in a cup Fixture.Round is the phase: the slot shows the league's round
        private static int NextLeagueRound(Career career)
        {
            foreach (Fixture fixture in career.NextFixtures(int.MaxValue))
            {
                if (fixture.Cup == Cup.None)
                    return fixture.Round;
            }
            return 0;
        }

        private static SaveSummary SummaryOf(Career career)
        {
            CareerState state = career.State;
            var summary = new SaveSummary
            {
                CoachName = state.CoachName,
                ClubId = state.ClubId,
                Level = state.ClubId < 0 ? 0 : career.LevelOf(state.ClubId),
                Year = state.Year,
                Date = state.Date,
                // 0 once there is no match left to play
                Round = NextLeagueRound(career),
            };
            if (summary.Level > 0)
            {
                foreach (TableRow row in career.Table(summary.Level))
                {
                    if (row.ClubId == state.ClubId)
                    {
                        summary.Position = row.Position;
                    }
                }
            }
            return summary;
        }

        private static string FreeName(string path)
        {
            string name = path;
            for (int i = 2; File.Exists(name); i++)
            {
                name = path + i;
            }
            return name;
        }

        private string PathOf(int slot)
        {
            if (slot < 1 || slot > Slots)
            {
                throw new ArgumentOutOfRangeException(nameof(slot));
            }
            return Path.Combine(_folder, "slot" + slot + ".sav");
        }

#if UNITY_WEBGL && !UNITY_EDITOR
        [DllImport("__Internal")]
        private static extern void UaiFootSyncSaves();
#endif

        /// <summary>The browser keeps files in memory until they are sent to IndexedDB.</summary>
        private static void Sync()
        {
#if UNITY_WEBGL && !UNITY_EDITOR
            UaiFootSyncSaves();
#endif
        }
    }
}
