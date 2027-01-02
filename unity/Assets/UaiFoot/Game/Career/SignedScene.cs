using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The new man at the gate with his suitcase (E04-05): two seconds, and any button ends it.</summary>
    public static class SignedScene
    {
        private const float Walk = 2f;

        public static void Show(App app, VisualElement root, int playerId)
        {
            Career career = app.Career;
            VisualElement box = MarketUi.Window(root, "signed", null, out System.Action close);
            var cover = new CoverStage("market/gate", 0.5f, 1f);
            ArtStage stage = cover.Stage;
            box.Add(cover);

            Club club = app.Data.GetClub(career.State.ClubId);
            SeasonStrip man = null;
            Texture2D art = SeasonArt.Texture("market/arrival",
                ActorStage.Colors(club.Kits[0], career.LookOf(playerId)));
            Vector2Int from = stage.Point("walkFrom", 36, 214), to = stage.Point("walkTo", 210, 214);
            if (art != null)
            {
                SeasonArt.Info info = SeasonArt.Find("market/arrival");
                man = new SeasonStrip(art, info, stage.Scale);
                Vector2Int pivot = info.Pivot ?? new Vector2Int(info.Width / 2, info.Height);
                stage.Put(man, from.x - pivot.x, from.y - pivot.y);
            }
            // Zé waits with the shirt
            SeasonStrip kitMan = SeasonArt.Picture("portrait/ze-happy", stage.Scale)
                ?? SeasonArt.Picture("portrait/ze-neutral", stage.Scale);
            if (kitMan != null)
                stage.Put(kitMan, to.x + 56, to.y - 48);

            Button done = CareerUi.Button(app, "Continuar", close, "btn-primary", "signed-close");
            box.Add(Ui.Element("signed-plate",
                Ui.Text(career.NameOf(playerId) + " chegou!", "badge j t48"),
                Ui.Text(TableLines.Say(TableLines.Signed, playerId + career.State.Date), "badge semi t24"),
                done));
            done.schedule.Execute(() => done.Focus());

            if (man == null || app.Still)
            {
                if (man != null)
                    man.style.left = man.style.left.value.value + (to.x - from.x) * stage.Scale;
                return;
            }
            float start = man.style.left.value.value, time = 0f;
            box.schedule.Execute(() =>
            {
                time += 0.05f;
                float t = Mathf.Clamp01(time / Walk);
                man.style.left = Motion.Snap(start + (to.x - from.x) * stage.Scale * t);
                if (t < 1f)
                    man.Loop(time);
            }).Every(50);
        }
    }
}
