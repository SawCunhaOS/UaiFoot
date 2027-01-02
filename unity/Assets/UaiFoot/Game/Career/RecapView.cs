using System;
using System.Collections.Generic;
using Newtonsoft.Json.Linq;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// The album of the year (E07-01): two photos to a spread, only of things that happened. Each spread waits for a key
    /// or a touch, and turns by itself after six seconds.
    /// </summary>
    public sealed class RecapView : ScreenView
    {
        private const float Alone = 6f, TurnTime = 0.5f;

        private readonly IReadOnlyList<RecapPage> pages;
        private readonly Action then, back;
        private readonly ArtStage stage;
        private readonly VisualElement spread;
        private readonly SeasonStrip turn;
        private readonly Button next;
        private int at;
        private float shown;
        private bool turning, left;

        // once for each year of each career, while the game is open
        private static readonly HashSet<string> seen = new HashSet<string>();

        private static string Key(Career career) => career.State.Seed + ":" + career.State.Year;

        /// <summary>The year has closed with something to show and the album has not been looked at.</summary>
        public static bool Due(Career career) => !seen.Contains(Key(career)) && career.Recap().Count > 0;

        public override VisualElement FirstFocus => next;

        /// <param name="then">What follows the last spread, or "Pular".</param>
        /// <param name="back">Esc on the first spread.</param>
        /// <param name="shown">The tour's own pages; null = the year's.</param>
        public RecapView(App app, Action then, Action back, IReadOnlyList<RecapPage> shown = null) : base(app, "Stage")
        {
            this.then = then;
            this.back = back;
            // the turn of the year erases what the album is made of: asked once, and kept
            pages = shown ?? app.Career.Recap();
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Story"));
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/BookStyle"));
            var cover = new CoverStage("career/album-page", 0.5f, 0.4f);
            stage = cover.Stage;
            spread = Ui.Element("fill");
            spread.pickingMode = PickingMode.Ignore;
            stage.Add(spread);
            Get<VisualElement>("ground").Add(cover);
            turn = SeasonArt.Picture("career/album-turn", 2 * Art.Pixel);
            if (turn != null)
            {
                turn.AddToClassList("album-turn");
                Root.Add(turn);
                turn.style.display = DisplayStyle.None;
            }
            next = CareerUi.Button(app, Ui.Words("Continuar", "Toque para continuar"), Next, "btn-primary album-next", "recap-next");
            Root.Add(next);
            Root.Add(CareerUi.Button(app, "Pular", Leave, "album-skip", "recap-skip"));
            Root.RegisterCallback<ClickEvent>(e =>
            {
                if (!(e.target is Button))
                    Next();
            });
            Show(0);
        }

        private int Spreads => (pages.Count + 1) / 2;

        public override void Update(float dt)
        {
            shown += Mathf.Min(dt, 0.1f);
            // with less movement nothing goes by itself
            if (!app.Still && !turning && shown >= Alone && at < Spreads - 1)
                Next();
        }

        public override bool Key(KeyCode key)
        {
            if (key == KeyCode.Escape || key == KeyCode.LeftArrow)
            {
                if (at > 0)
                    Turn(at - 1);
                else if (key == KeyCode.Escape)
                    back();
                return true;
            }
            if (key != KeyCode.RightArrow)
                return false;
            Next();
            return true;
        }

        private void Next()
        {
            if (turning)
                return;
            if (at < Spreads - 1)
                Turn(at + 1);
            else
                Leave();
        }

        private void Leave()
        {
            if (left)
                return;
            left = true;
            seen.Add(Key(app.Career));
            then();
        }

        private void Turn(int to)
        {
            if (turn == null || app.Still)
            {
                Show(to);
                return;
            }
            if (turning)
                return;
            turning = true;
            bool changed = false;
            turn.style.display = DisplayStyle.Flex;
            Motion.Tween(TurnTime, t =>
            {
                turn.Play(Mathf.Min(t, 0.999f));
                if (t >= 0.5f && !changed)
                {
                    changed = true;
                    Show(to);
                }
            }, 0f, () =>
            {
                turn.style.display = DisplayStyle.None;
                turning = false;
            });
        }

        private void Show(int to)
        {
            at = to;
            shown = 0f;
            spread.Clear();
            JObject layout = SeasonArt.Find("career/album-page")?.Layout;
            RectInt title = stage.Box("title", 60, 30, 160, 14);
            Place(Ui.Text("Retrospectiva " + app.Career.State.Year, "j t36 album-title"), title);
            for (int side = 0; side < 2; side++)
            {
                int index = at * 2 + side;
                // an odd number of photos leaves the second place with its tape
                if (index >= pages.Count)
                    break;
                RecapPage page = pages[index];
                RectInt photo = Box(layout?["photos"]?[side], side == 0 ? new RectInt(64, 60, 152, 96) : new RectInt(264, 44, 152, 96));
                SeasonStrip picture = Photo(page);
                if (picture != null)
                    Place(picture, photo);
                (string head, string words) = Tales.Of(app.Content, page);
                Place(Ui.Element("album-caption",
                        Ui.Text(head, "bold t24 album-words"),
                        Ui.Text(words, "t24 album-words")),
                    Box(layout?["captions"]?[side], side == 0 ? new RectInt(64, 170, 152, 40) : new RectInt(264, 154, 152, 56)));
            }
            PixelType.ApplyAll(spread);
        }

        private static RectInt Box(JToken at, RectInt fallback) =>
            at is JArray box && box.Count > 3 ? new RectInt((int)box[0], (int)box[1], (int)box[2], (int)box[3]) : fallback;

        private void Place(VisualElement element, RectInt box)
        {
            element.style.position = UnityEngine.UIElements.Position.Absolute;
            element.style.left = box.x * stage.Scale;
            element.style.top = box.y * stage.Scale;
            element.style.width = box.width * stage.Scale;
            element.style.height = box.height * stage.Scale;
            spread.Add(element);
        }

        // in the colours of the club of that year, with the face of whoever it is about
        private SeasonStrip Photo(RecapPage page)
        {
            string name = "career/photo-" + Drawing(page.Kind);
            Career career = app.Career;
            int clubId = page.ClubId >= 0 ? page.ClubId
                : career.State.ClubId >= 0 ? career.State.ClubId : career.Summary.Record.ClubId;
            Texture2D texture = SeasonArt.Texture(name, ActorStage.Colors(app.Data.GetClub(clubId).Kits[0], page.Look));
            return texture == null ? null : new SeasonStrip(texture, SeasonArt.Find(name), stage.Scale);
        }

        private static string Drawing(RecapKind kind)
        {
            switch (kind)
            {
                case RecapKind.Win: return "win";
                case RecapKind.Worst: return "worst";
                case RecapKind.Scorer: return "scorer";
                case RecapKind.Deal: return "deal";
                case RecapKind.Newcomer: return "newcomer";
                default: return "bia";
            }
        }
    }
}
