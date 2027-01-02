using System;
using System.Collections;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Text;
using UnityEngine;
using UnityEngine.SceneManagement;
#if PLAYTEST_NOTES_INPUT_SYSTEM && ENABLE_INPUT_SYSTEM
using UnityEngine.InputSystem;
#endif

// Without these two, code stripping would remove an assembly that nothing else references.
[assembly: UnityEngine.Scripting.AlwaysLinkAssembly]
[assembly: UnityEngine.Scripting.Preserve]

namespace SawCunha.PlaytestNotes
{
    /// <summary>
    /// F8 while playing: takes a screenshot, pauses and lets the player type what went wrong.
    /// The keyboard is read directly because OnGUI receives no input when only the Input System is active.
    /// </summary>
    public class PlaytestOverlay : MonoBehaviour
    {
        const int MaxErrors = 5;
        const int MaxLength = 300;
        static readonly string[] Severities = { "low", "medium", "high", "blocker" };
        // The log callback runs on any thread.
        static readonly object ErrorLock = new object();
        static readonly List<string> Errors = new List<string>();

        readonly StringBuilder typed = new StringBuilder();
        bool writing;
        bool capturing;
        int severity;
        float savedTimeScale;
        byte[] screenshot;
        string message;
        float messageUntil;
#if PLAYTEST_NOTES_INPUT_SYSTEM && ENABLE_INPUT_SYSTEM
        List<InputAction> suspended;
        Keyboard listening;
#endif

        /// <summary>Folder shared by the editor and the builds of the same game on this computer.</summary>
        public static string InboxFolder => Path.Combine(Application.persistentDataPath, "playtest-notes");

        static bool Portuguese => Application.systemLanguage == SystemLanguage.Portuguese;

        static string Say(string pt, string en) => Portuguese ? pt : en;

        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.BeforeSceneLoad)]
        [UnityEngine.Scripting.Preserve]
        static void Create()
        {
            lock (ErrorLock)
                Errors.Clear();
            var host = new GameObject("Playtest Notes") { hideFlags = HideFlags.HideInHierarchy };
            DontDestroyOnLoad(host);
            host.AddComponent<PlaytestOverlay>();
        }

        void OnEnable()
        {
            Application.logMessageReceivedThreaded += OnLog;
        }

        void OnDisable()
        {
            Application.logMessageReceivedThreaded -= OnLog;
            if (writing)
                Close();
        }

        static void OnLog(string condition, string stack, LogType type)
        {
            if (type != LogType.Error && type != LogType.Exception && type != LogType.Assert)
                return;
            string place = (stack ?? "").Trim().Split('\n')[0].Trim();
            string entry = place.Length == 0 ? condition : condition + " @ " + place;
            lock (ErrorLock)
            {
                Errors.Remove(entry);
                Errors.Add(entry);
                if (Errors.Count > MaxErrors)
                    Errors.RemoveAt(0);
            }
        }

        void Update()
        {
            if (!writing)
            {
                if (!capturing && TogglePressed())
                    StartCoroutine(Open());
                return;
            }
            ReadLegacyText();
            if (BackspacePressed() && typed.Length > 0)
                typed.Length--;
            if (UpPressed())
                severity = Math.Min(severity + 1, Severities.Length - 1);
            if (DownPressed())
                severity = Math.Max(severity - 1, 0);
            if (CancelPressed() || TogglePressed())
                Close();
            else if (ConfirmPressed() && typed.ToString().Trim().Length > 0)
                Save();
        }

        IEnumerator Open()
        {
            capturing = true;
            // The picture must be taken before the box covers the game.
            yield return new WaitForEndOfFrame();
            screenshot = null;
            Texture2D picture = null;
            try
            {
                picture = ScreenCapture.CaptureScreenshotAsTexture();
                screenshot = picture.EncodeToPNG();
            }
            catch (Exception e)
            {
                Debug.LogWarning("Playtest Notes: no screenshot. " + e.Message);
            }
            if (picture != null)
                Destroy(picture);
            typed.Length = 0;
            severity = 1;
            savedTimeScale = Time.timeScale;
            Time.timeScale = 0f;
            SuspendGameInput();
            writing = true;
            capturing = false;
        }

        void Close()
        {
            writing = false;
            Time.timeScale = savedTimeScale;
            ResumeGameInput();
        }

        void Save()
        {
            try
            {
                Directory.CreateDirectory(InboxFolder);
                string name = DateTime.Now.ToString("yyyyMMdd-HHmmss-fff", CultureInfo.InvariantCulture);
                var note = Describe();
                if (screenshot != null)
                {
                    note.image = name + ".png";
                    File.WriteAllBytes(Path.Combine(InboxFolder, note.image), screenshot);
                }
                // Written under another name first, so that the editor never reads half a file.
                string file = Path.Combine(InboxFolder, name + ".json");
                File.WriteAllText(file + ".tmp", JsonUtility.ToJson(note, true));
                File.Move(file + ".tmp", file);
                Close();
                Tell(Say("Anotado", "Noted"));
            }
            catch (Exception e)
            {
                // Keeps the box open: the text would be lost.
                Tell(Say("Não consegui salvar: ", "Could not save: ") + e.Message);
            }
        }

        PlaytestNote Describe()
        {
            var scenes = new List<string>();
            for (int i = 0; i < SceneManager.sceneCount; i++)
                scenes.Add(SceneManager.GetSceneAt(i).name);
            string[] errors;
            lock (ErrorLock)
                errors = Errors.ToArray();
            Camera view = Camera.main;
            return new PlaytestNote
            {
                text = typed.ToString().Trim(),
                severity = Severities[severity],
                date = DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss", CultureInfo.InvariantCulture),
                fromBuild = !Application.isEditor,
                buildGuid = Application.isEditor ? "" : Application.buildGUID,
                version = Application.version,
                unity = Application.unityVersion,
                platform = Application.platform.ToString(),
                device = SystemInfo.operatingSystem,
                graphics = SystemInfo.graphicsDeviceName + ", " + SystemInfo.graphicsDeviceType,
                screen = Screen.width + "x" + Screen.height,
                scenes = string.Join(", ", scenes.ToArray()),
                camera = view == null ? "" : view.transform.position.ToString("F1", CultureInfo.InvariantCulture),
                gameTime = Time.timeSinceLevelLoad,
                frame = Time.frameCount,
                errors = errors
            };
        }

        void Tell(string text)
        {
            message = text;
            messageUntil = Time.realtimeSinceStartup + 2.5f;
        }

        void OnGUI()
        {
            bool telling = Time.realtimeSinceStartup < messageUntil;
            if (!writing && !telling)
                return;
            float scale = Mathf.Max(0.5f, Screen.height / 720f);
            float width = Screen.width / scale;
            GUI.matrix = Matrix4x4.Scale(new Vector3(scale, scale, 1f));
            GUI.depth = -1000;
            var style = new GUIStyle(GUI.skin.label) { fontSize = 18, wordWrap = true, richText = false };
            if (telling)
            {
                GUI.Box(new Rect(12, 12, 420, 40), GUIContent.none);
                GUI.Label(new Rect(24, 18, 400, 30), message, style);
            }
            if (!writing)
                return;
            var box = new Rect(width * 0.15f, 440, width * 0.7f, 190);
            // Twice, because one layer of the default skin is too transparent over a bright game.
            GUI.Box(box, GUIContent.none);
            GUI.Box(box, GUIContent.none);
            var line = new Rect(box.x + 16, box.y + 10, box.width - 32, 26);
            GUI.Label(line, Say("O que aconteceu?", "What went wrong?"), style);
            line.y += 30;
            line.height = 84;
            GUI.Label(line, typed + "_", style);
            line.y += 88;
            line.height = 26;
            GUI.Label(line, Say("Gravidade: ", "Severity: ") + SeverityName(), style);
            line.y += 26;
            GUI.Label(line, Say("Enter salva   Esc cancela   ↑ ↓ gravidade", "Enter saves   Esc cancels   ↑ ↓ severity"), style);
        }

        string SeverityName()
        {
            string[] pt = { "baixa", "média", "alta", "bloqueia o jogo" };
            return Portuguese ? pt[severity] : Severities[severity];
        }

        void AddCharacter(char c)
        {
            if (writing && !char.IsControl(c) && typed.Length < MaxLength)
                typed.Append(c);
        }

