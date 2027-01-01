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

        public bool Ready => Home >= 0 && Away >= 0;

        public static ulong NewSeed() => unchecked((ulong)DateTime.Now.Ticks);
    }

    /// <summary>Owns the UI panel, the sounds and the screen on display.</summary>
    public sealed class App : MonoBehaviour
    {
        private readonly Dictionary<string, AudioClip> clips = new Dictionary<string, AudioClip>();
        private AudioSource audioSource;
        private PanelSettings panel;
        private VisualElement root;
        private ScreenView current;
        private int spaceFrame = -1;

        public FriendlyData Data { get; private set; }
        public MatchChoice Choice { get; } = new MatchChoice();

        private void Awake()
        {
            SetUpCamera();
            audioSource = gameObject.AddComponent<AudioSource>();
            audioSource.playOnAwake = false;
            SetUpPanel();

            var json = Resources.Load<TextAsset>("Data/friendly");
            if (json == null)
                Debug.LogError("UaiFoot: Resources/Data/friendly.json is missing.");
            else
                Data = FriendlyData.Parse(json.text);
        }

        private void Start()
        {
            // on the panel root, so keys arrive even when nothing has focus
            VisualElement top = root.panel.visualTree;
            top.RegisterCallback<KeyDownEvent>(OnKey, TrickleDown.TrickleDown);
            // space is also "submit": on screens that use it, it must not press the focused button too
            top.RegisterCallback<NavigationSubmitEvent>(e =>
            {
                if (spaceFrame == Time.frameCount)
                    e.StopPropagation();
            }, TrickleDown.TrickleDown);

            if (Data == null)
                root.Add(new Label("Não foi possível carregar os clubes (Data/friendly.json)."));
            else
                Show(new HomeView(this));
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
            camera.backgroundColor = new Color32(22, 44, 32, 255);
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
            panel.scaleMode = PanelScaleMode.ScaleWithScreenSize;
            panel.referenceResolution = new Vector2Int(1920, 1080);
            panel.screenMatchMode = PanelScreenMatchMode.MatchWidthOrHeight;
            panel.match = 0.5f;
        }

        private void SetUpPanel()
        {
            // The asset made by ProjectSetup keeps the UI shaders and text data in player builds.
            panel = Resources.Load<PanelSettings>(PanelResource);
            if (panel == null)
            {
                panel = ScriptableObject.CreateInstance<PanelSettings>();
                Configure(panel);
            }

            var host = new GameObject("UI");
            host.transform.SetParent(transform, false);
            // the document builds its root when enabled, so the panel is assigned first
            host.SetActive(false);
            var document = host.AddComponent<UIDocument>();
            document.panelSettings = panel;
            host.SetActive(true);

            root = document.rootVisualElement;
            root.AddToClassList("root");
            var style = Resources.Load<StyleSheet>("UI/UaiFoot");
            if (style != null)
                root.styleSheets.Add(style);
        }

        public void Show(ScreenView next)
        {
            current?.Dispose();
            current = next;
            root.Clear();
            root.Add(next.Root);
            next.Root.schedule.Execute(() => next.FirstFocus?.Focus());
        }

        private void Update() => current?.Update(Time.unscaledDeltaTime);

        private void OnKey(KeyDownEvent e)
        {
            if (current == null || e.keyCode == KeyCode.None)
                return;
            if (!current.Key(e.keyCode))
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
                audioSource.PlayOneShot(clip);
        }

        private void OnDestroy()
        {
            current?.Dispose();
        }
    }
}
