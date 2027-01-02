using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;
using Random = System.Random;

namespace UaiFoot.Game
{
    /// <summary>
    /// Title screen: the last frame of the opening film (docs/design/story/storyboards/abertura.md),
    /// with the menu on the grass and the squad of one club warming up on both sides of it.
    /// </summary>
    public sealed class HomeView : ScreenView
    {
        private const int SquadPerSide = 4, SquadScale = 2 * Art.Pixel;
        // the frame is 480x270 art px; positions inside it come from the storyboard's table
        private const float FrameWidth = 1920f, FrameHeight = 1080f;
        private const float CrowdTop = 112f * Art.Pixel, PitchTop = 168f * Art.Pixel;
        private const float LogoLeft = 40f * Art.Pixel, LogoTop = 14f * Art.Pixel;
        // on a panel shorter than the frame the sky gives way, never the logo
        private const float MinTop = -40f;
        private const float MenuLeft = 304f, TightHeight = 952f;

        private readonly Button play, first;
        private readonly ActorStage stage = new ActorStage();
        private readonly Random random = new Random();
        private readonly List<SpriteActor> squad = new List<SpriteActor>();
        private readonly List<VisualElement> spots = new List<VisualElement>();
        private readonly float[] changeAt = new float[SquadPerSide * 2];
        private readonly Strip logoShine;
        private readonly Image crowd;
        private readonly Texture2D crowdPaint;
        private readonly Shine shine;
        private readonly VisualElement logo, menu, sky, pitch;
        private readonly bool fromFilm;
        private Vector3 laidOut;
        private int crowdFrame = -1;

        public override VisualElement FirstFocus => first;

        /// <param name="fromFilm">The films end on the logo: it is already in place.</param>
        public HomeView(App app, bool fromFilm = false) : base(app, "Home")
        {
            this.fromFilm = fromFilm;
            play = Bind("play", () => app.Show(new ClubSelectView(app)));
            first = Bind("new-career", () => app.Show(new CareerStartView(app)));
            Button resume = Get<Button>("continue");
            int slot = app.NewestSave(out SaveSummary save);
            resume.EnableInClassList("hidden", slot < 0);
            if (slot >= 0)
            {
                Dress(resume, save);
                first = Bind("continue", () =>
                {
                    if (!app.Continue(slot))
                        app.Show(new CareerStartView(app));
                });
            }
            first.AddToClassList("btn-primary");
            Bind("settings", () => app.Push(new SettingsView(app)));
            Bind("intro", () => app.Push(new IntroView(app, false, true)));
            Bind("credits", () => app.Push(new CreditsView(app)));
            Button quit = Bind("quit", Application.Quit);
            quit.EnableInClassList("hidden", Application.platform == RuntimePlatform.WebGLPlayer);
            shine = new Shine(first);
            menu = Get<VisualElement>("menu");

            Club club = app.Data.Clubs[random.Next(app.Data.Clubs.Count)];
            VisualElement scene = Get<VisualElement>("scene");
            sky = Ui.Element("home-sky", Art.Tiled("sky"));
            scene.Add(sky);

            var stands = Resources.Load<Texture2D>("Sprites/stands");
            if (stands != null && stands.isReadable)
            {
                // the stand's reds become the orange of the film
                crowdPaint = KitPainter.Ramp(stands, KitPainter.Hex("#f28c28"), KitPainter.Hex("#d9661c"), KitPainter.Hex("#9c3d17"));
                crowd = new Image { image = crowdPaint, scaleMode = ScaleMode.StretchToFill, pickingMode = PickingMode.Ignore };
                crowd.AddToClassList("home-crowd");
                Art.Crop(crowd, new Rect(0, 0, crowdPaint.width, crowdPaint.height / 2));
                scene.Add(crowd);
            }
            // the mown stripes of the film's last frame, 40 art px each
            pitch = Ui.Bands("home-pitch", "#46963f", "#3e8a3c", 40 * Art.Pixel);
            VisualElement turf = Art.Tiled("grass-band");
            turf.AddToClassList("home-turf");
            pitch.Add(turf);
            scene.Add(pitch);
            AddSquad(scene, club);

            logo = Get<VisualElement>("logo");
            logo.Add(Art.Picture("logo", SquadScale));
            logoShine = new Strip("logo-shine", SquadScale);
            logoShine.AddToClassList("home-logo-shine");
            logo.Add(logoShine);
        }