#if PLAYTEST_NOTES_INPUT_SYSTEM && ENABLE_INPUT_SYSTEM
        void SuspendGameInput()
        {
            suspended = InputSystem.ListEnabledActions();
            foreach (InputAction action in suspended)
                action.Disable();
            listening = Keyboard.current;
            if (listening != null)
                listening.onTextInput += AddCharacter;
        }

        void ResumeGameInput()
        {
            if (listening != null)
                listening.onTextInput -= AddCharacter;
            listening = null;
            if (suspended == null)
                return;
            foreach (InputAction action in suspended)
                action.Enable();
            suspended = null;
        }

        void ReadLegacyText() { }

        static bool Pressed(Key key) => Keyboard.current != null && Keyboard.current[key].wasPressedThisFrame;

        static bool TogglePressed() => Pressed(Key.F8);
        static bool ConfirmPressed() => Pressed(Key.Enter) || Pressed(Key.NumpadEnter);
        static bool CancelPressed() => Pressed(Key.Escape);
        static bool BackspacePressed() => Pressed(Key.Backspace);
        static bool UpPressed() => Pressed(Key.UpArrow);
        static bool DownPressed() => Pressed(Key.DownArrow);
#else
        void SuspendGameInput() { }

        void ResumeGameInput() { }

        void ReadLegacyText()
        {
            foreach (char c in Input.inputString)
                AddCharacter(c);
        }

        static bool TogglePressed() => Input.GetKeyDown(KeyCode.F8);
        static bool ConfirmPressed() => Input.GetKeyDown(KeyCode.Return) || Input.GetKeyDown(KeyCode.KeypadEnter);
        static bool CancelPressed() => Input.GetKeyDown(KeyCode.Escape);
        static bool BackspacePressed() => Input.GetKeyDown(KeyCode.Backspace);
        static bool UpPressed() => Input.GetKeyDown(KeyCode.UpArrow);
        static bool DownPressed() => Input.GetKeyDown(KeyCode.DownArrow);
#endif
    }
}
