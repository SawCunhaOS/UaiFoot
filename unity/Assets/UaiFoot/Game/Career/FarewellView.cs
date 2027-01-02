using System;
using System.Collections.Generic;
using Newtonsoft.Json.Linq;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// The sacking, sad and kind: the president, the captain, Zé, the walk to the gate with the tortoise behind, what the
    /// spell added up to and Bia's letter. Then the paper and the offers.
    /// </summary>
    public sealed class FarewellView : ScreenView
    {
        private const int Steps = 6, Scale = 2;
        private const float WalkTime = 6f;

        private readonly VisualElement body;
        private readonly List<SeasonStrip> loops = new List<SeasonStrip>();
        private readonly JToken words;
        private SceneView scenery;
        private readonly ActorStage actors = new ActorStage();
        private VisualElement first;
        private Action walk;
        private int step;
        private bool entered;

        private Career Career => app.Career;
        public override VisualElement FirstFocus => first;

        public FarewellView(App app) : base(app, "Stage")
        {
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Career"));
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Story"));
            Get<VisualElement>("ground").Add(Ui.Stripes());
            body = Get<VisualElement>("body");
            body.AddToClassList("told");
            words = Paper.Farewell(Career);
            Draw();
        }

        public override void Enter()
        {
            entered = true;
            walk?.Invoke();
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            if (step > 0)
                Go(step - 1);
            else
                app.LeaveCareer();
            return true;
        }

        public override void Update(float dt)
        {
            float time = app.Still ? 0f : Motion.Time;
            foreach (SeasonStrip strip in loops)
                strip.Loop(time);
            scenery?.Tick(time, app.Still);
            actors.Tick(time, app.Still);
        }

        public override void Dispose() => actors.Dispose();

        private void Go(int next)
        {
            Motion.Clear();
            step = next;
            Draw();
            body.schedule.Execute(() => first?.Focus());
        }

        private SeasonRecord Last => Career.State.History[Career.State.History.Count - 1];

        private void Draw()
        {
            body.Clear();
            loops.Clear();
            walk = null;
            scenery = null;
            actors.Dispose();
            Club club = app.Data.GetClub(Last.ClubId);
            if (step == 0)
                Office();
            else if (step == 1)
                DressingRoom(club, "captain");
            else if (step == 2)
                DressingRoom(club, "ze");
            else if (step == 3)
                Gate();
            else if (step == 4)
                Summary(club);
            else
                Letter();

            body.Add(Ui.Text("Despedida · " + club.Name, "j t36 story-heading one-line"));

            Button next = CareerUi.Button(app, step < Steps - 1 ? "Continuar" : "Guardar a carta",
                () =>
                {
                    if (step < Steps - 1)
                        Go(step + 1);
                    else
                        Finish();
                }, "btn-primary t36", "farewell-next");
            body.Add(Ui.Element(step == Steps - 1 ? "story-actions story-corner" : "story-actions", next));
            first = next;
            if (entered)
                walk?.Invoke();
        }

        private void Talk(string code, string name, string mood, string said) =>
            Talk(SeasonArt.Portrait(code, name, mood, Scale), name, said);

        private void Talk(VisualElement face, string name, string said)
        {
            body.Add(Ui.Element("story-talk",
                face,
                Ui.Element("bubble message-bubble story-words",
                    Ui.Text(name, "bold t24"),
                    Ui.Text(said, "t24 message-text"))));
        }

        private ArtStage Stage(string name, float alignY = 0.5f)
        {
            var room = new CoverStage(name, 0.5f, alignY);
            body.Add(room);
            return room.Stage;
        }

        private void Office()
        {
            // the floor is kept: the coach stands on it, above the words
            ArtStage stage = Stage("farewell/office", 1f);
            Walker(stage, stage.Point("coach", 120, 240));
            Talk("presi", "Astolfo", "worried", (string)words?["president"] ?? "");
        }

        private void DressingRoom(Club club, string who)
        {
            var back = Ui.Element("cover dim-room");
            back.pickingMode = PickingMode.Ignore;
            scenery = SeasonArt.Scene("dressing-room-empty", club.Kits[0], Art.Pixel);
            if (scenery != null)
                back.Add(scenery);
            body.Add(back);
            if (who == "ze")
            {
                Talk("ze", "Zé", "worried", (string)words?["ze"] ?? "");
                return;
            }
            int captain = Career.CaptainId;
            string name = captain < 0 ? "Capitão" : app.Data.GetPlayer(captain).Name;
            // players have no portrait: the captain's own sprite
            var face = Ui.Element("portrait");
            if (captain >= 0)
                actors.Add(face, ActorStage.Colors(club.Kits[0], captain), Art.Pixel).Play("breathe");
            Talk(face, name, (string)words?["captain"] ?? "");
        }

        private SeasonStrip Walker(ArtStage stage, Vector2Int feet) => stage.Stand(CoachFace.Art(Career.State, "farewell/coach-walk"), feet);

        // out through the gate with the box, Ventania coming behind at its own pace
        private void Gate()
        {
            ArtStage stage = Stage("farewell/gate", 1f);
            Vector2Int from = stage.Point("walkFrom", 210, 236), to = stage.Point("walkTo", 420, 250);
            SeasonStrip lamp = SeasonArt.Picture("farewell/lamp-glow", stage.Scale);
            if (lamp != null)
            {
                Vector2Int at = stage.Point("lamp", 356, 62);
                loops.Add(stage.Put(lamp, at.x - 32, at.y - 8));
            }
            Vector2Int behind = stage.Point("tortoise", 150, 246);
            SeasonStrip tortoise = stage.Stand("farewell/tortoise-walk", behind);
            SeasonStrip coach = Walker(stage, from);
            if (tortoise != null)
                loops.Add(tortoise);
            if (coach != null)
                loops.Add(coach);
            walk = () => Motion.Tween(WalkTime, t =>
            {
                Vector2 gone = (Vector2)(to - from) * (t * stage.Scale);
                if (coach != null)
                    Fx.Move(coach, gone.x, gone.y);
                if (tortoise != null)
                    Fx.Move(tortoise, gone.x * 0.35f, 0f);
            });
        }

        private void Summary(Club club)
        {
            Spell spell = Career.Spell;
            Backdrop();
            var panel = Ui.Element("panel summary-panel",
                Ui.Text("A passagem por " + club.Name, "bold t24"));
            void Line(string name, string value) =>
                panel.Add(Ui.Element("summary-line", Ui.Text(name, "t24 summary-name"), Ui.Text(value, "bold t24")));
            if (spell != null)
            {
                Line("Quando", spell.FromYear == spell.ToYear ? spell.FromYear.ToString() : spell.FromYear + " a " + spell.ToYear);
                Line("Jogos", spell.Games.ToString());
                Line("Vitórias, empates, derrotas", spell.Wins + " · " + spell.Draws + " · " + spell.Losses);
                Line("Gols feitos e levados", spell.GoalsFor + " · " + spell.GoalsAgainst);
                if (spell.BestWin.OpponentId >= 0)
                    Line("Melhor dia", spell.BestWin.GoalsFor + " x " + spell.BestWin.GoalsAgainst + " em " + app.Data.GetClub(spell.BestWin.OpponentId).Name);
                if (spell.ScorerId >= 0)
                    Line("Quem mais marcou", app.Data.GetPlayer(spell.ScorerId).Name + " · " + spell.ScorerGoals);
            }
            body.Add(panel);
        }

        private void Backdrop()
        {
            ArtStage office = Stage("farewell/office");
            var shade = Ui.Element("cover shade");
            shade.pickingMode = PickingMode.Ignore;
            office.parent.Add(shade);
        }

        private void Letter()
        {
            Backdrop();
            var letter = new ArtStage("farewell/letter", Art.Pixel);
            body.Add(letter);
            WriteOnRules(letter, (string)words?["letter"] ?? "");
            Label signature = Ui.Text("Bia, 9 anos", "letter-words bold");
            letter.Fit(signature, letter.Box("signature", 110, 180, 108, 18));
        }

        // the words are measured and set line by line, so they sit on the drawing's rules at any scale
        private static void WriteOnRules(ArtStage letter, string text)
        {
            // art pixels of the drawing: the first rule, the space between two, the sides of the writing and the sun
            const int FirstRule = 38, Pitch = 14, Left = 22, Right = 218, SunLeft = 196, SunBottom = 34;
            // panel px under the baseline in a line of this size
            const int Descent = 8;
            Label probe = Ui.Text("", "letter-words letter-line");
            probe.style.visibility = Visibility.Hidden;
            letter.Add(probe);
            bool written = false;
            probe.RegisterCallback<GeometryChangedEvent>(_ =>
            {
                if (written)
                    return;
                written = true;
                string[] parts = text.Split(new[] { ' ', '\n' }, StringSplitOptions.RemoveEmptyEntries);
                int next = 0;
                for (int rule = FirstRule; next < parts.Length; rule += Pitch)
                {
                    int width = ((rule - Pitch < SunBottom ? SunLeft : Right) - Left) * letter.Scale;
                    string line = parts[next++];
                    while (next < parts.Length && probe.MeasureTextSize(line + " " + parts[next], 0f,
                        VisualElement.MeasureMode.Undefined, 0f, VisualElement.MeasureMode.Undefined).x <= width)
                        line += " " + parts[next++];
                    Label row = Ui.Text(line, "letter-words letter-line");
                    row.style.position = UnityEngine.UIElements.Position.Absolute;
                    row.style.left = Left * letter.Scale;
                    row.style.top = (rule - Pitch) * letter.Scale + Descent;
                    row.style.height = Pitch * letter.Scale;
                    letter.Add(row);
                }
            });
        }

        private void Finish()
        {
            Career.SeeFarewell();
            app.SaveCareer();
            List<Clipping> kept = Career.State.Clippings;
            Clipping page = kept.FindLast(c => c.Front == Front.Sacking);
            if (page != null)
                app.ShowPaper(page, () => app.Show(new OffersView(app)));
            else
                app.Show(new OffersView(app));
        }
    }
}
