using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The first match of one of the house (E06-05): two seconds, with the mother in the stands.</summary>
    public static class DebutBanner
    {
        private const long Stay = 2000;

        public static void Show(App app, VisualElement root, int playerId)
        {
            Career career = app.Career;
            Player player = app.Data.GetPlayer(playerId);
            Club club = app.Data.GetClub(career.State.ClubId);

            var stage = new ActorStage();
            var face = Ui.Element("debut-face");
            stage.Add(face, ActorStage.Colors(club.Kits[0], playerId), 2 * Art.Pixel).Play("celebrate");
            SeasonStrip mother = SeasonArt.Picture("club/mother", Art.Pixel);
            var banner = Ui.Element("panel debut-banner",
                face,
                Ui.Element("debut-words",
                    Ui.Text("Estreia de " + player.Name, "j t48 one-line"),
                    Ui.Text(career.Age(playerId) + " anos · da casa", "bold t24")),
                mother ?? (VisualElement)new VisualElement());
            banner.name = "debut-banner";
            banner.styleSheets.Add(Resources.Load<StyleSheet>("UI/TrialStyle"));
            banner.pickingMode = PickingMode.Ignore;
            root.Add(banner);
            PixelType.ApplyAll(banner);
            app.Play("torcida");

            IVisualElementScheduledItem loop = banner.schedule.Execute(() =>
            {
                float time = app.Still ? 0f : Time.unscaledTime;
                stage.Tick(time, app.Still);
                mother?.Loop(time);
            }).Every(60);
            banner.RegisterCallback<DetachFromPanelEvent>(_ =>
            {
                loop.Pause();
                stage.Dispose();
            });
            banner.schedule.Execute(banner.RemoveFromHierarchy).StartingIn(Stay);
        }
    }
}
