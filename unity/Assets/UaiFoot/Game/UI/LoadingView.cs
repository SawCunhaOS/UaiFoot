using System;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// Ventania crosses the screen while the heavy steps run, one per frame, under the tip of the day.
    /// </summary>
    public sealed class LoadingView : ScreenView
    {
        // shorter than this the screen would only flash by
        private const float MinSeconds = 0.8f;
        private const int Scale = 2 * Art.Pixel;

        public static readonly string[] DayTips =
        {
            "Jogador contente corre mais. O descontente também corre, mas para a rádio.",
            "Repetir o time dá entrosamento. Eles já sabem quem grita e quem só aponta.",
            "Clássico mexe em dobro com a torcida e a diretoria. Com o vizinho, mexe o ano todo.",
            "Condição abaixo de 75 é perna pedindo banco. Ela pede baixinho, fique de olho.",
            "Promessa feita no vestiário tem prazo. E o Zé tem a cópia.",
            "Perdeu? O café continua quente, e amanhã é outro dia de treino.",
            "Espaço pausa a partida. Dá tempo de pensar, e de pegar um pão de queijo.",
            "O Ventania nunca chegou atrasado. Também nunca chegou cedo.",
        };

        private readonly IReadOnlyList<Action> steps;
        private readonly Action done;
        private readonly VisualElement road;
        private readonly SeasonStrip walker;
        private float elapsed;
        private int frames, next;
        private bool finished;

        /// <summary>A key does not act on a screen that is still being prepared.</summary>
        public override bool Cutscene => true;

        /// <param name="steps">Run in order, one per frame; the first only after the screen has been drawn.</param>
        /// <param name="done">Called once, and shows the next screen.</param>
        public LoadingView(App app, IReadOnlyList<Action> steps, Action done) : base(app, "Stage")
        {
            this.steps = steps ?? Array.Empty<Action>();
            this.done = done;
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/ExtrasStyle"));
            Get<VisualElement>("ground").Add(Ui.Stripes());
            VisualElement body = Get<VisualElement>("body");
            road = Ui.Element("loading-road");
            walker = SeasonArt.Picture("mascot/ventania-walk", Scale);
            if (walker != null)
            {
                walker.style.position = Position.Absolute;
                walker.style.bottom = 0;
                road.Add(walker);
            }
            body.Add(Ui.Text("Carregando", "n t72 on-dark"));
            body.Add(road);
            string tip = DayTips[DateTime.Now.DayOfYear % DayTips.Length];
            if (Ui.Touch && tip.StartsWith("Espaço", StringComparison.Ordinal))
                tip = "A pausa segura a partida. Dá tempo de pensar, e de pegar um pão de queijo.";
            body.Add(Ui.Element("panel loading-tip",
                Ui.Text("Dica do dia", "j t36"),
                Ui.Text(tip, "semi t24 loading-words")));
        }

        public override void Skip() { }

        public override void Update(float dt)
        {
            if (finished)
                return;
            // the first update comes before the first picture
            if (++frames < 2)
                return;
            elapsed += Mathf.Min(dt, 0.1f);
            if (next < steps.Count)
                // counted first: a step that throws is not run again every frame
                steps[next++]();

            float ran = steps.Count == 0 ? 1f : next / (float)steps.Count;
            float crossed = Mathf.Min(ran, app.Still ? 1f : elapsed / MinSeconds);
            float width = road.resolvedStyle.width;
            if (walker != null && width > 0f)
            {
                walker.style.left = Motion.Snap(crossed * (width - walker.style.width.value.value));
                walker.Loop(app.Still ? 0f : elapsed);
            }
            if (next >= steps.Count && (elapsed >= MinSeconds || app.Still))
            {
                finished = true;
                done?.Invoke();
            }
        }
    }
}
