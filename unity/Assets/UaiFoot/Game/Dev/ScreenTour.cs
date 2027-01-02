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
        // layout and fonts settle over a few frames, and the arrival animations end
        private const float Settled = 1.2f;

        private string folder;
        private int shots, problems;
        private UIDocument document;
        private App app;

        // before the scene: the app reads Touring as soon as it is created
        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.BeforeSceneLoad)]
        private static void Boot()
        {
            string[] args = Environment.GetCommandLineArgs();
            int at = Array.IndexOf(args, "-tour");
            if (at < 0 || at + 1 >= args.Length)
                return;
            App.Touring = true;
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
            while (app == null || app.Data == null || app.Current == null)
            {
                app = FindAnyObjectByType<App>();
                yield return null;
            }
            document = FindAnyObjectByType<UIDocument>();

            yield return Films();
            yield return SpriteProof.Run(document.rootVisualElement, app.Data.Clubs[3].Kits[0], name => Shot(name, 0f));
            yield return OptionScreens();

            app.Show(new ClubSelectView(app));
            yield return Shot("transition", 0.12f);
            yield return Shot("clubs-empty");
            app.Choice.Home = app.Data.Clubs[3].Id;
            app.Choice.Away = app.Data.Clubs[4].Id;
            app.Choice.UserSide = 0;
            app.Choice.Seed = 2;
            app.Show(new ClubSelectView(app));
            yield return Shot("clubs-walking", 0.5f);
            yield return Shot("clubs-picked");

            yield return Press("next");
            yield return Shot("tunnel", 1f);
            yield return Shot("pre-match", 3f);
            yield return Press("start");
            yield return Shot("kick-off");
            yield return Shot("play", 3f);

            ((MatchScreen)app.Current).PreviewGoal();
            yield return Shot("goal-banner", 0.9f);
            yield return Shot("play-after-goal", 3f);
            ((MatchScreen)app.Current).PreviewGoal(true);
            yield return Shot("goal-conceded", 0.9f);
            yield return new WaitForSecondsRealtime(3f);

            yield return Press("camera");
            yield return Shot("whole-pitch");
            yield return Press("tab-bench");
            yield return Shot("bench");
            yield return Press("tab-stats");
            yield return Shot("stats");
            yield return Press("tab-feed");
            yield return Press("pause");
            yield return Shot("paused");
            yield return Press("pause");
            yield return Press("speed-4");

            yield return WaitFor("resume", HalfTimeout);
            yield return Shot("half-time-entering", 0.1f);
            yield return Shot("half-time");
            yield return PressFirst("talk");
            yield return Shot("half-time-answer", 0.5f);
            yield return Press("resume");
            yield return Shot("second-half", 6f);
            yield return Press("skip");
            yield return WaitFor("rematch", StepTimeout);
            yield return Shot("full-time-entering", 0.25f);
            yield return Shot("full-time", 2f);

            yield return ReducedMotion();

            Debug.Log($"ScreenTour: {shots} pictures, {problems} problems");
            Application.Quit(problems > 0 ? 1 : 0);
        }

        // The order is fixed: vinheta, abertura and only then the title screen.
        private IEnumerator Films()
        {
            if (!(app.Current is IntroView))
                Debug.LogError("ScreenTour: the game did not start with the opening films");
            foreach (string name in new[] { "vinheta", "abertura" })
            {
                for (float t = 0f; t < StepTimeout && app.Current is IntroView waiting && !(waiting.Film == name && waiting.Playing); t += Time.unscaledDeltaTime)
                    yield return null;
                if (!(app.Current is IntroView intro) || intro.Film != name || !intro.Playing)
                {
                    Debug.LogError("ScreenTour: film not playing: " + name);
                    break;
                }
                yield return Shot("boot-" + name, 2f);
                intro.SkipFilm();
                yield return null;
            }
            yield return Shot("boot-dissolve", 0.3f);
            yield return WaitForView<HomeView>();
            yield return Shot("home", 2f);
        }

        private IEnumerator OptionScreens()
        {
            yield return Press("settings");
            yield return WaitForView<SettingsView>();
            var view = (SettingsView)app.Current;
            for (int i = 0; i < SettingsView.Tabs.Length; i++)
            {
                view.ShowTab(i);
                view.FirstFocus.Focus();
                yield return Shot("settings-" + SettingsView.Tabs[i].ToLowerInvariant());
            }
            view.ShowTab(0);
            view.AskToKeep();
            yield return Shot("settings-keep");
            yield return Press("box-yes");
            yield return Press("back");
            yield return WaitForView<HomeView>();
        }

        private IEnumerator ReducedMotion()
        {
            bool before = Settings.ReducedMotion;
            Settings.ReducedMotion = true;
            app.ApplyMotionSetting();
            app.Show(new HomeView(app));
            yield return Shot("reduced-motion-home", 0.3f);
            app.Show(new ClubSelectView(app));
            yield return Shot("reduced-motion-clubs", 0.3f);
            Settings.ReducedMotion = before;
            app.ApplyMotionSetting();
            PlayerPrefs.Save();
        }

        private IEnumerator WaitForView<T>() where T : ScreenView
        {
            for (float t = 0f; t < StepTimeout && !(app.Current is T); t += Time.unscaledDeltaTime)
                yield return null;
            if (!(app.Current is T))
                Debug.LogError("ScreenTour: screen not shown: " + typeof(T).Name);
            yield return null;
        }

        // screens waiting under the current one are still in the tree, hidden
        private Button Visible(string name)
        {
            Button found = null;
            document.rootVisualElement.Query<Button>(name).ForEach(button =>
            {
                if (found == null && button.worldBound.width > 0f)
                    found = button;
            });
            return found;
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
            Submit(Visible(name));
            yield return null;
        }

        private IEnumerator PressFirst(string className)
        {
            Button button = document.rootVisualElement.Q<Button>(null, className);
            if (button == null)
                Debug.LogError("ScreenTour: no button of class " + className);
            Submit(button);
            yield return null;
        }

        private static void Submit(Button button)
        {
            if (button == null)
                return;
            using (NavigationSubmitEvent submit = NavigationSubmitEvent.GetPooled())
            {
                submit.target = button;
                button.SendEvent(submit);
            }
        }

        private IEnumerator Shot(string name, float wait = Settled)
        {
            yield return new WaitForSecondsRealtime(wait);
            shots++;
            ScreenCapture.CaptureScreenshot(Path.Combine(folder, $"{shots:00}-{name}.png"));
            // the picture is taken at the end of this frame and written after it
            yield return new WaitForSecondsRealtime(0.4f);
        }
    }
}
#endif
