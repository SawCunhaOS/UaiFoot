using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// The wall of who marked the career (E07-03): up to eleven frames, each with the player in the shirt of the time.
    /// Focus or a touch opens his years, numbers and one line of story.
    /// </summary>
    public sealed class LegendsTab : VisualElement
    {
        private const int Scale = 3, Drawings = 4;
        // where the shirt he holds up begins in the drawing, and its left side in a frame
        private const int CropLeft = 10, CropTop = 5;

        private readonly App app;
        private readonly Career career;
        private readonly ScrollView detail = new ScrollView { horizontalScrollerVisibility = ScrollerVisibility.Hidden };
        private readonly List<SeasonStrip> looping = new List<SeasonStrip>();
        private float time;

        public LegendsTab(App app, Career career)
        {
            this.app = app;
            this.career = career;
            styleSheets.Add(Resources.Load<StyleSheet>("UI/HallStyle"));
            AddToClassList("legends");
            AddToClassList("arrive");
            var hall = new ArtStage("career/hall", Scale);
            Add(hall);
            detail.AddToClassList("legend-detail");
            detail.AddToClassList("hidden");
            var info = SeasonArt.Find("career/hall");
            var frames = info?.Layout?["frames"] as Newtonsoft.Json.Linq.JArray;
            var plaques = info?.Layout?["plaques"] as Newtonsoft.Json.Linq.JArray;
            List<Remarkable> wall = CareerRecords.Remarkables(career.State);
            for (int i = 0; frames != null && plaques != null && i < wall.Count && i < frames.Count; i++)
                Hang(hall, wall[i], i, Box(frames[i]), Box(plaques[i]));
            if (wall.Count == 0)
            {
                var none = Ui.Element("panel legends-empty",
                    Ui.Text("Os pregos esperam. Com 15 jogos com você, o jogador ganha quadro.", "semi t24 records-none"));
                if (SeasonArt.Picture("empty/legends", Art.Pixel) is SeasonStrip picture)
                    none.Insert(0, picture);
                Add(none);
            }
            Add(detail);
        }

        private static RectInt Box(Newtonsoft.Json.Linq.JToken at) =>
            new RectInt((int)at[0], (int)at[1], (int)at[2], (int)at[3]);

        private void Hang(ArtStage hall, Remarkable player, int index, RectInt frame, RectInt plaque)
        {
            var picture = Ui.Element("legend-picture");
            string art = "career/legend-" + (player.Main.PlayerId % Drawings + 1);
            Club club = career.Content.Base.GetClub(player.Main.ClubId);
            Texture2D texture = SeasonArt.Texture(art, ActorStage.Colors(club.Kits[0], player.Main.Look));
            if (texture != null)
            {
                var strip = new SeasonStrip(texture, SeasonArt.Find(art), Scale);
                strip.style.position = UnityEngine.UIElements.Position.Absolute;
                strip.style.left = -CropLeft * Scale;
                strip.style.top = -CropTop * Scale;
                picture.Add(strip);
                looping.Add(strip);
            }
            // the panel opens on the other side of the frame looked at
            bool right = frame.x + frame.width / 2 > 240;
            void Read() => Open(player, right);
            Button button = CareerUi.Holder(app, Read, "legend", picture);
            button.name = "legend-" + index;
            button.RegisterCallback<FocusInEvent>(_ => Read());
            button.RegisterCallback<PointerEnterEvent>(_ => Read());
            hall.Fit(button, frame);
            hall.Fit(Ui.Text(CareerUi.LastName(player.Main.Name), "bold one-line legend-name"), plaque);
        }

        private void Open(Remarkable player, bool left)
        {
            detail.Clear();
            detail.RemoveFromClassList("hidden");
            detail.EnableInClassList("legend-detail-left", left);
            detail.Add(Ui.Text(player.Main.Name, "bold t36 detail-line"));
            detail.Add(Ui.Text(player.FromYear == player.ToYear ? player.FromYear.ToString()
                : player.FromYear + " a " + player.ToYear, "semi t24 detail-line"));
            detail.Add(Ui.Text(player.Apps + (player.Apps == 1 ? " jogo" : " jogos") + " · "
                + player.Goals + (player.Goals == 1 ? " gol" : " gols"), "semi t24 detail-line"));
            detail.Add(Ui.Text(Tales.Legend(career.Content, player), "t24 detail-line"));
            PixelType.ApplyAll(detail);
        }

        public void Tick(float dt)
        {
            time += dt;
            foreach (SeasonStrip strip in looping)
                strip.Loop(app.Still ? 0f : time);
        }
    }
}