        private void Dress(Button resume, SaveSummary save)
        {
            if (save.ClubId >= 0)
                resume.Add(Ui.Crest(app.Content.Base.GetClub(save.ClubId), 2));
            string where = save.ClubId < 0 ? "Sem clube" : CareerUi.DivisionName(app.Content, save.Level);
            var words = Ui.Element("continue-words",
                Ui.Text("Continuar carreira", "j t36 continue-title"),
                Ui.Text(where + " · " + CareerUi.Date(save.Date), "semi continue-line"));
            words.pickingMode = PickingMode.Ignore;
            resume.Add(words);
        }

        private void AddSquad(VisualElement scene, Club club)
        {
            IReadOnlyList<Starter> starters = club.DefaultLineup.Starters;
            Kit kit = club.Kits[0];
            int count = Math.Min(SquadPerSide * 2, starters.Count);
            for (int i = 0; i < count; i++)
            {
                Player player = app.Data.GetPlayer(starters[i].PlayerId);
                var spot = Ui.Element("home-spot");
                spot.pickingMode = PickingMode.Ignore;
                KitColors colors = starters[i].Row < 0
                    ? ActorStage.KeeperColors(0, kit, club.Kits[club.Kits.Count - 1], player.Id)
                    : ActorStage.Colors(kit, player.Id);
                squad.Add(stage.Add(spot, colors, SquadScale));
                spot.Add(Ui.Text(player.ShirtNumber + " " + LastName(player.Name), "home-name one-line semi"));
                spots.Add(spot);
                scene.Add(spot);
                changeAt[i] = (float)random.NextDouble() * 2f;
            }
        }

        private static string LastName(string name) => name.Substring(name.LastIndexOf(' ') + 1);

        private void LayOut(float width, float height, float menuHeight)
        {
            var size = new Vector3(width, height, menuHeight);
            if (size == laidOut)
                return;
            laidOut = size;
            float x = Motion.Snap((width - FrameWidth) / 2f);
            float y = Motion.Snap(Mathf.Max(MinTop, (height - FrameHeight) / 2f));

            sky.style.top = y;
            if (crowd != null)
            {
                crowd.style.left = Mathf.Min(x, 0f);
                crowd.style.top = y + CrowdTop;
            }
            // the stripes keep the film's phase and still reach both edges of a wider panel
            float period = 80f * Art.Pixel;
            pitch.style.left = x - Mathf.Ceil(Mathf.Max(0f, x) / period) * period;
            pitch.style.right = Mathf.Min(0f, x);
            pitch.style.top = y + PitchTop;

            logo.style.left = x + LogoLeft;
            logo.style.top = y + LogoTop;
            bool tight = height < TightHeight;
            menu.EnableInClassList("tight", tight);
            float top = y + PitchTop + (tight ? 4f : 8f);
            // on a panel shorter still, the menu climbs onto the stands rather than being cut
            if (menuHeight > 0f)
                top = Mathf.Min(top, height - menuHeight - 4f);
            menu.style.top = top;

            // four on each side of the menu
            float side = width / 2f - MenuLeft;
            for (int i = 0; i < spots.Count; i++)
            {
                bool left = i < SquadPerSide;
                float at = (i % SquadPerSide + 0.5f) * side / SquadPerSide;
                spots[i].style.left = Motion.Snap(left ? at : width - side + at);
            }
        }

        public override void Enter()
        {
            if (!fromFilm)
                Fx.Slide(Motion, logo, 0f, -480f, 0.35f);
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

            float width = Root.resolvedStyle.width, height = Root.resolvedStyle.height;
            float menuHeight = menu.layout.height;
            if (!float.IsNaN(width) && !float.IsNaN(height) && !float.IsNaN(menuHeight))
                LayOut(width, height, menuHeight);
            int frame = still ? 0 : (int)(time * 2.2f) % 2;
            if (crowd != null && frame != crowdFrame)
            {
                crowdFrame = frame;
                Art.Crop(crowd, new Rect(0, frame * crowdPaint.height / 2, crowdPaint.width, crowdPaint.height / 2));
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
            if (crowdPaint != null)
                UnityEngine.Object.Destroy(crowdPaint);
        }
    }
}
