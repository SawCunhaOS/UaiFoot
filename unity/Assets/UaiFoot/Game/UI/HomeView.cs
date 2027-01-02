using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;
using Random = System.Random;

namespace UaiFoot.Game
{
    /// <summary>Title screen: a stadium with the squad of one club warming up.</summary>
    public sealed class HomeView : ScreenView
    {
        private const int SquadSize = 9;

        private readonly Button play;
        private readonly ActorStage stage = new ActorStage();
        private readonly Random random = new Random();
        private readonly List<SpriteActor> squad = new List<SpriteActor>();
        private readonly float[] changeAt = new float[SquadSize];
        private readonly Image[] clouds = new Image[3];
        private readonly Strip logoShine;
        private readonly Image crowd;
        private readonly KitPainter crowdPainter;
        private readonly Shine shine;
        private readonly VisualElement logo, menu;
        private readonly bool fromFilm;

        public override VisualElement FirstFocus => play;

        /// <param name="fromFilm">The films end on the logo: it is already in place.</param>
        public HomeView(App app, bool fromFilm = false) : base(app, "Home")
        {
            this.fromFilm = fromFilm;
            play = Bind("play", () => app.Show(new ClubSelectView(app)));
            Bind("settings", () => app.Push(new SettingsView(app)));
            Bind("intro", () => app.Push(new IntroView(app, false, true)));
            Button quit = Bind("quit", Application.Quit);
            quit.EnableInClassList("hidden", Application.platform == RuntimePlatform.WebGLPlayer);
            Get<Label>("foot").text =
                $"{app.Data.Clubs.Count} clubes. Na partida: espaço pausa, 1, 2 e 3 mudam a velocidade, Esc volta.";
            shine = new Shine(play);
            menu = Get<VisualElement>("menu");

            Club club = app.Data.Clubs[random.Next(app.Data.Clubs.Count)];
            VisualElement scene = Get<VisualElement>("scene");
            scene.Add(Ui.Element("home-sky", Art.Tiled("sky")));
            for (int i = 0; i < clouds.Length; i++)
            {
                clouds[i] = Art.Picture(i % 2 == 0 ? "cloud-1" : "cloud-2");
                clouds[i].style.position = UnityEngine.UIElements.Position.Absolute;
                clouds[i].style.top = 40 + i * 76;
                scene.Add(clouds[i]);
            }
            for (int i = 0; i < 2; i++)
            {
                Image tower = Art.Picture("lights");
                tower.AddToClassList(i == 0 ? "home-lights-left" : "home-lights-right");
                scene.Add(tower);
            }

            var stands = Resources.Load<Texture2D>("Sprites/stands");
            if (stands != null && stands.isReadable)
            {
                Kit kit = club.Kits[0];
                KitColors colors = KitPainter.Team(kit.Shirt, kit.Shorts, kit.Socks);
                KitPainter.Looks(3, ref colors);
                crowdPainter = new KitPainter(stands);
                crowd = new Image { image = crowdPainter.Paint(colors), scaleMode = ScaleMode.StretchToFill };
                crowd.AddToClassList("home-crowd");
                scene.Add(crowd);
            }
            VisualElement turf = Art.Tiled("grass-band");
            turf.AddToClassList("home-turf");
            // the mown stripes of the film's last frame
            VisualElement pitch = Ui.Bands("home-pitch", "#46963f", "#3e8a3c", 160);
            pitch.Add(turf);
            scene.Add(pitch);
            AddSquad(scene, club);

            logo = Get<VisualElement>("logo");
            logo.Add(Art.Picture("logo"));
            logoShine = new Strip("logo-shine");
            logoShine.AddToClassList("home-logo-shine");
            logo.Add(logoShine);
        }

        private void AddSquad(VisualElement scene, Club club)
        {
            IReadOnlyList<Starter> starters = club.DefaultLineup.Starters;
            Kit kit = club.Kits[0];
            int count = Math.Min(SquadSize, starters.Count);
            for (int i = 0; i < count; i++)
            {
                Player player = app.Data.GetPlayer(starters[i].PlayerId);
                var spot = Ui.Element("home-spot");
                spot.style.left = Length.Percent(100f * (i + 0.5f) / count);
                spot.pickingMode = PickingMode.Ignore;
                KitColors colors = starters[i].Row < 0
                    ? ActorStage.KeeperColors(0, kit, club.Kits[club.Kits.Count - 1], player.Id)
                    : ActorStage.Colors(kit, player.Id);
                squad.Add(stage.Add(spot, colors));
                spot.Add(Ui.Text(player.ShirtNumber + " " + LastName(player.Name), "home-name one-line semi"));
                scene.Add(spot);
                changeAt[i] = (float)random.NextDouble() * 2f;
            }
        }

        private static string LastName(string name) => name.Substring(name.LastIndexOf(' ') + 1);

        public override void Enter()
        {
            if (!fromFilm)
                Fx.Slide(Motion, logo, 0f, -320f, 0.35f);
            // after the dissolve
            Fx.Enter(Motion, menu, 2, fromFilm ? 0.6f : 0.2f);
        }

        public override void Update(float dt)
        {
            float time = Motion.Time;
            bool still = app.Still;
            for (int i = 0; i < squad.Count; i++)
            {
                if (still)
                {
                    squad[i].Play("breathe");
                }
                else if (time >= changeAt[i])
                {
                    int roll = random.Next(10);
                    squad[i].Play(roll < 4 ? "breathe" : roll < 6 ? "juggle" : roll < 8 ? "talk" : roll < 9 ? "jump" : "celebrate");
                    changeAt[i] = time + 2f + (float)random.NextDouble() * 3f;
                }
            }
            stage.Tick(time, still);

            float width = Root.resolvedStyle.width;
            if (!float.IsNaN(width))
            {
                for (int i = 0; i < clouds.Length; i++)
                {
                    float travel = width + 200f;
                    float x = (width * (0.2f + 0.3f * i) + (still ? 0f : time * (10f + 6f * i))) % travel - 200f;
                    clouds[i].style.left = Motion.Snap(x);
                }
            }
            if (crowd != null)
            {
                int frame = still ? 0 : (int)(time * 2.2f) % 2;
                crowd.sourceRect = new Rect(0, frame * 56, 960, 56);
            }
            // one sweep every six seconds
            float sweep = time % 6f - 1.5f;
            bool sweeping = !still && sweep >= 0f && sweep < logoShine.Count / logoShine.Fps;
            logoShine.style.visibility = sweeping ? Visibility.Visible : Visibility.Hidden;
            if (sweeping)
                logoShine.Frame((int)(sweep * logoShine.Fps));
            shine.Update(time, still);
        }

        public override void Dispose()
        {
            stage.Dispose();
            crowdPainter?.Dispose();
        }
    }
}
