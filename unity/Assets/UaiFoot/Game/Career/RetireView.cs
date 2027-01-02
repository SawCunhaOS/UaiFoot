using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// The end of a career (E07-07): the book opens, tells up to five facts and the numbers, closes, and everybody waves
    /// on the field. Under a minute; any key or touch goes to the wave, and from there to the gallery.
    /// </summary>
    public sealed class RetireView : ScreenView
    {
        private const float OpenTime = 1.2f, FactTime = 8f, LastTime = 4f, CloseTime = 0.8f;

        private readonly List<(float Until, RecapPage Page, int Book)> parts = new List<(float, RecapPage, int)>();
        private readonly List<SeasonStrip> waving = new List<SeasonStrip>();
        private readonly VisualElement ground;
        private readonly Button go;
        private SeasonStrip book;
        private float time, clock;
        private int part = -2, skipFrame = -1;
        private bool armed, left;

        public override VisualElement FirstFocus => go;
        public override bool Cutscene => part < parts.Count;

        /// <summary>The question before the end; "Ainda não" has the focus.</summary>
        public static void Ask(App app, VisualElement root)
        {
            if (!app.Career.CanRetire)
                return;
            CareerUi.Confirm(app, root,
                "Encerrar a carreira? O espaço vira lembrança: dá para rever, não para continuar.",
                "Encerrar", () => app.Show(new RetireView(app)), "Ainda não");
        }

        /// <param name="shown">The tour's own story; null = the career's.</param>
        public RetireView(App app, IReadOnlyList<RecapPage> shown = null) : base(app, "Stage")
        {
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Story"));
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/BookStyle"));
            ground = Get<VisualElement>("ground");
            float until = OpenTime;
            parts.Add((until, null, 1));
            foreach (RecapPage page in shown ?? app.Career.Story())
            {
                until += page.Kind == RecapKind.Close ? LastTime : FactTime;
                parts.Add((until, page, 0));
            }
            parts.Add((until + CloseTime, null, -1));
            go = CareerUi.Button(app, "Guardar na galeria", Finish, "btn-primary album-next", "retire-done");
            Root.Add(go);
            Root.RegisterCallback<PointerDownEvent>(_ => armed = !Cutscene && skipFrame != Time.frameCount, TrickleDown.TrickleDown);
            Root.RegisterCallback<ClickEvent>(_ =>
            {
                if (armed)
                    Finish();
            });
            // with less movement the book is found open
            if (app.Still)
                time = OpenTime;
            Apply();
        }

        public override void Update(float dt)
        {
            float step = Mathf.Min(dt, 0.1f);
            clock += step;
            time += step;
            Apply();
            foreach (SeasonStrip strip in waving)
                strip.Loop(app.Still ? 0f : clock);
        }

        public override void Skip()
        {
            base.Skip();
            if (!Cutscene)
                return;
            skipFrame = Time.frameCount;
            time = parts[parts.Count - 1].Until;
            Apply();
        }

        public override bool Key(KeyCode key)
        {
            if (key == KeyCode.Return || key == KeyCode.KeypadEnter || key == KeyCode.Space)
                return false;
            Finish();
            return true;
        }

        private void Apply()
        {
            int now = 0;
            while (now < parts.Count && time >= parts[now].Until)
                now++;
            if (now != part)
            {
                part = now;
                if (part == parts.Count)
                    Field();
                else if (parts[part].Page != null)
                    Spread(parts[part].Page);
                else
                    Book();
                go.style.display = part == parts.Count ? DisplayStyle.Flex : DisplayStyle.None;
                if (part == parts.Count)
                    go.schedule.Execute(() => go.Focus());
            }
            if (part < parts.Count && parts[part].Book != 0 && book != null)
            {
                bool opening = parts[part].Book > 0;
                float t = Mathf.Clamp01((time - (opening ? 0f : parts[part].Until - CloseTime)) / (opening ? OpenTime : CloseTime));
                book.Frame(app.Still ? (opening ? 0 : book.Count - 1)
                    : (int)((opening ? t : 1f - t) * (book.Count - 0.01f)));
            }
        }

        private VisualElement Centre()
        {
            ground.Clear();
            waving.Clear();
            book = null;
            var centre = Ui.Element("cover book-room");
            centre.pickingMode = PickingMode.Ignore;
            ground.Add(centre);
            return centre;
        }

        private void Book()
        {
            VisualElement centre = Centre();
            book = SeasonArt.Picture("career/book", 2 * Art.Pixel);
            if (book != null)
                centre.Add(book);
        }

        private void Spread(RecapPage page)
        {
            VisualElement centre = Centre();
            var stage = new ArtStage("career/book-spread", Art.Pixel);
            centre.Add(stage);
            var frame = Ui.Element("book-photo");
            string name = "career/photo-" + Drawing(page.Kind);
            Texture2D texture = SeasonArt.Texture(name, ActorStage.Colors(Kit(page.ClubId), page.Look));
            if (texture != null)
            {
                SeasonArt.Info info = SeasonArt.Find(name);
                var photo = new SeasonStrip(texture, info, stage.Scale);
                // the drawing is a little wider than the frame: its sides are cut
                RectInt hole = stage.Box("photo", 26, 30, 144, 104);
                photo.style.marginLeft = (hole.width - info.Width) * stage.Scale / 2;
                photo.style.marginTop = (hole.height - info.Height) * stage.Scale / 2;
                frame.Add(photo);
            }
            stage.Fit(frame, stage.Box("photo", 26, 30, 144, 104));
            (string head, string words) = Tales.Of(app.Content, page);
            stage.Fit(Ui.Text(head, "bold t36 album-words"), stage.Box("caption", 26, 146, 144, 40));
            stage.Fit(Ui.Text(words, "t24 album-words"), stage.Box("text", 214, 30, 144, 156));
            PixelType.ApplyAll(stage);
        }

        private static string Drawing(RecapKind kind)
        {
            switch (kind)
            {
                case RecapKind.Best:
                case RecapKind.BestRun:
                case RecapKind.Numbers: return "win";
                case RecapKind.Fall:
                case RecapKind.FallGame: return "worst";
                case RecapKind.Star: return "scorer";
                default: return "bia";
            }
        }

        // the club of the page, or the last one the coach sat at
        private Kit Kit(int clubId)
        {
            CareerState state = app.Career.State;
            if (clubId < 0)
                clubId = state.ClubId >= 0 ? state.ClubId
                    : state.History.Count > 0 ? state.History[state.History.Count - 1].ClubId : app.Data.Clubs[0].Id;
            return app.Data.GetClub(clubId).Kits[0];
        }

        private void Field()
        {
            ground.Clear();
            waving.Clear();
            book = null;
            var cover = new CoverStage("career/farewell-field", 0.5f, 0.5f);
            ArtStage stage = cover.Stage;
            Vector2Int line = stage.Point("line", 0, 168);
            foreach (string name in new[] { "career/wave-line", "career/wave-cast" })
            {
                SeasonStrip row = SeasonArt.Picture(name, stage.Scale);
                if (row == null)
                    continue;
                stage.Put(row, line.x, line.y);
                waving.Add(row);
            }
            SeasonStrip coach = stage.Stand("career/old-coach-" + CoachFace.Of(app.Career.State), stage.Point("coach", 240, 240));
            if (coach != null)
                waving.Add(coach);
            stage.Fit(Ui.Text(app.Career.State.CoachName, "bold t36 book-name one-line"), stage.Box("name", 168, 36, 144, 14));
            ground.Add(cover);
        }

        private void Finish()
        {
            if (left || Cutscene)
                return;
            app.Play("clique");
            // ending it is done once; a save that failed is tried again
            if (app.Career.State.Phase != CareerPhase.Retired)
                app.Career.Retire();
            if (app.SaveCareer())
                ToGallery();
            else
                app.Push(ErrorView.NoSpace(app, app.SaveCareer, ToGallery));
        }

        private void ToGallery()
        {
            left = true;
            app.ShowCareer();
        }
    }
}
