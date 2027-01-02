using System;
using System.Collections;
using System.Collections.Generic;
using System.Diagnostics;
using UnityEngine;
#if ENABLE_INPUT_SYSTEM && !ENABLE_LEGACY_INPUT_MANAGER
using UnityEngine.InputSystem;
#endif

/// <summary>
/// Debug window for the editor and development builds. F1 opens it, arrows choose, Enter runs.
/// Calls to its methods are removed by the compiler from the final build.
/// </summary>
public static class DebugMenu
{
    /// <summary>Same group and label replaces the previous one, so registering again after a scene reload is safe.</summary>
    [Conditional("UNITY_EDITOR"), Conditional("DEVELOPMENT_BUILD")]
    public static void Add(string group, string label, Action action)
    {
#if UNITY_EDITOR || DEVELOPMENT_BUILD
        Commands[(group, label)] = action;
#endif
    }

    [Conditional("UNITY_EDITOR"), Conditional("DEVELOPMENT_BUILD")]
    public static void Watch(string group, string label, Func<string> read)
    {
#if UNITY_EDITOR || DEVELOPMENT_BUILD
        Values[(group, label)] = read;
#endif
    }

    /// <summary>Call it in the OnDestroy of whoever registered the group.</summary>
    [Conditional("UNITY_EDITOR"), Conditional("DEVELOPMENT_BUILD")]
    public static void Remove(string group)
    {
#if UNITY_EDITOR || DEVELOPMENT_BUILD
        foreach (var key in new List<(string Group, string Label)>(Commands.Keys))
            if (key.Group == group) Commands.Remove(key);
        foreach (var key in new List<(string Group, string Label)>(Values.Keys))
            if (key.Group == group) Values.Remove(key);
#endif
    }

    /// <summary>Call it when a match starts: from here on, Used is false until a command runs.</summary>
    [Conditional("UNITY_EDITOR"), Conditional("DEVELOPMENT_BUILD")]
    public static void NewMatch()
    {
#if UNITY_EDITOR || DEVELOPMENT_BUILD
        Used = false;
#endif
    }

#if UNITY_EDITOR || DEVELOPMENT_BUILD
    /// <summary>True after a command runs. Do not send score, achievements or telemetry from this match.</summary>
    public static bool Used { get; private set; }

    static readonly SortedDictionary<(string Group, string Label), Action> Commands = new();
    static readonly SortedDictionary<(string Group, string Label), Func<string>> Values = new();

    [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.SubsystemRegistration)]
    static void Reset()
    {
        // Static fields survive between plays when domain reload is turned off.
        Commands.Clear();
        Values.Clear();
        Used = false;
    }

    [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.BeforeSceneLoad)]
    static void Create()
    {
        var host = new GameObject("DebugMenu");
        UnityEngine.Object.DontDestroyOnLoad(host);
        host.AddComponent<DebugMenuWindow>();
    }

    sealed class DebugMenuWindow : MonoBehaviour
    {
        static readonly float[] Speeds = { 0f, 0.25f, 1f, 4f };
        readonly List<(string Group, string Label, Action Action)> entries = new();
        const int Rows = 15;
        bool open;
        int selected;

        // The keyboard is read here because OnGUI receives no input when only the Input System package is active.
        // For the same reason the mouse works on the buttons only with Active Input Handling set to Both.
        void Update()
        {
            if (Pressed(Toggle)) open = !open;
            if (!open) return;
            // The list changes when a scene registers or removes a group, and the marker must stay on the same command.
            var current = selected < entries.Count ? (entries[selected].Group, entries[selected].Label) : default;
            Collect();
            int same = entries.FindIndex(e => (e.Group, e.Label) == current);
            selected = same >= 0 ? same : Math.Min(selected, entries.Count - 1);
            if (Pressed(Down)) selected++;
            if (Pressed(Up)) selected--;
            selected = (selected + entries.Count) % entries.Count;
            if (Pressed(Confirm)) Run(entries[selected].Action);
        }

        void Collect()
        {
            entries.Clear();
            foreach (var speed in Speeds) entries.Add(("Time", "x" + speed, () => Time.timeScale = speed));
            entries.Add(("Time", "one frame", () => StartCoroutine(OneFrame())));
            foreach (var pair in Commands) entries.Add((pair.Key.Group, pair.Key.Label, pair.Value));
        }

        static IEnumerator OneFrame()
        {
            Time.timeScale = 1f;
            yield return null;
            Time.timeScale = 0f;
        }

        static void Run(Action action)
        {
            Used = true;
            try { action(); }
            catch (Exception e) { UnityEngine.Debug.LogException(e); }
        }

        void OnGUI()
        {
            if (Used) GUI.Label(new Rect(10, Screen.height - 25, 300, 20), "DEBUG USED IN THIS MATCH");
            if (!open || entries.Count == 0) return;

            GUILayout.BeginArea(new Rect(10, 10, 320, Screen.height - 50), GUI.skin.box);
            foreach (var pair in Values) GUILayout.Label(pair.Key.Label + ": " + Read(pair.Value));
            string group = null;
            Action clicked = null;
            // Only the lines around the marker, so a long list never leaves the screen.
            int first = Math.Max(0, Math.Min(selected - Rows / 2, entries.Count - Rows));
            for (int i = first; i < Math.Min(first + Rows, entries.Count); i++)
            {
                if (entries[i].Group != group) GUILayout.Label("- " + (group = entries[i].Group));
                if (GUILayout.Button((i == selected ? "> " : "") + entries[i].Label)) clicked = entries[i].Action;
            }
            GUILayout.EndArea();
            // After drawing, because a command may load a scene and change the list.
            if (clicked != null) Run(clicked);
        }

        static string Read(Func<string> read)
        {
            // The object behind the value may have been destroyed with the scene.
            try { return read(); }
            catch (Exception e) { return e.GetType().Name; }
        }

#if ENABLE_INPUT_SYSTEM && !ENABLE_LEGACY_INPUT_MANAGER
        const Key Toggle = Key.F1, Down = Key.DownArrow, Up = Key.UpArrow, Confirm = Key.Enter;
        static bool Pressed(Key key) => Keyboard.current != null && Keyboard.current[key].wasPressedThisFrame;
#else
        const KeyCode Toggle = KeyCode.F1, Down = KeyCode.DownArrow, Up = KeyCode.UpArrow, Confirm = KeyCode.Return;
        static bool Pressed(KeyCode key) => Input.GetKeyDown(key);
#endif
    }
#else
    /// <summary>Always false in the final build, so the code that asks still compiles.</summary>
    public static bool Used => false;
#endif
}
