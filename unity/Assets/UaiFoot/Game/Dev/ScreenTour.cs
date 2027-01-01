#if UNITY_STANDALONE && !UNITY_EDITOR
using System;
using System.Collections;
using System.IO;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// Plays one friendly by itself, pressing the real buttons, and saves pictures of every screen.
    /// Only runs with "-tour FOLDER" on the command line, so a build can be checked where nobody can play it.
    /// Exits with 1 if any error was logged or a screen did not show up.
    /// </summary>
    public sealed class ScreenTour : MonoBehaviour
    {
        private const float StepTimeout = 20f, HalfTimeout = 240f;

        private string folder;
        private int shots, problems;
        private UIDocument document;

        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.AfterSceneLoad)]
        private static void Boot()
        {
            string[] args = Environment.GetCommandLineArgs();
            int at = Array.IndexOf(args, "-tour");
            if (at < 0 || at + 1 >= args.Length)
                return;
            var host = new GameObject("ScreenTour");
            DontDestroyOnLoad(host);
            host.AddComponent<ScreenTour>().folder = args[at + 1];
        }

        private void Awake() => Application.logMessageReceived += OnLog;

        private void OnLog(string message, string stack, LogType type)
        {
            // build servers have no sound card
            if (message.IndexOf("FMOD", StringComparison.Ordinal) >= 0 || message.IndexOf("audio device", StringComparison.OrdinalIgnoreCase) >= 0)
                return;
            if (type == LogType.Error || type == LogType.Exception || type == LogType.Assert)
                problems++;
        }

        private IEnumerator Start()
        {
            Directory.CreateDirectory(folder);
            App app = null;
            while (app == null || app.Data == null)
            {
                app = FindAnyObjectByType<App>();
                yield return null;
            }
            document = FindAnyObjectByType<UIDocument>();
            yield return Shot("home");

            app.Show(new ClubSelectView(app));
            yield return Shot("clubs-empty");
            app.Choice.Home = app.Data.Clubs[3].Id;
            app.Choice.Away = app.Data.Clubs[4].Id;
            app.Choice.UserSide = 0;
            app.Choice.Seed = 2;
            app.Show(new ClubSelectView(app));
            yield return Shot("clubs-picked");

            yield return Press("next");
            yield return Shot("pre-match");
            yield return Press("start");
            yield return Shot("kick-off");
            for (int i = 0; i < 4; i++)
            {
                yield return new WaitForSecondsRealtime(3f);
                yield return Shot("play");
            }
            yield return Press("camera");
            yield return Shot("whole-pitch");
            yield return Press("tab-bench");
            yield return Shot("bench");
            yield return Press("tab-stats");
            yield return Shot("stats");
            yield return Press("tab-feed");
            yield return Press("speed-4");

            yield return WaitFor("resume", HalfTimeout);
            yield return Shot("half-time");
            yield return Press("resume");
            yield return new WaitForSecondsRealtime(6f);
            yield return Shot("second-half");
            yield return Press("skip");
            yield return WaitFor("rematch", StepTimeout);
            yield return Shot("full-time");

            Debug.Log($"ScreenTour: {shots} pictures, {problems} problems");
            Application.Quit(problems > 0 ? 1 : 0);
        }

        private Button Visible(string name)
        {
            Button button = document.rootVisualElement.Q<Button>(name);
            return button != null && button.worldBound.width > 0f ? button : null;
        }

        private IEnumerator WaitFor(string name, float timeout)
        {
            for (float t = 0f; t < timeout && Visible(name) == null; t += Time.unscaledDeltaTime)
                yield return null;
            if (Visible(name) == null)
                Debug.LogError("ScreenTour: button not on screen: " + name);
        }

        private IEnumerator Press(string name)
        {
            yield return WaitFor(name, StepTimeout);
            Button button = Visible(name);
            if (button == null)
                yield break;
            using (NavigationSubmitEvent submit = NavigationSubmitEvent.GetPooled())
            {
                submit.target = button;
                button.SendEvent(submit);
            }
            yield return null;
        }

        private IEnumerator Shot(string name)
        {
            // layout and fonts settle over a few frames
            yield return new WaitForSecondsRealtime(0.6f);
            shots++;
            ScreenCapture.CaptureScreenshot(Path.Combine(folder, $"{shots:00}-{name}.png"));
            yield return new WaitForSecondsRealtime(0.4f);
        }
    }
}
#endif
