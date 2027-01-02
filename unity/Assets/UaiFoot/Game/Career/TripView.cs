using System;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// The way to an away game of the continent: the bus on the road to a club of home, the plane over the mountains to
    /// one from abroad. Four seconds, and any key or touch ends them.
    /// </summary>
    public sealed class TripView : ScreenView
    {
        private const float End = 4f, StillEnd = 1f;
        private const int Width = 480;

        private readonly Action then;
        private readonly List<(SeasonStrip First, SeasonStrip Second, float Speed)> layers =
            new List<(SeasonStrip, SeasonStrip, float)>();
        private readonly SeasonStrip vehicle;
        private readonly ArtStage stage;
        private float time;
        private bool left;

        public override bool Cutscene => !left;

        public TripView(App app, int hostClubId, Action then) : base(app, "Stage")
        {
            this.then = then;
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Story"));
            bool plane = app.Career.IsForeign(hostClubId);
            var cover = new CoverStage("travel/sky", 0.5f, 1f);
            stage = cover.Stage;
            Layer("travel/clouds", "clouds", 16);
            if (plane)
            {
                Layer("travel/ground-air", "ground", 174);
            }
            else
            {
                Layer("travel/mountains", "mountains", 104);
                Layer("travel/hills", "hills", 150);
                Layer("travel/road", "road", 214);
            }
            vehicle = SeasonArt.Picture(plane ? "travel/plane" : "travel/bus", stage.Scale);
            if (vehicle != null)
            {
                Vector2Int at = plane ? stage.Point("plane", 168, 70) : stage.Point("bus", 160, 176);
                stage.Put(vehicle, at.x, at.y);
            }
            Get<VisualElement>("ground").Add(cover);
            string place = plane ? Country(app.Career.ForeignLeague(hostClubId)) : app.Data.GetClub(hostClubId).Name;
            Get<VisualElement>("body").Add(Ui.Text(place + ". Chegada às 15h.", "story-plate bold t36"));
            Get<VisualElement>("body").style.justifyContent = Justify.FlexEnd;
        }

        private static string Country(string league) =>
            string.IsNullOrEmpty(league) ? "" : char.ToUpperInvariant(league[0]) + league.Substring(1);

        // two copies side by side, so that the layer never runs out
        private void Layer(string name, string key, int y)
        {
            SeasonStrip first = SeasonArt.Picture(name, stage.Scale), second = SeasonArt.Picture(name, stage.Scale);
            if (first == null || second == null)
                return;
            int top = stage.Point(key, 0, y).y;
            stage.Put(first, 0, top);
            stage.Put(second, Width, top);
            layers.Add((first, second, SeasonArt.Find(name).Scroll));
        }

        public override void Update(float dt)
        {
            time += Mathf.Min(dt, 0.1f);
            if (!app.Still)
            {
                foreach ((SeasonStrip first, SeasonStrip second, float speed) in layers)
                {
                    int shift = (int)(time * speed) % Width;
                    first.style.left = -shift * stage.Scale;
                    second.style.left = (Width - shift) * stage.Scale;
                }
                vehicle?.Loop(time);
            }
            if (time >= (app.Still ? StillEnd : End))
                Leave();
        }

        public override void Skip()
        {
            base.Skip();
            Leave();
        }

        public override bool Key(KeyCode key)
        {
            Leave();
            return true;
        }

        private void Leave()
        {
            if (left)
                return;
            left = true;
            then();
        }
    }
}
