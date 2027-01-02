using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The first-hour tips: which screen has one and which have been seen (one bit each).</summary>
    public static class TipBook
    {
        /// <summary>By the class name of the screen. The order is saved: new ones go at the end.</summary>
        public static readonly (string Screen, string Text)[] Tips =
        {
            ("CareerHomeView", "O botão grande leva até o próximo jogo. Chegou recado no caminho? A gente para e lê."),
            ("InboxView", "Recado tem prazo. Se vencer, quem responde sou eu, chefe. Faço até a sua voz."),
            ("SquadView", "Mexeu no time? Confirme antes de sair. Escalação na cabeça não entra em campo."),
            ("ApproachView", "Cada jeito ganha de dois e perde de dois. Olhe o deles antes de escolher o seu."),
            ("LockerRoomView", "Físico cuida da perna, Tático ensaia o jeito, Folga levanta o ânimo. Um de cada vez."),
            ("LeagueView", "Tem as três séries aqui. Espiar a de cima não paga multa."),
            ("PreMatchView", "Última olhada no adversário, chefe. O jeito do time ainda dá para mudar."),
            ("MatchScreen", "Espaço pausa. As teclas 1, 2 e 3 mudam a pressa. A minha, nada muda."),
        };

        /// <summary>The tip of a screen that is still unseen; -1 when there is none.</summary>
        public static int Next(string screen, int seen)
        {
            for (int i = 0; i < Tips.Length; i++)
            {
                if (Tips[i].Screen == screen && (seen & (1 << i)) == 0)
                    return i;
            }
            return -1;
        }
    }

    /// <summary>
    /// Tião's small bubble over whatever screen is up. It blocks nothing, each tip comes once, and Configurações can
    /// turn them all off.
    /// </summary>
    public sealed class TipsLayer : VisualElement
    {
        // after the screen has finished arriving
        private const float Wait = 1f, Life = 20f;

        private readonly App app;
        private ScreenView screen;
        private VisualElement bubble;
        private float clock;
        private bool asked;

        public static bool Enabled
        {
            get => PlayerPrefs.GetInt("tips", 1) != 0;
            set
            {
                PlayerPrefs.SetInt("tips", value ? 1 : 0);
                PlayerPrefs.Save();
            }
        }

        private static int Seen
        {
            get => PlayerPrefs.GetInt("tipsSeen", 0);
            set
            {
                PlayerPrefs.SetInt("tipsSeen", value);
                PlayerPrefs.Save();
            }
        }

        public TipsLayer(App app)
        {
            this.app = app;
            AddToClassList("fill");
            pickingMode = PickingMode.Ignore;
            styleSheets.Add(Resources.Load<StyleSheet>("UI/ExtrasStyle"));
        }

        /// <summary>Called by the app every frame.</summary>
        public void Tick(float dt)
        {
            if (app.Current != screen)
            {
                Hide();
                screen = app.Current;
                clock = 0f;
                asked = false;
            }
            if (screen == null || app.Changing)
                return;
            if (!Enabled)
            {
                Hide();
                return;
            }
            clock += Mathf.Min(dt, 0.1f);
            if (bubble != null)
            {
                if (clock >= Life)
                    Hide();
                return;
            }
            if (asked || clock < Wait)
                return;
            asked = true;
            int tip = TipBook.Next(screen.GetType().Name, Seen);
            if (tip >= 0)
                Show(tip);
        }

        private void Show(int tip)
        {
            // seen as soon as it is on screen: it never comes back, answered or not
            Seen |= 1 << tip;
            clock = 0f;
            var words = Ui.Element("bubble tip-bubble",
                Ui.Text(Ui.Touch && TipBook.Tips[tip].Screen == "MatchScreen"
                    ? "O botão de pausa segura o jogo. 1x, 2x e 4x mudam a pressa. A minha, nada muda."
                    : TipBook.Tips[tip].Text, "semi t24 tip-words"),
                Ui.Element("row",
                    Answer("Entendi", () => { }),
                    Answer("Não mostrar mais", () => Enabled = false)));
            bubble = Ui.Element("tip", words);
            bubble.pickingMode = PickingMode.Ignore;
            if (SeasonArt.Portrait("tiao", "Tião", "neutral", 3) is PortraitView tiao)
                bubble.Insert(0, tiao);
            Add(bubble);
            if (!app.Still)
                app.Motion.Tween(0.2f, t => words.style.opacity = t);
        }

        private Button Answer(string text, System.Action then) => Ui.Button(text, () =>
        {
            app.Play("clique");
            then();
            Hide();
        });

        private void Hide()
        {
            if (bubble == null)
                return;
            var focused = bubble.panel?.focusController?.focusedElement as VisualElement;
            bool held = focused != null && bubble.Contains(focused);
            bubble.RemoveFromHierarchy();
            bubble = null;
            // the keyboard goes back to the screen, not to nowhere
            if (held)
                app.Current?.FirstFocus?.Focus();
        }
    }
}
