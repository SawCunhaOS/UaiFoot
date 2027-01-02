using System.IO;
using UaiFoot.Game;
using UnityEditor;
using UnityEditor.SceneManagement;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.EditorTools
{
    /// <summary>Creates what the editor has to create, the first time the project is opened.</summary>
    [InitializeOnLoad]
    public static class ProjectSetup
    {
        public const string ScenePath = "Assets/UaiFoot/Scenes/Main.unity";
        private const string PanelPath = "Assets/UaiFoot/Resources/" + App.PanelResource + ".asset";

        static ProjectSetup() => EditorApplication.delayCall += () =>
        {
            if (!EditorApplication.isPlayingOrWillChangePlaymode && (!File.Exists(ScenePath) || !File.Exists(PanelPath)))
                Apply();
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
            AssetDatabase.SaveAssets();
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
            UseInputManager();
        }
    }
}
