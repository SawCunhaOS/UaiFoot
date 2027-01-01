using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    public sealed class HomeView : ScreenView
    {
        private readonly Button play;

        public override VisualElement FirstFocus => play;

        public HomeView(App app) : base(app, "Home")
        {
            play = Bind("play", () => app.Show(new ClubSelectView(app)));
            Button quit = Bind("quit", Application.Quit);
            quit.EnableInClassList("hidden", Application.platform == RuntimePlatform.WebGLPlayer);
            Get<Label>("foot").text =
                $"{app.Data.Clubs.Count} clubes. Na partida: espaço pausa, 1, 2 e 3 mudam a velocidade, Esc volta.";
        }
    }
}
