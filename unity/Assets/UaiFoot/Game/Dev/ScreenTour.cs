#if UNITY_STANDALONE && !UNITY_EDITOR
using System;
using System.Collections;
using System.Collections.Generic;
using System.IO;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// Plays one friendly and a season of the career by itself, pressing the real buttons, and saves pictures.
    /// Only runs with "-tour FOLDER" on the command line, so a build can be checked where nobody can play it.
    /// "-tour-part friendly" or "career" plays only that half, so that each run stays short.
    /// Exits with 1 if any error was logged or a screen did not show up.
    /// </summary>
    public sealed partial class ScreenTour : MonoBehaviour
    {
        private const float StepTimeout = 20f, HalfTimeout = 240f;
        // layout and fonts settle over a few frames, and the arrival animations end
        private const float Settled = 1.2f;

        // this many buttons missing in a row: the tour is lost, and waiting for the rest only burns time
        private const int MaxMisses = 3;
        private const int CareerFirstShot = 100, MinKeyPixels = 8;

        private string folder, part = "all";
        private int misses;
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
            Ui.Forced = Array.IndexOf(args, "-tour-touch") >= 0;
            var host = new GameObject("ScreenTour");
            DontDestroyOnLoad(host);
            var tour = host.AddComponent<ScreenTour>();
            tour.folder = args[at + 1];
            int half = Array.IndexOf(args, "-tour-part");
            if (half >= 0 && half + 1 < args.Length)
                tour.part = args[half + 1];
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
            // before the title screen exists: it looks at the saves
            UseTemporarySaves();
            if (part != "career")
                yield return FriendlyTour();
            if (part != "friendly")
            {
                // pictures of the two halves share a folder: the numbers must not meet
                if (part == "career")
                    shots = CareerFirstShot;
                yield return CareerTour();
            }

            Debug.Log($"ScreenTour ({part}): {shots} pictures, {problems} problems");
            Application.Quit(problems > 0 ? 1 : 0);
        }

        private IEnumerator FriendlyTour()
        {
            yield return Films();
            yield return SpriteProof.Run(document.rootVisualElement, app.Data.Clubs[3].Kits[0], name => Shot(name, 0f));
            yield return OptionScreens();
            yield return SupportScreens();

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
            // long enough for the word and the balloon to have arrived
            yield return Shot("goal-banner", 1.8f);
            yield return Shot("play-after-goal", 3f);
            ((MatchScreen)app.Current).PreviewGoal(true);
            yield return Shot("goal-conceded", 1.8f);
            yield return new WaitForSecondsRealtime(3f);

            yield return Press("camera");
            yield return Shot("whole-pitch");
            yield return Press("tab-bench");
            yield return Shot("bench");
            yield return Press("tab-stats");
            yield return Shot("stats");
            yield return Press("tab-way");
            yield return Shot("friendly-approach");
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

            yield return LongNamesAndBoxes();
            yield return PenaltyKicks();
            yield return Shootout();
            yield return ReducedMotion();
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

        // loading, credits and the error boxes
        private IEnumerator SupportScreens()
        {
            app.Show(new LoadingView(app, new Action[0], () => app.Show(new HomeView(app))));
            yield return Shot("loading", 0.5f);
            yield return Arrive<HomeView>();
            yield return Press("credits");
            yield return Arrive<CreditsView>();
            yield return Shot("credits", 4f);
            app.Pop();
            yield return Arrive<HomeView>();
            foreach ((string name, ErrorView view) in new[]
                { ("error-no-space", ErrorView.NoSpace(app, () => false, () => { })), ("error-film", ErrorView.FilmMissing(app)) })
            {
                app.Push(view);
                yield return Arrive<ErrorView>();
                yield return Shot(name);
                app.Pop();
                yield return Arrive<HomeView>();
            }
            yield return SaveAndReportWindows();
        }

        // E08-04 to E08-08, each opened by hand: nothing here breaks, picks a file or looks for a version
        private IEnumerator SaveAndReportWindows()
        {
            app.Push(new ReportView(app));
            yield return Arrive<ReportView>();
            yield return Shot("report");
            app.Pop();
            yield return Arrive<HomeView>();
            app.Show(new TransferView(app, () => app.Show(new HomeView(app))));
            yield return Arrive<TransferView>();
            yield return Shot("transfer");
            if (!Display.IsWeb)
            {
                yield return Press("import-1");
                yield return Shot("transfer-files");
                yield return Press("files-back");
            }
            ((TransferView)app.Current).Take(1, new byte[] { 1, 2, 3 });
            yield return Shot("transfer-refused");
            yield return Press("transfer-back");
            yield return Arrive<HomeView>();
            foreach ((string name, ErrorView view) in new[]
            {
                ("error-unexpected", ErrorView.Unexpected(app, true)), ("notice-private-tab", ErrorView.PrivateTab(app)),
                ("notice-small-screen", ErrorView.SmallScreen(app)), ("notice-update", ErrorView.NewVersion(app, "1.1", () => { })),
            })
            {
                app.Push(view);
                yield return Arrive<ErrorView>();
                yield return Shot(name);
                app.Pop();
                yield return Arrive<HomeView>();
            }
        }

        // A light club with the longest name there is: dark letters, two-line plates, and every box.
        private IEnumerator LongNamesAndBoxes()
        {
            var longest = new List<Club>(app.Data.Clubs);
            longest.Sort((a, b) => b.Name.Length != a.Name.Length ? b.Name.Length - a.Name.Length : a.Id - b.Id);
            Club light = longest.Find(c => Ui.On(Ui.Color(c.PrimaryColor)) == Ui.Ink) ?? longest[0];
            app.Choice.Home = light.Id;
            app.Choice.Away = longest.Find(c => c.Id != light.Id).Id;
            app.Choice.UserSide = 0;
            app.Choice.Knockout = false;
            app.Choice.Seed = 2;
            app.Show(new ClubSelectView(app));
            yield return Shot("long-names-clubs");
            app.Show(new PreMatchView(app));
            yield return Shot("long-names-tunnel", 1f);
            yield return Shot("long-names-pre-match", 3f);
            yield return Press("start");
            yield return Shot("long-names-match", 2f);

            var match = (MatchScreen)app.Current;
            match.PreviewGoal();
            yield return Shot("goal-light-club", 1.8f);
            yield return new WaitForSecondsRealtime(2f);
            match.PreviewSubstitution();
            yield return Shot("substitution", 0.8f);
            yield return new WaitForSecondsRealtime(2f);
            match.PreviewRedCard();
            yield return Shot("red-card", 1.2f);

            yield return Press("pause");
            yield return Press("settings");
            yield return WaitForView<SettingsView>();
            yield return Shot("settings-from-pause");
            yield return Press("back");
            yield return WaitForView<MatchScreen>();
            match.Key(KeyCode.Escape);
            yield return Shot("abandon");
            yield return Press("abandon-no");
        }

        // The kick seen from behind, posed at its moments, one for each way it can end.
        private IEnumerator PenaltyKicks()
        {
            app.Choice.Home = app.Data.Clubs[3].Id;
            app.Choice.Away = app.Data.Clubs[4].Id;
            app.Choice.UserSide = 0;
            app.Choice.Knockout = false;
            app.Choice.Seed = 2;
            app.Show(new MatchScreen(app, new FriendlyMatch(app.Data, app.Choice.Home, app.Choice.Away, 2, 0)));
            yield return WaitForView<MatchScreen>();
            yield return new WaitForSecondsRealtime(Settled);
            var match = (MatchScreen)app.Current;

            PenaltyScene scene = match.PreviewPenalty(PenaltyResult.Goal);
            scene.Freeze(scene.Times.Whistle + 0.3f);
            yield return Shot("penalty-whistle", 0.2f);
            scene.Freeze((scene.Times.RunUp + scene.Times.Strike) / 2f);
            yield return Shot("penalty-run-up", 0.2f);
            scene.Freeze(scene.Times.Launch);
            yield return Shot("penalty-strike", 0.2f);
            scene.Freeze(scene.Times.Impact + 0.1f);
            yield return Shot("penalty-impact", 0.2f);
            scene.Freeze(scene.Times.Word + 1f);
            yield return Shot("penalty-goal", 0.2f);
            foreach (PenaltyResult result in new[]
                { PenaltyResult.Saved, PenaltyResult.Post, PenaltyResult.Bar, PenaltyResult.Wide, PenaltyResult.Over })
            {
                match.ClosePreview();
                scene = match.PreviewPenalty(result);
                scene.Freeze(scene.Times.Word + 0.2f);
                yield return Shot("penalty-" + result.ToString().ToLowerInvariant(), 0.2f);
            }
            match.ClosePreview();
        }

        // A knockout tie that the engine takes to penalties: the order, the board and the winners.
        private IEnumerator Shootout()
        {
            int home = app.Data.Clubs[3].Id, away = app.Data.Clubs[4].Id;
            ulong seed = 0;
            for (ulong candidate = 1; candidate <= 2000 && seed == 0; candidate++)
            {
                var trial = new FriendlyMatch(app.Data, home, away, candidate, 0, true);
                while (!trial.Finished)
                    trial.Step();
                if (trial.ShootoutScore != null)
                    seed = candidate;
            }
            if (seed == 0)
            {
                Debug.LogError("ScreenTour: no seed goes to penalties");
                yield break;
            }
            app.Choice.Home = home;
            app.Choice.Away = away;
            app.Choice.UserSide = 0;
            app.Choice.Knockout = true;
            app.Choice.Seed = seed;
            var engine = new FriendlyMatch(app.Data, home, away, seed, 0, true);
            while (!engine.Finished && engine.Phase != MatchPhase.PenaltyShootout)
                engine.Step();
            app.Show(new MatchScreen(app, engine));
            yield return WaitForView<MatchScreen>();
            yield return WaitFor("shootout-start", StepTimeout);
            // not before: the screen of the last step is still the current one until the new one is mounted
            var match = (MatchScreen)app.Current;
            yield return Shot("shootout-order");
            yield return Press("shootout-start");
            for (float t = 0f; t < StepTimeout && match.Penalty == null; t += Time.unscaledDeltaTime)
                yield return null;
            if (match.Penalty == null)
            {
                Debug.LogError("ScreenTour: the shootout did not open the penalty scene");
                yield break;
            }
            yield return Shot("shootout-kick", 3f);
            // a key twice for each kick, until the middle of the series
            for (int i = 0; i < 200 && match.Penalty?.Call != null && match.Penalty.Call.Kick < 6; i++)
            {
                match.Skip();
                yield return new WaitForSecondsRealtime(0.1f);
            }
            if (match.Penalty?.Call != null)
            {
                match.Penalty.Freeze(match.Penalty.Times.Word + 0.5f);
                yield return Shot("shootout-board", 0.2f);
            }
            for (int i = 0; i < 600 && match.Penalty != null && !match.Penalty.WinnerShowing; i++)
            {
                match.Skip();
                yield return new WaitForSecondsRealtime(0.1f);
            }
            yield return Shot("shootout-winner", 2.5f);
            yield return WaitFor("rematch", StepTimeout);
            yield return Shot("full-time-shootout", 2f);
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
            if (Visible(name) != null)
            {
                misses = 0;
                yield break;
            }
            Debug.LogError("ScreenTour: button not on screen: " + name);
            if (++misses >= MaxMisses)
            {
                Debug.LogError("ScreenTour: lost, giving up");
                Application.Quit(1);
                // Quit waits for the end of the frame: nothing else of the tour may run
                StopAllCoroutines();
                yield return new WaitForSecondsRealtime(StepTimeout);
            }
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

        // a key colour on screen is a drawing nobody painted
        private static void CheckKeyColours(string name)
        {
            Texture2D seen = ScreenCapture.CaptureScreenshotAsTexture();
            var found = new Dictionary<int, int>();
            foreach (Color32 c in seen.GetPixels32())
            {
                if (!KitPainter.IsKey(c))
                    continue;
                int key = (c.r << 16) | (c.g << 8) | c.b;
                found.TryGetValue(key, out int count);
                found[key] = count + 1;
            }
            Destroy(seen);
            foreach (KeyValuePair<int, int> pixel in found)
            {
                // less than one art pixel is a blend that happened to land there
                if (pixel.Value >= MinKeyPixels)
                    Debug.LogError($"ScreenTour: unpainted key colour #{pixel.Key:x6} on {name}: {pixel.Value} pixels");
            }
        }

        private IEnumerator Shot(string name, float wait = Settled)
        {
            yield return new WaitForSecondsRealtime(wait);
            shots++;
            ScreenCapture.CaptureScreenshot(Path.Combine(folder, $"{shots:00}-{name}.png"));
            // the films are compressed video: any colour may turn up in them
            if (!name.StartsWith("boot-", StringComparison.Ordinal))
            {
                yield return new WaitForEndOfFrame();
                CheckKeyColours(name);
            }
            // the picture is taken at the end of this frame and written after it
            yield return new WaitForSecondsRealtime(0.4f);
        }
    }
}
#endif
