using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>What the player picked for the next friendly.</summary>
    public sealed class MatchChoice
    {
        public int Home = -1, Away = -1;
        public int UserSide;
        public bool Knockout;
        public ulong Seed = NewSeed();

        /// <summary>The career's match of the day; null in a friendly.</summary>
        public FriendlyMatch CareerMatch;

        public bool Ready => Home >= 0 && Away >= 0;

        public static ulong NewSeed() => unchecked((ulong)DateTime.Now.Ticks);
    }

    /// <summary>Owns the UI panel, the clock of the animations, the sounds and the screen on display.</summary>
    public sealed class App : MonoBehaviour
    {
        /// <summary>The screen tour drives the game: films always, and the window as the command line set it.</summary>
        public static bool Touring;
        /// <summary>The tour turns the tips on only to photograph one.</summary>
        public bool TipsInTour;

        private readonly Dictionary<string, AudioClip> clips = new Dictionary<string, AudioClip>();
        private readonly Motion transition = new Motion();
        private AudioSource audioSource, music, crowd;
        private PanelSettings panel;
        private VisualElement root, host;
        private Curtain curtain;
        private FocusRing ring;
        private TipsLayer tips;
        private Action pending;
        private ScreenView arriving;
        // screens waiting under the current one, with what had the focus
        private readonly Stack<(ScreenView View, Focusable Focus)> under = new Stack<(ScreenView, Focusable)>();
        private RenderTexture veilFrame;
        private VisualElement veil;
        private bool fullScreen;
        private int spaceFrame = -1, swallowFrame = -1;
        // Esc held down repeats: only the first press counts
        private bool escapeHeld;
        private float crowdSwell;
        private Vector2Int size;

        /// <summary>The career's own copy while one is open, the untouched data otherwise.</summary>
        public FriendlyData Data => Career?.Data ?? Content?.Base ?? friendly;
        /// <summary>Null when the season data could not be read: only the friendly works then.</summary>
        public SeasonContent Content { get; private set; }
        public Career Career { get; private set; }
        public int Slot { get; private set; }
        /// <summary>The screen tour saves in a temporary folder.</summary>
        public SaveStore Saves
        {
            get => saves ?? (saves = SaveStore.Default);
            set => saves = value;
        }
        /// <summary>When the last save was tried, and whether it failed.</summary>
        public float SavedAt { get; private set; } = float.NegativeInfinity;
        public bool SaveFailed { get; private set; }
        /// <summary>The screen tour plays the same career every time.</summary>
        public ulong? CareerSeed;
        /// <summary>The slot "Continuar" opens.</summary>
        public static int LastSlot => Mathf.Clamp(PlayerPrefs.GetInt("lastSlot", 1), 1, SaveStore.Slots);

        private readonly Queue<Clipping> papers = new Queue<Clipping>();
        private FriendlyData friendly;
        private SaveStore saves;
        public MatchChoice Choice { get; } = new MatchChoice();
        /// <summary>Tweens of the screen on display; cleared when it leaves.</summary>
        public Motion Motion { get; } = new Motion();
        public ScreenView Current { get; private set; }
        public bool Still => Motion.Reduced;
        /// <summary>The curtain is between two screens.</summary>
        public bool Changing => transition.Busy;
        /// <summary>A match speed just chosen in the settings, for the match that is waiting under them.</summary>
        public int? PickedSpeed;

        /// <summary>The last exception, for the report the player writes.</summary>
        public string LastError { get; private set; }
        // an exception is waiting for its window, or the window is up
        private bool broke, brokenShown;
        private bool tabWarned, smallWarned;
        private (string Version, Action Go)? update;
        // the page is asked once a second, and each version is offered once
        private string offered;
        private float pageCheck;
        private int seasonCounted;

        private void OnLog(string message, string stack, LogType type)
        {
            if (type != LogType.Exception)
                return;
            LastError = message + "\n" + stack;
            // one broken screen may throw every frame: counted once
            if (!Touring && !brokenShown && !broke)
                TestLog.Count(TestCount.Errors);
            // the tour counts errors by itself and must see the screen that broke
            if (!Touring && !brokenShown)
                broke = true;
        }

        // the window takes the place of the screen that broke, which may not even leave cleanly
        private void ShowBroken()
        {
            broke = false;
            brokenShown = true;
            Drop();
            Motion.Clear();
            try
            {
                Current?.Dispose();
                DisposeUnder();
            }
            catch (Exception e)
            {
                Debug.LogWarning("UaiFoot: the broken screen did not close: " + e.Message);
                under.Clear();
            }
            Current = null;
            host.Clear();
            Arrive(ErrorView.Unexpected(this, Career != null));
        }

        /// <summary>Out of the window of E08-06: back to what was last saved, or to the title screen.</summary>
        public void Recover(bool home)
        {
            brokenShown = false;
            Choice.CareerMatch = null;
            papers.Clear();
            if (!home && Continue(Slot))
                return;
            Career = null;
            Show(new HomeView(this));
        }

        /// <summary>The hook of E08-08: the window shows at the title screen. Nothing calls it yet.</summary>
        /// <param name="go">What "Atualizar agora" does; the browser's reload when null.</param>
        public void OfferUpdate(string version, Action go = null) => update = (version, go ?? Support.Reload);

        // the notices that wait for the title screen
        private void Notices()
        {
            if (Touring || pending != null || !(Current is HomeView))
                return;
            if (Display.IsWeb && Time.unscaledTime >= pageCheck)
            {
                pageCheck = Time.unscaledTime + 1f;
                string version = Support.UpdateReady;
                if (version.Length > 0 && version != offered)
                {
                    offered = version;
                    OfferUpdate(version, () =>
                    {
                        Pop();
                        Support.ApplyUpdate();
                    });
                }
                if (Support.ApplyFailed)
                {
                    Push(ErrorView.UpdateFailed(this));
                    return;
                }
            }
            if (!tabWarned && Support.StorageRefused)
            {
                tabWarned = true;
                Push(ErrorView.PrivateTab(this));
            }
            else if (!smallWarned && UiScale.For(Screen.width, Screen.height) < SmallestReadable)
            {
                smallWarned = true;
                Push(ErrorView.SmallScreen(this));
            }
            else if (update is (string version, Action go))
            {
                update = null;
                Push(ErrorView.NewVersion(this, version, go));
            }
        }

        private const float SmallestReadable = 0.5f;

        private void Awake()
        {
            Application.logMessageReceived += OnLog;
            if (!Touring)
            {
                TestLog.Count(TestCount.Opens);
                if (!Support.Online)
                    TestLog.Count(TestCount.OfflineOpens);
            }
            Support.ProbeStorage();
            // before anything is drawn, the films included
            if (!Touring)
                Display.Apply();
            fullScreen = Screen.fullScreen;
            SetUpCamera();
            audioSource = AddSource(false);
            music = AddSource(true);
            crowd = AddSource(true);
            music.clip = Resources.Load<AudioClip>("UI/Music/title");
            crowd.clip = Resources.Load<AudioClip>("UI/Sfx/torcida");
            ApplyVolumes();
            SetUpPanel();
            ApplyMotionSetting();

            var people = Resources.Load<TextAsset>("Sprites/people");
            if (people != null)
                KitPainter.UsePeople(people.text);
            SeasonArt.Wear = CareerColors;
        }

        // the club of the spell still being told (a sacked coach says goodbye in its colours) and the coach's looks
        private KitColors CareerColors()
        {
            int clubId = Career?.Spell?.ClubId ?? Career?.State.ClubId ?? -1;
            Club club = clubId < 0 ? null : Data.GetClub(clubId);
            KitColors colors = club == null ? KitPainter.Team("#f28c28", "#f5f5f5", "#f28c28")
                : KitPainter.Team(club.Kits[0].Shirt, club.Kits[0].Shorts, club.Kits[0].Socks);
            if (Career != null && SeasonArt.Find("portrait/coach-" + CoachFace.Of(Career.State) + "-neutral") is SeasonArt.Info face)
            {
                colors.Skin = face.Skin;
                colors.Hair = face.Hair;
            }
            return colors;
        }

        private void LoadData()
        {
            var json = Resources.Load<TextAsset>("Data/friendly");
            if (json == null)
            {
                Debug.LogError("UaiFoot: Resources/Data/friendly.json is missing.");
                return;
            }
            TextAsset season = Resources.Load<TextAsset>("Data/season"),
                events = Resources.Load<TextAsset>("Data/events"),
                tuning = Resources.Load<TextAsset>("Data/season-tuning"),
                tactics = Resources.Load<TextAsset>("Data/tactics"),
                market = Resources.Load<TextAsset>("Data/market"),
                cups = Resources.Load<TextAsset>("Data/cups"),
                club = Resources.Load<TextAsset>("Data/club");
            if (season != null && events != null && tuning != null)
            {
                try
                {
                    Content = SeasonContent.Parse(json.text, season.text, events.text, tuning.text, tactics?.text, market?.text, cups?.text, club?.text, Resources.Load<TextAsset>("Data/continental")?.text, Resources.Load<TextAsset>("Data/career")?.text);
                }
                catch (Exception e)
                {
                    Debug.LogError("UaiFoot: the season data could not be read: " + e.Message);
                }
            }
            else
            {
                Debug.LogError("UaiFoot: season.json, events.json or season-tuning.json is missing.");
            }
            if (Content == null)
            {
                friendly = FriendlyData.Parse(json.text);
                if (tactics != null)
                    friendly.UsePlan(tactics.text);
            }
        }

        // the parties already seen in this run: a party is not saved, and a loaded career does not repeat it
        private readonly HashSet<(int Year, Cup Cup)> celebrated = new HashSet<(int, Cup)>();

        private readonly HashSet<int> trialShown = new HashSet<int>();

        public void OpenCareer(Career career, int slot)
        {
            trialShown.Clear();
            papers.Clear();
            celebrated.Clear();
            foreach (CupState cup in career.Cups)
            {
                if (cup.ChampionId == career.State.ClubId)
                    celebrated.Add((career.State.Year, cup.Cup));
            }
            Career = career;
            Slot = slot;
            PlayerPrefs.SetInt("lastSlot", slot);
            ShowCareer();
        }

        /// <summary>A career that has just been started: written to its slot at once.</summary>
        public void StartCareer(Career career, int slot)
        {
            if (!Touring)
                TestLog.Mark(TestMark.CareerStart);
            Career = career;
            Slot = slot;
            SaveCareer();
            OpenCareer(career, slot);
        }

        /// <summary>Opens the career of a slot; false when it cannot be read.</summary>
        public bool Continue(int slot)
        {
            if (Content == null)
                return false;
            try
            {
                if (Saves.Load(slot, out CareerState state, out _) != LoadError.None)
                    return false;
                OpenCareer(Career.Resume(Content, state), slot);
                return true;
            }
            catch (Exception e)
            {
                Debug.LogError("UaiFoot: the career could not be opened: " + e.Message);
                return false;
            }
        }

        /// <summary>The slot "Continuar" would open, with what it shows; -1 when there is none.</summary>
        public int NewestSave(out SaveSummary summary)
        {
            summary = null;
            if (Content == null)
                return -1;
            try
            {
                // a closed book is not continued
                return Saves.Newest(LastSlot, out summary);
            }
            catch (Exception e)
            {
                Debug.LogWarning("UaiFoot: the saves could not be read: " + e.Message);
            }
            return -1;
        }

        /// <summary>
        /// Home, or what the career is waiting for: the paper of the day, the end of the season, the farewell, a new job or
        /// the arrival at a club.
        /// </summary>
        public void ShowCareer()
        {
            // an ended career is only looked at
            if (Career.State.Phase == CareerPhase.Retired)
            {
                Show(new GalleryView(this, Career, LeaveCareer));
                return;
            }
            // the arrival and the sacking show their own pages
            foreach (Clipping page in Career.TakePages())
            {
                if (page.Kind != PageKind.Presentation && page.Kind != PageKind.Sacked && Wanted(page))
                    papers.Enqueue(page);
            }
            if (papers.Count > 0)
            {
                Show(new NewspaperView(this, Career, papers.Dequeue(), ShowCareer));
                return;
            }
            CareerState state = Career.State;
            // a cup won: its party, once, before anything the end of the year has to say
            foreach (CupState cup in Career.Cups)
            {
                if (cup.ChampionId >= 0 && cup.ChampionId == state.ClubId && celebrated.Add((state.Year, cup.Cup)))
                {
                    Show(new CeremonyView(this, cup.Cup, ShowCareer));
                    return;
                }
            }
            if (state.Phase == CareerPhase.SeasonOver)
                Show(new SeasonEndView(this));
            else if (state.FarewellDue)
                Show(new FarewellView(this));
            else if (state.Phase == CareerPhase.Unemployed)
                Show(new OffersView(this));
            else if (state.PresentationDue)
                Show(new PresentationView(this));
            else if (DrawToSee() is Fixture drawn)
                Show(new DrawView(this, drawn, ShowCareer));
            // the trial is shown by itself once; the board's talk brings it back through the club
            else if (Career.Trial.Count > 0 && trialShown.Add(state.Year))
                Show(new TrialView(this, ShowCareer));
            else
                Show(new CareerHomeView(this));
        }

        // the national and the continental cups are drawn on stage: the state's bracket comes ready
        private Fixture DrawToSee()
        {
            if (!Career.State.DrawDue)
                return null;
            Fixture tie = CupUi.Drawn(Career);
            if (tie == null)
                Career.SeeDraw();
            return tie;
        }

        /// <summary>The front page if the settings want it, and then what comes next.</summary>
        public void ShowPaper(Clipping page, Action then)
        {
            if (Wanted(page))
                Show(new NewspaperView(this, Career, page, then));
            else
                then();
        }

        private static bool Wanted(Clipping page) =>
            Settings.Newspaper == 0 || (Settings.Newspaper == 1 && UaiFoot.Core.Career.IsImportant(page));

        /// <summary>Saves and goes to the title screen.</summary>
        public void LeaveCareer()
        {
            if (Career == null || SaveCareer())
                QuitCareer();
            else
                Push(ErrorView.NoSpace(this, SaveCareer, QuitCareer));
        }

        private void QuitCareer()
        {
            Choice.CareerMatch = null;
            Career = null;
            papers.Clear();
            Show(new HomeView(this));
        }

        public bool SaveCareer()
        {
            if (Career == null)
                return false;
            bool saved;
            try
            {
                saved = Saves.Save(Slot, Career);
            }
            catch (Exception e)
            {
                Debug.LogError("UaiFoot: saving failed: " + e.Message);
                saved = false;
            }
            SaveFailed = !saved;
            SavedAt = Time.unscaledTime;
            if (!Touring)
            {
                if (!saved)
                    TestLog.Count(TestCount.SaveFailures);
                // the inbox saves only after an answer
                else if (Current is InboxView)
                    TestLog.Mark(TestMark.FirstDecision);
            }
            if (saved)
            {
                PlayerPrefs.SetInt("lastSlot", Slot);
                // once per installation, and only with something to keep: Firefox asks the person
                if (Display.IsWeb && PlayerPrefs.GetInt("keepAsked") == 0)
                {
                    PlayerPrefs.SetInt("keepAsked", 1);
                    Support.KeepStorage();
                }
            }
            return saved;
        }

        private void Start()
        {
            // on the panel root, so keys arrive even when nothing has focus
            VisualElement top = root.panel.visualTree;
            // the dropdown list opens outside the document: it needs the sheet too
            var style = Resources.Load<StyleSheet>("UI/UaiFoot");
            if (style != null)
                top.styleSheets.Add(style);
            else
                Debug.LogError("UaiFoot: Resources/UI/UaiFoot.uss is missing.");
            top.RegisterCallback<KeyDownEvent>(OnKey, TrickleDown.TrickleDown);
            top.RegisterCallback<KeyUpEvent>(e =>
            {
                if (e.keyCode == KeyCode.Escape)
                    escapeHeld = false;
            }, TrickleDown.TrickleDown);
            top.RegisterCallback<PointerDownEvent>(OnPointer, TrickleDown.TrickleDown);
            // space is also "submit": on screens that use it, it must not press the focused button too
            top.RegisterCallback<NavigationSubmitEvent>(e =>
            {
                if (spaceFrame == Time.frameCount || swallowFrame == Time.frameCount)
                    e.StopPropagation();
            }, TrickleDown.TrickleDown);

            if (Touring)
            {
                LoadData();
                FirstScreen();
            }
            else
            {
                Show(new LoadingView(this, new Action[] { LoadData }, FirstScreen));
            }
        }

        // nothing of Home exists until the films are over
        private void FirstScreen()
        {
            if (Data == null)
                host.Add(new Label("Não foi possível carregar os clubes (Data/friendly.json)."));
            else if (Touring || Settings.ShowIntro)
                Show(new IntroView(this, Display.IsWeb, false));
            else
                Show(new HomeView(this));
        }

        private AudioSource AddSource(bool loop)
        {
            var source = gameObject.AddComponent<AudioSource>();
            source.playOnAwake = false;
            source.loop = loop;
            return source;
        }

        public void ApplyVolumes()
        {
            music.volume = Settings.Volume(Settings.Music);
            // the loop leaves headroom for the swell of shots and goals
            crowd.volume = Settings.Volume(Settings.Crowd) * (CrowdBed + (1f - CrowdBed) * crowdSwell);
        }

        private const float CrowdBed = 0.55f, CrowdSettle = 3.5f;

        /// <summary>The crowd rises (0..1) and settles back over a few seconds.</summary>
        public void CrowdSwell(float amount)
        {
            crowdSwell = Mathf.Max(crowdSwell, amount);
            ApplyVolumes();
        }

        // Music in the menus, the crowd in the match, silence under the films.
        private void Soundscape()
        {
            Loop(music, Current != null && !Current.InMatch && !(Current is IntroView) && !(Current is LoadingView));
            Loop(crowd, Current != null && Current.InMatch);
        }

        private static void Loop(AudioSource source, bool wanted)
        {
            if (source.clip == null || source.isPlaying == wanted)
                return;
            if (wanted)
                source.Play();
            else
                source.Stop();
        }

        // Clears the screen behind the panel; the match adds its own camera for the pitch.
        private static void SetUpCamera()
        {
            Camera camera = Camera.main;
            if (camera == null)
            {
                camera = new GameObject("Main Camera").AddComponent<Camera>();
                camera.tag = "MainCamera";
            }
            DontDestroyOnLoad(camera.gameObject);
            camera.orthographic = true;
            camera.depth = -10f;
            camera.cullingMask = 0;
            camera.clearFlags = CameraClearFlags.SolidColor;
            camera.backgroundColor = new Color32(12, 31, 41, 255);
            if (FindAnyObjectByType<AudioListener>() == null)
                camera.gameObject.AddComponent<AudioListener>();
        }

        public const string PanelResource = "UI/UaiFootPanel";

        /// <summary>Shared with the editor, which saves the same settings as an asset.</summary>
        public static void Configure(PanelSettings panel)
        {
            var theme = Resources.Load<ThemeStyleSheet>("UI/UaiFootTheme");
            if (theme == null)
                Debug.LogError("UaiFoot: Resources/UI/UaiFootTheme.tss is missing.");
            panel.themeStyleSheet = theme;
            // the scale follows UiScale, set while running
            panel.scaleMode = PanelScaleMode.ConstantPixelSize;
            panel.scale = 1f;
        }

        private void SetUpPanel()
        {
            // The asset made by ProjectSetup keeps the UI shaders and text data in player builds.
            // A copy: the scale changes while running and must not be written back to the asset.
            var asset = Resources.Load<PanelSettings>(PanelResource);
            panel = asset != null ? Instantiate(asset) : ScriptableObject.CreateInstance<PanelSettings>();
            Configure(panel);
            Rescale();

            var ui = new GameObject("UI");
            ui.transform.SetParent(transform, false);
            // the document builds its root when enabled, so the panel is assigned first
            ui.SetActive(false);
            var document = ui.AddComponent<UIDocument>();
            document.panelSettings = panel;
            ui.SetActive(true);

            root = document.rootVisualElement;
            root.AddToClassList("root");
            // a phone: nothing under 24 panel px (UaiFoot.uss)
            root.EnableInClassList("small", Ui.Touch);
            host = Ui.Element("host");
            host.pickingMode = PickingMode.Ignore;
            root.Add(host);
            tips = new TipsLayer(this);
            root.Add(tips);
            ring = new FocusRing();
            root.Add(ring);
            TouchKeyboard.Watch(root);
            curtain = new Curtain();
            root.Add(curtain);
        }

        private void Rescale()
        {
            size = new Vector2Int(Screen.width, Screen.height);
            Fit();
        }

        // a phone shrinks the panel where the screen allows it: everything on it grows
        private void Fit()
        {
            int height = Ui.Touch && Current != null ? Current.PhoneHeight : UiScale.MinHeight;
            float scale = UiScale.For(size.x, size.y, height);
            root?.EnableInClassList("phone-scale", scale > UiScale.For(size.x, size.y));
            if (panel.scale == scale && PixelType.Scale == scale)
                return;
            panel.scale = PixelType.Scale = scale;
            root?.schedule.Execute(() => PixelType.ApplyAll(root));
        }

        public void ApplyMotionSetting()
        {
            Motion.Reduced = transition.Reduced = Settings.ReducedMotion;
        }

        /// <summary>Changes the screen behind the curtain. With reduced motion it is a plain cut.</summary>
        public void Show(ScreenView next) => Change(() => Mount(next), next);

        /// <summary>Puts a screen over the current one, which waits, as it is, for <see cref="Pop"/>.</summary>
        public void Push(ScreenView over) => Change(() => Cover(over), over);

        public void Pop() => Change(Uncover, null);

        /// <summary>Takes the screen on top away and puts another in its place, in one change.</summary>
        public void PopThen(ScreenView over) => Change(() =>
        {
            Uncover();
            Cover(over);
        }, over);

        private void Change(Action swap, ScreenView view)
        {
            if (Current == null || transition.Reduced)
            {
                Drop();
                swap();
                return;
            }
            if (pending != null)
            {
                // still covering: the last request wins
                arriving?.Dispose();
                pending = swap;
                arriving = view;
                return;
            }
            transition.Clear();
            ClearVeil();
            pending = swap;
            arriving = view;
            transition.Tween(0.35f, t =>
            {
                curtain.Show(t);
                if (t >= 0.5f && pending != null)
                {
                    Action now = pending;
                    pending = null;
                    arriving = null;
                    now();
                }
            });
        }

        private void Drop()
        {
            transition.Clear();
            ClearVeil();
            curtain.Show(1f);
            arriving?.Dispose();
            arriving = null;
            pending = null;
        }

        private void Mount(ScreenView next)
        {
            Motion.Clear();
            Current?.Dispose();
            DisposeUnder();
            host.Clear();
            Arrive(next);
        }

        private void Cover(ScreenView over)
        {
            Focusable focused = root.focusController?.focusedElement;
            Current.Skip();
            Motion.Clear();
            under.Push((Current, focused));
            Current.Root.style.display = DisplayStyle.None;
            Arrive(over);
        }

        private void Uncover()
        {
            if (under.Count == 0)
                return;
            Motion.Clear();
            Current.Dispose();
            Current.Root.RemoveFromHierarchy();
            (ScreenView view, Focusable back) = under.Pop();
            Current = view;
            Current.Root.style.display = DisplayStyle.Flex;
            Fit();
            Current.Resume();
            Soundscape();
            Current.Root.schedule.Execute(() => (back ?? Current.FirstFocus)?.Focus());
        }

        private void DisposeUnder()
        {
            while (under.Count > 0)
                under.Pop().View.Dispose();
        }

        private void Arrive(ScreenView next)
        {
            Current = next;
            host.Add(next.Root);
            Fit();
            Note(next);
            next.Enter();
            Soundscape();
            next.Root.schedule.Execute(() => next.FirstFocus?.Focus());
        }

        // the test's numbers (docs/technical/web.md): they stay on the device
        private void Note(ScreenView next)
        {
            if (Touring)
                return;
            TestLog.Seen(next.GetType().Name);
            if (next is HomeView)
                TestLog.Mark(TestMark.Menu);
            else if (next is MatchScreen || next is QuickMatchView)
                TestLog.Mark(TestMark.FirstMatchStart);
            else if (next is FullTimeView)
            {
                TestLog.Mark(TestMark.FirstMatchEnd);
                TestLog.Count(TestCount.Matches);
            }
            else if (next is SeasonEndView && Career != null && seasonCounted != Career.State.Year)
            {
                seasonCounted = Career.State.Year;
                TestLog.Mark(TestMark.SeasonEnd);
                TestLog.Count(TestCount.Seasons);
            }
        }

        /// <summary>The end of the films: Home appears under their last picture, which dissolves.</summary>
        /// <param name="frame">Handed over: released when it has faded.</param>
        public void EndIntro(RenderTexture frame)
        {
            Drop();
            Mount(new HomeView(this, frame != null));
            if (frame == null)
                return;
            veilFrame = frame;
            veil = new Image { image = frame, scaleMode = ScaleMode.ScaleToFit };
            veil.AddToClassList("veil");
            root.Add(veil);
            transition.Tween(0.9f, t => { if (veil != null) veil.style.opacity = 1f - Motion.Quantize(t, 8); }, 0f, ClearVeil);
        }

        private void ClearVeil()
        {
            veil?.RemoveFromHierarchy();
            veil = null;
            if (veilFrame != null)
            {
                veilFrame.Release();
                Destroy(veilFrame);
                veilFrame = null;
            }
        }

        private void Update()
        {
            if (size.x != Screen.width || size.y != Screen.height)
            {
                Rescale();
                root.schedule.Execute(() => PixelType.ApplyAll(root));
            }
            else
                Fit();
            // Alt+Enter is the player's: the option follows it
            if (fullScreen != Screen.fullScreen)
            {
                fullScreen = Screen.fullScreen;
                if (!Display.IsWeb && !Touring)
                    Settings.Fullscreen = fullScreen;
                Current?.Resume();
            }
            float dt = Time.unscaledDeltaTime;
            if (!Touring)
                TestLog.Play(Mathf.Min(dt, 0.1f));
            if (crowdSwell > 0f)
            {
                crowdSwell = Mathf.Max(0f, crowdSwell - dt / CrowdSettle);
                ApplyVolumes();
            }
            // a hitch (window drag, first frame) must not swallow a whole animation
            transition.Tick(Mathf.Min(dt, 0.1f));
            Motion.Tick(Mathf.Min(dt, 0.1f));
            if (broke)
                ShowBroken();
            Notices();
            // the screen that is leaving stands still
            if (pending == null)
                Current?.Update(dt);
            if (!Touring || TipsInTour)
                tips.Tick(dt);
        }

        // after the animations have moved things
        private void LateUpdate() => ring.Follow(root, root.focusController?.focusedElement);

        // the key-up of a key released outside the window never arrives
        private void OnApplicationFocus(bool focused)
        {
            if (!focused)
                escapeHeld = false;
        }

        // While the curtain is up, a key or a click only finishes it: nothing unseen gets pressed.
        private bool FinishTransition()
        {
            if (!transition.Busy)
                return false;
            transition.Finish();
            swallowFrame = Time.frameCount;
            return true;
        }

        // A press on a button must never be spent on the animation alone: what is moving ends and the button acts on
        // the press, since it may not be under the finger any more when the press is let go.
        private void OnPointer(PointerDownEvent e)
        {
            if (transition.Busy)
            {
                // before the swap the finger is on a screen that is leaving
                bool arrived = pending == null;
                Button under = arrived ? ButtonUnder(e.position) : null;
                FinishTransition();
                e.StopImmediatePropagation();
                if (under != null)
                {
                    swallowFrame = -1;
                    Current?.Skip();
                    Press(under);
                }
                return;
            }
            Button button = Motion.Busy ? Pressable(e.target as VisualElement) : null;
            Current?.Skip();
            if (button != null)
            {
                e.StopImmediatePropagation();
                Press(button);
            }
        }

        // the first thing under the point that is not the curtain
        private Button ButtonUnder(Vector2 point)
        {
            var picked = new List<VisualElement>();
            root.panel.PickAll(point, picked);
            foreach (VisualElement element in picked)
            {
                if (element != curtain && !curtain.Contains(element))
                    return Pressable(element);
            }
            return null;
        }

        private static Button Pressable(VisualElement element)
        {
            while (element != null && !(element is Button))
                element = element.parent;
            return element != null && element.enabledInHierarchy ? (Button)element : null;
        }

        private static void Press(Button button)
        {
            using (NavigationSubmitEvent submit = NavigationSubmitEvent.GetPooled())
            {
                submit.target = button;
                button.SendEvent(submit);
            }
        }

        private void OnKey(KeyDownEvent e)
        {
            if (Current == null || e.keyCode == KeyCode.None)
                return;
            if (e.keyCode == KeyCode.Escape)
            {
                if (escapeHeld)
                {
                    e.StopPropagation();
                    return;
                }
                escapeHeld = true;
                // an open list takes the key and closes itself
                if (root.panel.visualTree.Q(null, "unity-base-dropdown") != null)
                    return;
            }
            // Alt+Enter toggles the window: it must not press the focused button too
            if (e.altKey && (e.keyCode == KeyCode.Return || e.keyCode == KeyCode.KeypadEnter))
            {
                swallowFrame = Time.frameCount;
                e.StopPropagation();
                return;
            }
            if (FinishTransition())
            {
                e.StopPropagation();
                return;
            }
            bool cutscene = Current.Cutscene;
            Current.Skip();
            if (cutscene)
            {
                swallowFrame = Time.frameCount;
                e.StopPropagation();
                return;
            }
            if (!Current.Key(e.keyCode))
                return;
            if (e.keyCode == KeyCode.Space)
                spaceFrame = Time.frameCount;
            e.StopPropagation();
        }

        public void Play(string sound)
        {
            if (!clips.TryGetValue(sound, out AudioClip clip))
            {
                clips[sound] = clip = Resources.Load<AudioClip>("UI/Sfx/" + sound);
                if (clip == null)
                    Debug.LogError("UaiFoot: missing sound Resources/UI/Sfx/" + sound);
            }
            if (clip != null)
                audioSource.PlayOneShot(clip, Settings.Volume(Settings.Effects));
        }

        private void OnDestroy()
        {
            Application.logMessageReceived -= OnLog;
            arriving?.Dispose();
            DisposeUnder();
            Current?.Dispose();
            ClearVeil();
        }
    }
}
