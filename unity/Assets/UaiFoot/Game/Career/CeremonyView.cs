using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The party of a title: the captain lifts the cup on the drawn stage, the squad around and the coach behind.</summary>
    internal sealed class Party : VisualElement
    {
        private const int Bits = 24;

        private readonly List<SeasonStrip> strips = new List<SeasonStrip>();
        private readonly List<Strip> confetti = new List<Strip>();

        public Party(App app, Club club, string scene, string lift)
        {
            AddToClassList("fill");
            pickingMode = PickingMode.Ignore;
            var room = new CoverStage(scene, 0.5f, 0.78f);
            Add(room);
            ArtStage stage = room.Stage;
            void Stand(string name, int x, int y)
            {
                SeasonStrip strip = stage.Stand(name, new Vector2Int(x, y));
                if (strip != null)
                    strips.Add(strip);
            }
            Stand("coach/coach-" + CoachFace.Of(app.Career.State) + "-arms-up", 320, 226);
            Stand("ceremony/squad", 100, 240);
            Stand("ceremony/squad", 380, 240);
            Stand(lift, 240, 240);
            // the plate of the podium, drawn empty for the winners' name
            RectInt plate = stage.Box("name", 168, 244, 144, 12);
            Label winner = Ui.Text(club.Name + " · " + app.Career.State.Year, "j t36 one-line party-plate");
            winner.style.width = plate.width * stage.Scale;
            winner.style.height = plate.height * stage.Scale;
            stage.Put(winner, plate.x, plate.y);
            // the drawing is white: the club's two colours and the gold of the cup
            Color[] paper = { Ui.Color(club.PrimaryColor), Ui.Color(club.SecondaryColor), Ui.Color("#ffd21f") };
            for (int i = 0; i < Bits; i++)
            {
                var bit = new Strip("confetti", 2 * Art.Pixel);
                bit.tintColor = paper[i % paper.Length];
                bit.AddToClassList("confetti-bit");
                bit.style.left = Length.Percent((i * 37 + 5) % 100);
                confetti.Add(bit);
                Add(bit);
            }
        }

        public void Tick(float time, bool still)
        {
            foreach (SeasonStrip strip in strips)
                strip.Loop(still ? 0f : time);
            for (int i = 0; i < confetti.Count; i++)
            {
                confetti[i].style.display = still ? DisplayStyle.None : DisplayStyle.Flex;
                confetti[i].Loop(time + i * 0.13f);
                float fall = (time * (120f + i % 5 * 30f) + i * 97f) % 900f;
                confetti[i].style.top = Motion.Snap(fall);
            }
        }
    }

    /// <summary>The cup is ours (E05-06): five seconds, any key or touch ends them and the next one leaves.</summary>
    public sealed class CeremonyView : ScreenView
    {
        private const float End = 5f;

        private readonly Action then;
        private readonly Party party;
        private readonly Button next;
        private float time, clock;
        private bool done, armed, left;
        private int skipFrame = -1;

        public override VisualElement FirstFocus => next;
        public override bool Cutscene => !done;

        public CeremonyView(App app, Cup cup, Action then) : base(app, "Stage")
        {
            this.then = then;
            foreach (string sheet in new[] { "UI/Career", "UI/Story", "UI/DrawStyle" })
                Root.styleSheets.Add(Resources.Load<StyleSheet>(sheet));
            Career career = app.Career;
            Club club = app.Data.GetClub(career.State.ClubId);
            bool state = cup == Cup.State;
            party = new Party(app, club, state ? "ceremony/stage-state" : "ceremony/stage-cup",
                state ? "ceremony/lift-state" : "ceremony/lift-cup");
            var body = Get<VisualElement>("body");
            Get<VisualElement>("ground").Add(party);
            body.Add(Ui.Text(club.Name + (state ? " ergue a jarra!" : " ergue a copa!"), "story-plate ceremony-band j t48 one-line"));

            (string Code, string Words)[] lines = state ? CupLines.StateParty : CupLines.NationalParty;
            (string code, string said) = lines[(career.State.Year + club.Id) % lines.Length];
            string who = Speaker(code);
            body.Add(Ui.Element("draw-talk",
                SeasonArt.Portrait(code, who, "happy", 3),
                Ui.Element("bubble draw-bubble", Ui.Text(who + ": " + said, "semi t24 draw-words"))));
            next = CareerUi.Button(app, Ui.Words("Continuar", "Toque para continuar"), Leave, "btn-primary draw-go", "ceremony-next");
            body.Add(next);
            Root.RegisterCallback<PointerDownEvent>(_ => armed = done && skipFrame != Time.frameCount, TrickleDown.TrickleDown);
            Root.RegisterCallback<ClickEvent>(_ =>
            {
                if (armed)
                    Leave();
            });
            if (app.Still)
                time = End;
            Apply();
        }

        private static string Speaker(string code) =>
            code == "presi" ? "Astolfo" : code == "cida" ? "Dona Cida" : code == "juca" ? "Juca" : code == "bia" ? "Bia"
            : code == "ze" ? "Zé" : code == "prefeito" ? "Prefeito" : "Tião";

        public override void Enter()
        {
            app.Play("gol");
            app.Play("torcida");
        }

        public override void Update(float dt)
        {
            clock += Mathf.Min(dt, 0.1f);
            party.Tick(clock, app.Still);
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

        private void Apply()
        {
            done = time >= End;
            next.style.display = done ? DisplayStyle.Flex : DisplayStyle.None;
            if (done)
                next.schedule.Execute(() => next.Focus());
        }

        public override bool Key(KeyCode key)
        {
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
            app.Play("clique");
            then();
        }
    }
}
