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
        }

        public override void Dispose() => scenery?.Dispose();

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
            scenery?.Dispose();
            scenery = null;
            Club club = app.Data.GetClub(Last.ClubId);
            body.Add(Ui.Text("Despedida · " + club.Name, "j t36 story-heading one-line"));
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

            Button next = CareerUi.Button(app, step < Steps - 1 ? "Continuar" : "Guardar a carta",
                () =>
                {
                    if (step < Steps - 1)
                        Go(step + 1);
                    else
                        Finish();
                }, "btn-primary t36", "farewell-next");
            body.Add(Ui.Element("story-actions", next));
            first = next;
            if (entered)
                walk?.Invoke();
        }

        private void Talk(string code, string name, string mood, string said)
        {
            body.Add(Ui.Element("story-talk",
                SeasonArt.Portrait(code, name, mood, Scale),
                Ui.Element("bubble message-bubble story-words",
                    Ui.Text(name, "bold t24"),
                    Ui.Text(said, "t24 message-text"))));
        }

        private ArtStage Stage(string name)
        {
            var stage = new ArtStage(name, Scale);
            stage.AddToClassList("story-scene");
            body.Add(stage);
            return stage;
        }

        private void Office()
        {
            ArtStage stage = Stage("farewell/office");
            Walker(stage, stage.Point("coach", 120, 240));
            Talk("presi", "Astolfo", "worried", (string)words?["president"] ?? "");
        }

        private void DressingRoom(Club club, string who)
        {
            scenery = SeasonArt.Scene("dressing-room-empty", club.Kits[0]);
            if (scenery != null)
                body.Add(scenery);
            if (who == "ze")
            {
                Talk("ze", "Zé", "worried", (string)words?["ze"] ?? "");
                return;
            }
            int captain = Career.CaptainId;
            string name = captain < 0 ? "Capitão" : app.Data.GetPlayer(captain).Name;
            Talk("captain", name, "worried", (string)words?["captain"] ?? "");
        }

        private SeasonStrip Walker(ArtStage stage, Vector2Int feet) => stage.Stand("farewell/coach-walk", feet);

        // out through the gate with the box, Ventania coming behind at its own pace
        private void Gate()
        {
            ArtStage stage = Stage("farewell/gate");
            Vector2Int from = stage.Point("walkFrom", 210, 236), to = stage.Point("walkTo", 420, 250);
            SeasonStrip lamp = SeasonArt.Picture("farewell/lamp-glow", Scale);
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
                Vector2 gone = (Vector2)(to - from) * (t * Scale);
                if (coach != null)
                    Fx.Move(coach, gone.x, gone.y);
                if (tortoise != null)
                    Fx.Move(tortoise, gone.x * 0.35f, 0f);
            });
        }

        private void Summary(Club club)
        {
            Spell spell = Career.Spell;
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

        private void Letter()
        {
            ArtStage letter = Stage("farewell/letter");
            letter.RemoveFromClassList("story-scene");
            Label text = Ui.Text((string)words?["letter"] ?? "", "letter-words");
            letter.Fit(text, letter.Box("text", 22, 26, 196, 150));
            Label signature = Ui.Text("Bia, 9 anos", "letter-words bold");
            letter.Fit(signature, letter.Box("signature", 110, 180, 108, 18));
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
