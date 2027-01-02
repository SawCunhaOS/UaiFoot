using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// "Jeito de jogar" (E03-01): what the team knows, who beats whom, what is known of the next opponent and the
    /// posture. Nothing reaches the career until it is confirmed.
    /// </summary>
    public sealed class ApproachView : CareerScreen
    {
        // the star, in panel px
        private const float StarWidth = 404f, StarHeight = 356f, StarRadius = 150f, Node = 72f;
        private static readonly string[] Postures = { "bus", "defensive", "balanced", "offensive", "allout" };
        private static readonly string[] Strengths =
        {
            "Gostam de tocar a bola.", "Marcam lá em cima.", "Esperam e saem no contra-ataque.",
            "Lançam a bola lá na frente.", "Jogam pelas pontas e cruzam cedo.",
        };
        private static readonly string[] Sectors = { "Meio", "Ataque", "Defesa", "Gol" };
        private static readonly Color Sienna = new Color32(184, 91, 0, 255), Dashed = new Color32(143, 14, 36, 255);

        private readonly SquadEditor editor;
        private readonly VisualElement mine, star, rival, posture, next;
        private readonly Button confirm;
        private readonly ScoutReport report;
        private readonly Club opponent;
        private int oursShown = -1, theirsShown = -1;
        private string message;

        public override VisualElement FirstFocus => Root.Q<Button>("approach-" + (int)editor.Approach) ?? base.FirstFocus;

        public ApproachView(App app) : base(app, CareerPage.Squad, "Approach")
        {
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/ApproachStyle"));
            editor = new SquadEditor(new CareerSquadRules(Career), app.Content.Squad(Career.State.ClubId), Career.State.Lineup);
            IReadOnlyList<Fixture> fixtures = Career.NextFixtures(1);
            if (fixtures.Count > 0)
            {
                int id = OpponentOf(fixtures[0]);
                report = Career.Scout(id);
                opponent = app.Data.GetClub(id);
            }
            mine = Get<VisualElement>("mine");
            star = Get<VisualElement>("star");
            rival = Get<VisualElement>("rival");
            posture = Get<VisualElement>("posture");
            next = Get<VisualElement>("next");
            confirm = CareerUi.Button(app, "Confirmar", Confirm, "btn-primary", "confirm");
            Actions.Add(confirm);
            Content.Insert(0, SquadTabs.Build(app, SquadTab.Approach, Leaving));
            BuildNext();
            Build();
        }

        public override void Enter()
        {
            int index = 0;
            foreach (VisualElement panel in new[] { mine, star, rival, posture, next })
                Fx.Enter(Motion, panel, index++);
        }

        protected override void Leaving(Action go)
        {
            if (editor.Changed)
                CareerUi.Confirm(app, Root, "O jeito de jogar mudou e não foi confirmado.", "Sair sem salvar", go);
            else
                go();
        }

        private int OpponentOf(Fixture fixture) => fixture.Home == Career.State.ClubId ? fixture.Away : fixture.Home;

        private void Build()
        {
            BuildMine();
            BuildStar();
            BuildRival();
            BuildPosture();
            confirm.SetEnabled(editor.Changed);
        }

        private void Change(Action change)
        {
            change();
            message = null;
            KeepFocus(Build);
        }

        private void BuildMine()
        {
            mine.Clear();
            mine.Add(Ui.Text("O seu jeito", "j t28 approach-title"));
            foreach (Approach value in (Approach[])Enum.GetValues(typeof(Approach)))
            {
                Approach approach = value;
                bool on = approach == editor.Approach;
                int rehearsal = Career.Rehearsal(approach);
                Button button = CareerUi.Holder(app, () => Change(() => editor.SetApproach(approach)),
                    on ? "btn approach-pick btn-on" : "btn approach-pick",
                    ApproachUi.Picture(approach, 3, on ? Ui.Cream : Ui.Ink),
                    Ui.Element("approach-words",
                        Ui.Text(ApproachUi.Name(approach), "j t28 one-line"),
                        Ui.Element("approach-drill",
                            Ui.Meter((rehearsal + 5) / 10),
                            Ui.Text(ApproachUi.FitText(Career.Fit(approach)), "one-line approach-fit"))));
                button.name = "approach-" + (int)approach;
                mine.Add(button);
            }
            if (message != null)
                mine.Add(Ui.Text(message, "bold approach-message"));
        }

        private static Vector2 Point(int index)
        {
            float angle = (-90f + index * 72f) * Mathf.Deg2Rad;
            return new Vector2(StarWidth / 2f + Mathf.Cos(angle) * StarRadius, 190f + Mathf.Sin(angle) * StarRadius);
        }

        // the sentence, the duel and the five points, with the four arrows of the chosen one
        private void BuildStar()
        {
            star.Clear();
            star.Add(Ui.Text("Quem ganha de quem", "j t28 approach-title"));
            Approach chosen = editor.Approach;
            DuelResult duel = report == null ? DuelResult.Even : Approaches.Duel(chosen, report.Main);
            star.Add(Ui.Text(report == null ? ApproachUi.Name(chosen) : ApproachUi.DuelText(chosen, report.Main),
                "j t28 approach-sentence"));
            if (report != null)
            {
                // the arrow points at who loses
                var arrow = (SeasonStrip)SeasonArt.Picture(duel == DuelResult.Even ? "locker/duel-arrow-off" : "locker/duel-arrow-on", 3);
                var line = Ui.Element("approach-duel", ApproachUi.Picture(chosen, 2, Ui.Ink));
                if (arrow != null)
                {
                    if (duel == DuelResult.Lost)
                        arrow.style.scale = new Scale(new Vector3(-1f, 1f, 1f));
                    if (duel != DuelResult.Even && !app.Still)
                        arrow.schedule.Execute(() => arrow.Loop(Time.unscaledTime)).Every(60);
                    line.Add(arrow);
                }
                line.Add(ApproachUi.Picture(report.Main, 2, Ui.Ink));
                star.Add(line);
            }

            var area = Ui.Element("approach-area");
            area.style.width = StarWidth;
            area.style.height = StarHeight;
            area.generateVisualContent += context => Arrows(context.painter2D, chosen, report?.Main);
            for (int i = 0; i < 5; i++)
            {
                var approach = (Approach)i;
                var node = Ui.Element("approach-node", ApproachUi.Picture(approach, 4, Ui.Cream));
                node.EnableInClassList("approach-node-mine", approach == chosen);
                if (report != null && approach == report.Main)
                {
                    Color colour = Ui.Color(opponent.PrimaryColor);
                    node.style.borderTopColor = node.style.borderBottomColor = colour;
                    node.style.borderLeftColor = node.style.borderRightColor = colour;
                    node.AddToClassList("approach-node-theirs");
                }
                Vector2 at = Point(i);
                node.style.left = at.x - Node / 2f;
                node.style.top = at.y - Node / 2f;
                area.Add(node);
            }
            star.Add(area);
        }

        // solid from the chosen one to the two it beats; dashed from the two that beat it
        private static void Arrows(Painter2D painter, Approach chosen, Approach? theirs)
        {
            foreach (Approach beaten in Approaches.Beats(chosen))
                Arrow(painter, Point((int)chosen), Point((int)beaten), false, theirs == beaten ? Sienna : Ui.Ink);
            foreach (Approach winner in Approaches.LosesTo(chosen))
                Arrow(painter, Point((int)winner), Point((int)chosen), true, theirs == winner ? Sienna : Dashed);
        }

        private static void Arrow(Painter2D painter, Vector2 from, Vector2 to, bool dashed, Color colour)
        {
            Vector2 way = (to - from).normalized, side = new Vector2(-way.y, way.x);
            Vector2 start = from + way * (Node * 0.62f), end = to - way * (Node * 0.62f);
            painter.strokeColor = painter.fillColor = colour;
            painter.lineWidth = 6f;
            float length = Vector2.Distance(start, end) - 16f, step = dashed ? 24f : length;
            for (float d = 0f; d < length; d += step)
            {
                painter.BeginPath();
                painter.MoveTo(start + way * d);
                painter.LineTo(start + way * Mathf.Min(length, d + (dashed ? 14f : length)));
                painter.Stroke();
            }
            painter.BeginPath();
            painter.MoveTo(end);
            painter.LineTo(end - way * 20f + side * 12f);
            painter.LineTo(end - way * 20f - side * 12f);
            painter.ClosePath();
            painter.Fill();
        }

        private void BuildRival()
        {
            rival.Clear();
            if (report == null)
            {
                rival.Add(Ui.Text("Adversário", "j t28 approach-title"));
                rival.Add(Ui.Text("A temporada acabou. O quadro pode descansar.", "bold t24"));
                return;
            }
            rival.Add(Ui.Element("approach-club", Ui.Crest(opponent, 4), Ui.Text(opponent.Name, "bold t24 approach-name")));
            rival.Add(Fact("Força", Strengths[(int)report.Main]));
            if (report.Weak.Count > 1)
                rival.Add(Fact("Fraqueza", "Sofrem com " + ApproachUi.Name(report.Weak[0]).ToLowerInvariant() + " e com "
                    + ApproachUi.Name(report.Weak[1]).ToLowerInvariant() + "."));
            rival.Add(Fact("Setor mais fraco", Sectors[(int)report.Weakest]));
            if (report.Second != report.Main)
                rival.Add(Ui.Text("Às vezes trocam para " + ApproachUi.Name(report.Second).ToLowerInvariant() + ".", "approach-line"));
            if (report.KnowsYourWay)
                rival.Add(Ui.Text("Eles já manjaram o seu jeito.", "bold approach-line"));
            if (report.Suggestion is Approach idea)
            {
                rival.Add(Ui.Element("grow"));
                rival.Add(Ui.Text("Tião: eu iria de " + ApproachUi.Name(idea).ToLowerInvariant() + ", chefe.", "semi approach-line"));
                rival.Add(CareerUi.Button(app, "Aceitar o palpite", () => Change(() =>
                {
                    editor.SetApproach(idea);
                    editor.SetPosture(report.SuggestedPosture);
                }), null, "accept"));
            }
        }

        private static VisualElement Fact(string what, string text) =>
            Ui.Element("approach-fact", Ui.Text(what, "bold approach-line"), Ui.Text(text, "approach-line"));

        private void BuildPosture()
        {
            posture.Clear();
            var row = Ui.Element("approach-postures");
            foreach (Posture value in (Posture[])Enum.GetValues(typeof(Posture)))
            {
                Posture chosen = value;
                Button button = CareerUi.Holder(app, () => Change(() => editor.SetPosture(chosen)),
                    value == editor.Posture ? "btn approach-posture-pick btn-on" : "btn approach-posture-pick",
                    ApproachUi.Piece("locker/posture-" + Postures[(int)value], 2),
                    Ui.Text(Ui.PostureName(value), "one-line approach-posture-name"));
                button.name = "posture-" + (int)value;
                row.Add(button);
            }
            posture.Add(row);
            if (report == null)
                return;
            (int ours, int theirs) = Career.PreviewChances(opponent.Id, editor.Approach, editor.Posture);
            posture.Add(Chances("Nossas chances", ours, ref oursShown));
            posture.Add(Chances("Chances deles", theirs, ref theirsShown));
        }

        // 100 is Equilibrada against Equilibrada with no duel: half of the bar
        private VisualElement Chances(string what, int percent, ref int shown)
        {
            var fill = Ui.Element("approach-bar-fill");
            fill.style.width = Length.Percent(Mathf.Clamp(percent / 2f, 0f, 100f));
            Label number = Ui.Text(percent + "%", "bold approach-percent");
            if (shown >= 0 && shown != percent)
                Fx.CountUp(Motion, number, percent, "%", 0f, shown);
            shown = percent;
            return Ui.Element("approach-chances",
                Ui.Text(what, "approach-chances-name one-line"),
                Ui.Element("approach-bar", fill, Ui.Element("approach-bar-middle")),
                number);
        }

        private void BuildNext()
        {
            next.Clear();
            next.Add(Ui.Text("Próximos", "j t28 approach-title"));
            foreach (Fixture fixture in Career.NextFixtures(4))
            {
                Club club = app.Data.GetClub(OpponentOf(fixture));
                Approach way = Career.Scout(club.Id).Main;
                VisualElement crest = Ui.Crest(club, 1);
                // initials at this size could not be read
                crest.Q<Label>().style.display = DisplayStyle.None;
                next.Add(Ui.Element("approach-next-row",
                    crest,
                    Ui.Text(club.Name, "grow one-line approach-next-name"),
                    Ui.Text(ApproachUi.Name(way), "approach-next-way one-line"),
                    ApproachUi.Picture(way, 2, Ui.Ink)));
            }
        }

        private void Confirm()
        {
            editor.CleanBench();
            LineupCheck check = Career.SetLineup(editor.Choice());
            if (check.Ok)
            {
                editor.Saved();
                app.SaveCareer();
                app.Play("apito");
                message = "Jeito confirmado.";
            }
            else
            {
                app.Play("erro");
                message = "Arrume o time primeiro: " + (check.Problems.Count > 0 ? check.Problems[0] : "escalação inválida.");
            }
            KeepFocus(Build);
        }
    }
}
