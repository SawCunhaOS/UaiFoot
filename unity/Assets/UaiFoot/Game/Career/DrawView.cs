using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// The draw of a cup phase (E05-02): six seconds of curtain, bowl and hand, and who comes. Any key or touch ends it,
    /// the next one leaves. With reduced motion only the result, still.
    /// </summary>
    public sealed class DrawView : ScreenView
    {
        private const float Curtain = 1.2f, Take = 3f, Show = 4.4f, End = 6f;

        private readonly Action then;
        private readonly Button next;
        private readonly Label words, home, away, foot;
        private readonly VisualElement homeCrest, awayCrest;
        private readonly SeasonStrip curtain, bowl, hand, ball;
        private readonly ArtStage stage;
        private readonly Fixture tie;
        private readonly Club other;
        private float time;
        private bool told, done, armed, left;
        private int skipFrame = -1;

        public override VisualElement FirstFocus => next;
        public override bool Cutscene => !done;

        private Career Career => app.Career;

        /// <param name="tie">The user's game of the draw.</param>
        public DrawView(App app, Fixture tie, Action then) : base(app, "Stage")
        {
            this.then = then;
            foreach (string sheet in new[] { "UI/Career", "UI/Story", "UI/DrawStyle" })
                Root.styleSheets.Add(Resources.Load<StyleSheet>(sheet));
            this.tie = tie;
            other = app.Data.GetClub(tie.Home == Career.State.ClubId ? tie.Away : tie.Home);

            var cover = new CoverStage("cup/stage", 0.5f, 0.5f);
            stage = cover.Stage;
            Get<VisualElement>("ground").Add(cover);
            bowl = stage.Stand("cup/bowl-mix", stage.Point("bowl", 240, 190));
            hand = stage.Stand("cup/hand", new Vector2Int(240, 178));
            ball = stage.Stand("cup/ball-open", new Vector2Int(240, 76));
            home = Plate("home", 40);
            away = Plate("away", 300);
            homeCrest = Place(app.Data.GetClub(tie.Home), 110);
            awayCrest = Place(app.Data.GetClub(tie.Away), 370);
            curtain = SeasonArt.Picture("cup/curtain", stage.Scale * 2);
            if (curtain != null)
                stage.Put(curtain, 0, 0);

            var body = Get<VisualElement>("body");
            body.Add(Ui.Text("Sorteio · " + CupUi.Title(app, tie), "story-plate draw-title j t36"));
            words = Ui.Text("", "semi t24 draw-words");
            var talk = Ui.Element("draw-talk",
                SeasonArt.Portrait("tiao", "Tião", "neutral", 3),
                Ui.Element("bubble draw-bubble", words));
            body.Add(talk);
            string steps = CupUi.Steps(Career, other.Id);
            foot = Ui.Text((steps == null ? "" : steps + " · ") + "Jogo em " + CareerUi.ShortDate(tie.Date),
                "story-plate draw-foot bold t24");
            body.Add(foot);
            next = CareerUi.Button(app, Ui.Words("Continuar", "Toque para continuar"), Leave, "btn-primary draw-go", "draw-next");
            body.Add(next);
            Root.RegisterCallback<PointerDownEvent>(_ => armed = done && skipFrame != Time.frameCount, TrickleDown.TrickleDown);
            Root.RegisterCallback<ClickEvent>(_ =>
            {
                if (armed)
                    Leave();
            });
            words.text = Line(CupLines.Open, Career.State.Date);
            if (app.Still)
                time = End;
            Apply();
        }

        private Label Plate(string key, int x)
        {
            Label name = Ui.Text("", "draw-name bold one-line");
            return stage.Fit(name, stage.Box(key, x, 96, 140, 20));
        }

        private VisualElement Place(Club club, int x)
        {
            var place = Ui.Element("draw-crest", Ui.Crest(club, 6));
            stage.Put(place, x - 30, 124);
            return place;
        }

        private string Line(string[] list, int seed) => list[seed % list.Length].Replace("{opp}", other.Name);

        // the first list that fits, in the order of the design
        private string[] Verdict() =>
            tie.Round == UaiFoot.Core.Career.PhaseCount(tie.Cup) ? CupLines.Final
            : app.Content.IsDerby(Career.State.ClubId, other.Id) ? CupLines.Derby
            : Career.StepsAbove(other.Id) > 0 ? CupLines.Giant
            : Career.StepsAbove(other.Id) < 0 ? CupLines.Lower
            : tie.Home == Career.State.ClubId ? CupLines.Home : CupLines.Away;

        public override void Enter() => app.Play("apito");

        public override void Update(float dt)
        {
            if (!done)
            {
                time += Mathf.Min(dt, 0.1f);
                Apply();
            }
        }

        public override void Skip()
        {
            base.Skip();
            if (done)
                return;
            skipFrame = Time.frameCount;
            time = End;
            Apply();
        }

        // the whole scene is a function of the time, so that skipping is only a jump to the end
        private void Apply()
        {
            done = time >= End;
            curtain?.Play(Mathf.Min(0.999f, time / Curtain));
            bool shown = time >= Show;
            bowl?.Loop(time < Take ? time : 0f);
            Visible(hand, time >= Take && !shown);
            hand?.Play(Mathf.Min(0.999f, (time - Take) / (Show - Take)));
            Visible(ball, shown);
            Visible(homeCrest, shown);
            Visible(awayCrest, shown);
            home.text = shown ? app.Data.GetClub(tie.Home).Name : "?";
            away.text = shown ? app.Data.GetClub(tie.Away).Name : "?";
            foot.style.visibility = shown ? Visibility.Visible : Visibility.Hidden;
            if (shown && !told)
            {
                told = true;
                words.text = Line(Verdict(), Career.State.Date + other.Id);
                if (!app.Still)
                    app.Play("torcida");
            }
            next.style.display = done ? DisplayStyle.Flex : DisplayStyle.None;
            if (done)
                next.schedule.Execute(() => next.Focus());
        }

        private static void Visible(VisualElement element, bool on)
        {
            if (element != null)
                element.style.visibility = on ? Visibility.Visible : Visibility.Hidden;
        }

        public override bool Key(KeyCode key)
        {
            // enter and space press the focused button themselves
            if (key == KeyCode.Return || key == KeyCode.KeypadEnter || key == KeyCode.Space)
                return false;
            Leave();
            return true;
        }

        private void Leave()
        {
            if (left || !done)
                return;
            left = true;
            Career.SeeDraw();
            app.SaveCareer();
            app.Play("clique");
            then();
        }
    }
}
