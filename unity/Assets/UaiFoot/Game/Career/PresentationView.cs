using System;
using System.Collections.Generic;
using Newtonsoft.Json.Linq;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// Taking a club: the president hands over the shirt, the press asks one question and one of three lines answers it.
    /// The paper of the next day quotes it.
    /// </summary>
    public sealed class PresentationView : ScreenView
    {
        private const int Scale = 2, Flashes = 5;

        private readonly VisualElement body;
        private readonly List<SeasonStrip> loops = new List<SeasonStrip>();
        private readonly List<SeasonStrip> flashes = new List<SeasonStrip>();
        private readonly JToken talk;
        private DecisionResult answered;
        private JToken said;
        private VisualElement first;
        private int step;
        private bool entered;

        private Career Career => app.Career;
        public override VisualElement FirstFocus => first;

        public PresentationView(App app) : base(app, "Stage")
        {
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Career"));
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Story"));
            Get<VisualElement>("ground").Add(Ui.Stripes());
            body = Get<VisualElement>("body");
            talk = Paper.Arrival(Career.State.Goal, Career.LevelOf(Career.State.ClubId));
            Draw();
        }

        public override void Enter()
        {
            entered = true;
            Flash();
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            if (step == 0)
                app.LeaveCareer();
            else if (step == 1)
                Go(0);
            else
                Finish();
            return true;
        }

        public override void Update(float dt)
        {
            float time = app.Still ? 0f : Motion.Time;
            foreach (SeasonStrip strip in loops)
                strip.Loop(time);
        }

        private void Go(int next)
        {
            step = next;
            Draw();
            body.schedule.Execute(() => first?.Focus());
        }

        private void Draw()
        {
            body.Clear();
            loops.Clear();
            flashes.Clear();
            Club club = app.Data.GetClub(Career.State.ClubId);
            body.Add(Ui.Text("Apresentação · " + club.Name, "j t36 story-heading one-line"));
            var stage = new ArtStage("presentation/press-room", Scale);
            stage.AddToClassList("story-scene");
            body.Add(stage);

            Vector2Int coach = stage.Point("coach", 240, 196), president = stage.Point("president", 320, 196);
            if (step == 0)
            {
                Shirt(stage, coach);
            }
            else
            {
                Loop(stage.Stand("presentation/handshake", new Vector2Int((coach.x + president.x) / 2, coach.y)));
            }
            SeasonArt.Info table = SeasonArt.Find("presentation/table");
            if (table?.On != null)
                stage.Stand("presentation/table", new Vector2Int(table.On[0].X + table.Width / 2, table.On[0].Y + table.Height));
            SeasonStrip press = SeasonArt.Picture("presentation/photographers", Scale);
            if (press != null)
                Loop(stage.Put(press, 0, 182));
            for (int i = 0; i < Flashes; i++)
            {
                SeasonStrip flash = SeasonArt.Picture("presentation/flash", Scale);
                if (flash == null)
                    break;
                flash.style.visibility = Visibility.Hidden;
                flashes.Add(stage.Put(flash, 20 + i * 97 % 400, 150 + i * 31 % 40));
            }

            if (step == 0)
                President();
            else if (step == 1)
                Question();
            else
                Reaction();
            if (entered)
                Flash();
        }

        private void Loop(SeasonStrip strip)
        {
            if (strip != null)
                loops.Add(strip);
        }

        // the shirt held up with the coach's name and the year on its back
        private void Shirt(ArtStage stage, Vector2Int coach)
        {
            SeasonStrip shirt = stage.Stand("presentation/shirt-up", new Vector2Int(coach.x + 40, coach.y));
            if (shirt == null)
                return;
            var back = new ArtStage("presentation/shirt-up", Scale);
            back.style.position = UnityEngine.UIElements.Position.Absolute;
            back.style.left = shirt.style.left;
            back.style.top = shirt.style.top;
            shirt.RemoveFromHierarchy();
            stage.Add(back);
            Label name = Ui.Text(CareerUi.LastName(Career.State.CoachName).ToUpperInvariant(), "shirt-words bold one-line");
            name.style.fontSize = 16;
            back.Fit(name, back.Box("name", 38, 52, 52, 11));
            Label number = Ui.Text((Career.State.Year % 100).ToString(), "shirt-words plain j");
            number.style.fontSize = 56;
            back.Fit(number, back.Box("number", 46, 66, 36, 30));
        }

        private void Flash()
        {
            if (app.Still)
                return;
            for (int i = 0; i < flashes.Count; i++)
            {
                SeasonStrip flash = flashes[i];
                // step(0) runs at once, before the delay: nothing shows until its turn
                Motion.Tween(0.5f, t =>
                {
                    flash.style.visibility = t > 0f && t < 1f ? Visibility.Visible : Visibility.Hidden;
                    flash.Play(t);
                }, 0.2f + i * 0.35f);
            }
        }

        private void Talk(string code, string name, string mood, string words)
        {
            body.Add(Ui.Element("story-talk",
                SeasonArt.Portrait(code, name, mood, Scale),
                Ui.Element("bubble message-bubble story-words",
                    Ui.Text(name, "bold t24"),
                    Ui.Text(words, "t24 message-text"))));
        }

        private void President()
        {
            Talk("presi", "Astolfo", "happy", (string)talk?["president"] ?? "");
            Button next = CareerUi.Button(app, "Vestir a camisa", () => Go(1), "btn-primary t36", "presentation-next");
            body.Add(Ui.Element("story-actions", next));
            first = next;
        }

        private void Question()
        {
            Talk("katia", "Kátia Prado", "neutral", (string)talk?["question"] ?? "");
            var row = Ui.Element("story-actions");
            first = null;
            var options = talk?["options"] as JArray ?? new JArray();
            for (int i = 0; i < options.Count; i++)
            {
                int pick = i;
                JToken option = options[i];
                Button choice = CareerUi.Button(app, (string)option["label"], () => Answer(pick, option), "story-choice", "speech-" + i);
                first = first ?? choice;
                row.Add(choice);
            }
            // no words to choose from must not lock the career
            if (first == null)
            {
                Button skip = CareerUi.Button(app, "Seguir", () => Answer(0, null), "btn-primary", "speech-0");
                first = skip;
                row.Add(skip);
            }
            body.Add(row);
        }

        private void Answer(int index, JToken option)
        {
            said = option;
            answered = Career.GiveSpeech(index, Paper.Effect(option, "Board"), Paper.Effect(option, "Crowd"), Paper.Effect(option, "Squad"));
            app.SaveCareer();
            Go(2);
        }

        private void Reaction()
        {
            Talk("zz", Career.State.CoachName, "neutral", (string)said?["speech"] ?? "");
            body.Add(Ui.Text((string)said?["reaction"] ?? "", "t24 on-dark story-words"));
            body.Add(Ui.Text(Moved("Diretoria", answered.Board) + Moved("Torcida", answered.Crowd)
                + Moved("Elenco", Math.Sign(answered.Squad) * Math.Abs(Paper.Effect(said, "Squad"))), "bold t24 on-dark"));
            Button next = CareerUi.Button(app, "Continuar", Finish, "btn-primary t36", "presentation-done");
            body.Add(Ui.Element("story-actions", next));
            first = next;
        }

        private static string Moved(string who, int by) => by == 0 ? "" : who + (by > 0 ? " +" : " ") + by + "   ";

        private void Finish()
        {
            IReadOnlyList<Clipping> pages = Career.TakePages();
            if (pages.Count > 0)
                app.ShowPaper(pages[pages.Count - 1], () => app.ShowCareer());
            else
                app.ShowCareer();
        }
    }
}
