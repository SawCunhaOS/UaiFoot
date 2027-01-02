using System.Collections.Generic;
using System.IO;
using UaiFoot.Game;
using UnityEditor;
using UnityEditor.Build;
using UnityEditor.SceneManagement;
using UnityEngine;
using UnityEngine.Rendering;
using UnityEngine.UIElements;

namespace UaiFoot.EditorTools
{
    /// <summary>Creates what the editor has to create, the first time the project is opened.</summary>
    [InitializeOnLoad]
    public static class ProjectSetup
    {
        public const string ScenePath = "Assets/UaiFoot/Scenes/Main.unity";
        private const string PanelPath = "Assets/UaiFoot/Resources/" + App.PanelResource + ".asset";
        // icon-<size>.png, written by art/ui/appicon.py
        private const string IconFolder = "Assets/UaiFoot/Resources/UI16/icon/";
        private static readonly int[] IconSizes = { 16, 24, 32, 48, 64, 128, 256, 512, 1024 };

        static ProjectSetup() => EditorApplication.delayCall += () =>
        {
            if (EditorApplication.isPlayingOrWillChangePlaymode)
                return;
            if (!File.Exists(ScenePath) || !File.Exists(PanelPath))
                Apply();
            // the icon may be drawn after the scene exists
            else if (PlayerSettings.GetIcons(NamedBuildTarget.Unknown, IconKind.Any) is var icons
                && (icons.Length == 0 || icons[0] == null) && ApplyIcon())
                AssetDatabase.SaveAssets();
        };

        [MenuItem("UaiFoot/Setup Project")]
        public static void ApplyFromMenu()
        {
            ImportSprites();
            ApplySettings();
            Apply();
        }

        // art imported before SpriteImportRules was compiled gets its settings now
        private static void ImportSprites()
        {
            const ImportAssetOptions again = ImportAssetOptions.ImportRecursive | ImportAssetOptions.ForceUpdate;
            AssetDatabase.ImportAsset("Assets/UaiFoot/Resources/Sprites", again);
            AssetDatabase.ImportAsset("Assets/UaiFoot/Resources/UI16", again);
        }

        public static void Apply()
        {
            CreatePanel();
            if (!File.Exists(ScenePath))
            {
                ImportSprites();
                if (!CreateScene())
                    return;
                ApplySettings();
            }
            if (EditorBuildSettings.scenes.Length != 1 || EditorBuildSettings.scenes[0].path != ScenePath)
                EditorBuildSettings.scenes = new[] { new EditorBuildSettingsScene(ScenePath, true) };
            ApplyIcon();
            AssetDatabase.SaveAssets();
        }

        /// <summary>The app icon of the builds; false while the art is not there.</summary>
        public static bool ApplyIcon()
        {
            var drawn = new List<(int Size, Texture2D Art)>();
            foreach (int size in IconSizes)
            {
                var art = AssetDatabase.LoadAssetAtPath<Texture2D>(IconFolder + "icon-" + size + ".png");
                if (art != null)
                    drawn.Add((size, art));
            }
            if (drawn.Count == 0)
                return false;
            // the default of every platform without its own
            PlayerSettings.SetIcons(NamedBuildTarget.Unknown, new[] { drawn[drawn.Count - 1].Art }, IconKind.Any);

            int[] wanted = PlayerSettings.GetIconSizes(NamedBuildTarget.Standalone, IconKind.Application);
            var chosen = new Texture2D[wanted.Length];
            for (int i = 0; i < wanted.Length; i++)
            {
                // the drawing of that size, or else the next one up
                int at = drawn.FindIndex(icon => icon.Size >= wanted[i]);
                chosen[i] = drawn[at < 0 ? drawn.Count - 1 : at].Art;
            }
            PlayerSettings.SetIcons(NamedBuildTarget.Standalone, chosen, IconKind.Application);
            return true;
        }

        private static void CreatePanel()
        {
            if (File.Exists(PanelPath))
                return;
            var panel = ScriptableObject.CreateInstance<PanelSettings>();
            App.Configure(panel);
            if (panel.themeStyleSheet == null)
            {
                // theme not imported yet: try again on the next reload
                Object.DestroyImmediate(panel);
                return;
            }
            AssetDatabase.CreateAsset(panel, PanelPath);
        }

        private static bool CreateScene()
        {
            if (!EditorSceneManager.SaveCurrentModifiedScenesIfUserWantsTo())
                return false;
            var scene = EditorSceneManager.NewScene(NewSceneSetup.EmptyScene, NewSceneMode.Single);
            var camera = new GameObject("Main Camera") { tag = "MainCamera" }.AddComponent<Camera>();
            camera.orthographic = true;
            camera.clearFlags = CameraClearFlags.SolidColor;
            camera.backgroundColor = new Color32(22, 44, 32, 255);
            camera.transform.position = new Vector3(0f, 0f, -10f);
            camera.gameObject.AddComponent<AudioListener>();
            Directory.CreateDirectory(Path.GetDirectoryName(ScenePath));
            return EditorSceneManager.SaveScene(scene, ScenePath);
        }

        // UI Toolkit reads the mouse through the old Input Manager when the Input System package is absent.
        // There is no public API for this setting.
        private static void UseInputManager()
        {
            var settings = new SerializedObject(Unsupported.GetSerializedAssetInterfaceSingleton("PlayerSettings"));
            SerializedProperty handler = settings.FindProperty("activeInputHandler");
            if (handler == null || handler.intValue == 0)
                return;
            handler.intValue = 0;
            settings.ApplyModifiedPropertiesWithoutUndo();
            Debug.Log("UaiFoot: entrada trocada para o Input Manager. Reinicie o editor para valer.");
        }

        private static void ApplySettings()
        {
            PlayerSettings.productName = "UaiFoot";
            PlayerSettings.companyName = "SawCunhaOS";
            // pixel art and UI colours come out exactly as authored
            PlayerSettings.colorSpace = ColorSpace.Gamma;
            PlayerSettings.runInBackground = true;
            PlayerSettings.defaultScreenWidth = 1280;
            PlayerSettings.defaultScreenHeight = 720;
            PlayerSettings.fullScreenMode = FullScreenMode.FullScreenWindow;
            PlayerSettings.resizableWindow = true;
            PlayerSettings.defaultWebScreenWidth = 1280;
            PlayerSettings.defaultWebScreenHeight = 720;
            PlayerSettings.WebGL.threadsSupport = false;
            // GitHub Pages cannot send the Content-Encoding header
            PlayerSettings.WebGL.compressionFormat = WebGLCompressionFormat.Gzip;
            PlayerSettings.WebGL.decompressionFallback = true;
            // with WebGPU in the list the build suspends through JSPI, and a raw touch stops the player (SuspendError)
            PlayerSettings.SetUseDefaultGraphicsAPIs(BuildTarget.WebGL, false);
            PlayerSettings.SetGraphicsAPIs(BuildTarget.WebGL, new[] { GraphicsDeviceType.OpenGLES3 });
            UseInputManager();
        }
    }
}
