using UnityEngine;

namespace UaiFoot.Game
{
    /// <summary>Starts the game in any scene: the scene only needs to exist.</summary>
    public static class GameBootstrap
    {
        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.AfterSceneLoad)]
        private static void Boot()
        {
            var root = new GameObject("UaiFoot");
            Object.DontDestroyOnLoad(root);
            root.AddComponent<App>();
        }
    }
}
