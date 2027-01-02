using System;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>Configurações: opened over Home or a paused match, and back to where it came from.</summary>
    public sealed class SettingsView : ScreenView
    {
        private const float ConfirmSeconds = 15f;

        public static readonly string[] Tabs = { "Tela", "Som", "Jogo", "Acessibilidade", "Controles" };

        private static readonly (string Key, string Does)[] Controls =
        {
            ("Espaço", "Pausar ou continuar a partida"),
            ("1, 2 e 3", "Velocidade da partida: 1x, 2x e 4x"),
            ("Esc", "Voltar; na partida pausa, e de novo abandona"),
            ("Tab e setas", "Mover o foco"),
            ("Enter", "Acionar o botão em foco"),
            ("Alt + Enter", "Tela cheia ou janela"),
            ("Qualquer tecla", "Concluir uma animação ou pular um vídeo"),
        };

        private readonly List<Button> tabs = new List<Button>();
        private readonly VisualElement body, box;
        private readonly Label boxTitle, boxText;
        private readonly Button boxYes, boxNo;
        private int tab;
        private Countdown countdown;
        private Action confirm, cancel;
        private (bool Fullscreen, int Width, int Height) before;

        public override VisualElement FirstFocus => tabs[tab];

        private bool BoxOpen => !box.ClassListContains("hidden");

        public SettingsView(App app) : base(app, "Settings")
        {
            Get<VisualElement>("ground").Add(Ui.Stripes());
            body = Get<VisualElement>("body");
            box = Get<VisualElement>("box");
            boxTitle = Get<Label>("box-title");
            boxText = Get<Label>("box-text");
            boxYes = Bind("box-yes", () => Close(confirm));
            boxNo = Bind("box-no", () => Close(cancel));
            Bind("back", () => app.Pop());
            Bind("restore", () => Ask("Restaurar padrão", "Voltar todas as opções ao original?",
                "Restaurar", "Cancelar", Restore, null));

            VisualElement row = Get<VisualElement>("tabs");
            for (int i = 0; i < Tabs.Length; i++)
            {
                int index = i;
                Button button = Ui.Button(Tabs[i], () =>
                {
                    app.Play("clique");
                    ShowTab(index);
                }, "tab");
                tabs.Add(button);
                row.Add(button);
            }
            ShowTab(0);
        }

        public void ShowTab(int index)
        {
            tab = index;
            for (int i = 0; i < tabs.Count; i++)
                tabs[i].EnableInClassList("tab-on", i == index);
            body.Clear();
            switch (index)
            {
                case 0: ScreenTab(); break;
                case 1: SoundTab(); break;
                case 2: GameTab(); break;
                case 3: AccessTab(); break;
                default: ControlsTab(); break;
            }
        }

        public override void Resume()
        {
            if (!BoxOpen)
                ShowTab(tab);
        }

        private static VisualElement Row(string name, params VisualElement[] controls)
        {
            var row = Ui.Element("option-row", Ui.Text(name, "option-label bold t24"));
            var wrap = Ui.Element("option-controls", controls);
            row.Add(wrap);
            return row;
        }

        private Button Choice(string text, bool chosen, Action pick)
        {
            Button button = Ui.Button(text, () =>
            {
                app.Play("clique");
                pick();
            });
            button.EnableInClassList("btn-on", chosen);
            Ui.Markable(button);
            return button;
        }

        private VisualElement Check(string name, bool value, Action<bool> set)
        {
            Button box = null;
            box = Ui.Checkbox(value ? "Ligado" : "Desligado", value, on =>
            {
                box.text = on ? "Ligado" : "Desligado";
                set(on);
                app.Play("clique");
            });
            box.name = name;
            return Row(name, box);
        }

        // ---- Tela ----

        private void ScreenTab()
        {
            if (Display.IsWeb)
            {
                body.Add(Check("Tela cheia", Screen.fullScreen, value => Screen.fullScreen = value));
                return;
            }
            bool full = Settings.Fullscreen;
            body.Add(Row("Modo de tela",
                Choice("Tela cheia", full, () => ChangeScreen(true, Display.Chosen(true))),
                Choice("Janela", !full, () => ChangeScreen(false, Display.Chosen(false)))));
            body.Add(Row("Resolução", Resolutions(full)));
            body.Add(Check("VSync", Settings.VSync, value =>
            {
                Settings.VSync = value;
                QualitySettings.vSyncCount = value ? 1 : 0;
            }));
        }

        // "< 1920 × 1080 >" and "Aplicar": stepping only shows a size, nothing changes until applied
        private VisualElement[] Resolutions(bool full)
        {
            var offered = new List<(int Width, int Height)>(Display.Offered(full));
            int pick = Mathf.Max(0, offered.IndexOf(Display.Chosen(full)));
            Label value = Ui.Text("", "step-value bold");
            void Show()
            {
                (int w, int h) = offered[pick];
                value.text = w + " × " + h + ((w, h) == Display.Desktop ? " (recomendada)" : "");
            }
            // the list is largest first: "<" is smaller and ">" is larger
            Button Step(string text, int step) => Ui.Button(text, () =>
            {
                app.Play("clique");
                pick = Mathf.Clamp(pick + step, 0, offered.Count - 1);
                Show();
            }, "step");
            Show();
            Button apply = Ui.Button("Aplicar", () =>
            {
                app.Play("clique");
                ChangeScreen(full, offered[pick]);
            }, "apply");
            return new VisualElement[] { Step("<", 1), value, Step(">", -1), apply };
        }

        private void ChangeScreen(bool fullscreen, (int Width, int Height) size)
        {
            before = (Settings.Fullscreen, Settings.Width, Settings.Height);
            if (fullscreen == before.Fullscreen && size == Display.Chosen(fullscreen))
                return;
            Settings.Fullscreen = fullscreen;
            Settings.SetResolution(size.Width, size.Height);
            Display.Apply();
            ShowTab(0);
            AskToKeep();
        }

        /// <summary>The countdown box on its own, for the screen tour.</summary>
        public void AskToKeep()
        {
            Ask("Ficou bom?", "", "Manter", "Voltar ao anterior", null, Revert);
            countdown = new Countdown(ConfirmSeconds);
            Count();
        }

        private void Revert()
        {
            // the tour opens the box without having changed anything
            if (before.Width == 0 && before.Height == 0 && App.Touring)
                return;
            Settings.Fullscreen = before.Fullscreen;
            Settings.SetResolution(before.Width, before.Height);
            Display.Apply();
        }

        private void Count() => boxText.text = $"Sem resposta, volta ao anterior em {countdown.Seconds} s.";

        // ---- Som ----

        private void SoundTab()
        {
            Volume("Geral", () => Settings.Master, value => Settings.Master = value);
            Volume("Música", () => Settings.Music, value => Settings.Music = value);
            Volume("Efeitos", () => Settings.Effects, value => Settings.Effects = value);
            Volume("Torcida", () => Settings.Crowd, value => Settings.Crowd = value);
            body.Add(Check("Sem som", Settings.Mute, value =>
            {
                Settings.Mute = value;
                app.ApplyVolumes();
            }));
        }

        private void Volume(string name, Func<int> get, Action<int> set)
        {
            VisualElement meter = Ui.Meter(get());
            Button Step(string text, int step) => Ui.Button(text, () =>
            {
                set(get() + step);
                Ui.SetMeter(meter, get());
                app.ApplyVolumes();
                app.Play("clique");
            });
            body.Add(Row(name, Step("Menos", -1), meter, Step("Mais", 1)));
        }

        // ---- Jogo ----

        private void GameTab()
        {
            var speeds = new List<VisualElement>();
            foreach (int speed in new[] { 1, 2, 4 })
            {
                speeds.Add(Choice(speed + "x", Settings.MatchSpeed == speed, () =>
                {
                    Settings.MatchSpeed = speed;
                    ShowTab(2);
                }));
            }
            body.Add(Row("Velocidade da partida", speeds.ToArray()));
            body.Add(Check("Mostrar abertura ao iniciar", Settings.ShowIntro, value => Settings.ShowIntro = value));
            body.Add(Row("Abertura", Ui.Button("Rever abertura", () => app.Push(new IntroView(app, false, true)))));
        }

        // ---- Acessibilidade ----

        private void AccessTab() =>
            body.Add(Check("Reduzir movimentos", Settings.ReducedMotion, value =>
            {
                Settings.ReducedMotion = value;
                app.ApplyMotionSetting();
            }));

        private void ControlsTab()
        {
            foreach ((string key, string does) in Controls)
                body.Add(Ui.Element("control-line", Ui.Text(key, "key-cap bold"), Ui.Text(does, "control-does t24")));
        }

        // ---- the box ----

        private void Ask(string title, string text, string yes, string no, Action onYes, Action onNo)
        {
            boxTitle.text = title;
            boxText.text = text;
            boxYes.text = yes;
            boxNo.text = no;
            confirm = onYes;
            cancel = onNo;
            countdown = null;
            box.RemoveFromClassList("hidden");
            // nothing behind the box takes the focus or a click
            Get<VisualElement>("page").SetEnabled(false);
            Fx.Enter(Motion, box.ElementAt(0), 0);
            // the safe answer has the focus
            box.schedule.Execute(() => boxNo.Focus());
        }

        private void Close(Action answer)
        {
            countdown = null;
            box.AddToClassList("hidden");
            Get<VisualElement>("page").SetEnabled(true);
            answer?.Invoke();
            ShowTab(tab);
            tabs[tab].Focus();
        }

        private void Restore()
        {
            Settings.Restore();
            app.ApplyMotionSetting();
            app.ApplyVolumes();
            if (!App.Touring)
                Display.Apply();
        }

        public override void Enter() => Fx.Enter(Motion, Get<VisualElement>("panel"), 0);

        public override void Update(float dt)
        {
            if (countdown == null)
                return;
            countdown.Tick(dt);
            if (countdown.Expired)
                Close(cancel);
            else
                Count();
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            if (BoxOpen)
                Close(cancel);
            else
                app.Pop();
            return true;
        }
    }
}
