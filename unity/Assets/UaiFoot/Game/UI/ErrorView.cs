using System;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>Something went wrong, said in plain words, with what can be done. Opened over the screen with Push.</summary>
    public sealed class ErrorView : ScreenView
    {
        private readonly VisualElement actions;
        private readonly Label words;
        private Button first;

        public override VisualElement FirstFocus => first;

        private ErrorView(App app, string title, string text) : base(app, "Stage")
        {
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/ExtrasStyle"));
            Get<VisualElement>("ground").Add(Ui.Stripes());
            words = Ui.Text(text, "semi t24 error-words");
            actions = Ui.Element("row");
            var panel = Ui.Element("panel error-panel", Ui.Text(title, "j t36"), words, actions);
            if (SeasonArt.Picture("mascot/ventania-blink", 2 * Art.Pixel) is SeasonStrip ventania)
                panel.Insert(0, ventania);
            Get<VisualElement>("body").Add(panel);
        }

        private Button Answer(string text, Action click, bool primary = false)
        {
            Button button = Ui.Button(text, () =>
            {
                app.Play("clique");
                click();
            }, primary ? "btn-primary" : null);
            actions.Add(button);
            if (primary || first == null)
                first = button;
            return button;
        }

        /// <summary>A slot whose file does not open.</summary>
        public static ErrorView DamagedSave(App app)
        {
            var view = new ErrorView(app, "Este save não abriu",
                "O arquivo está estragado. Se você começar outra carreira neste espaço, o jogo não joga ele fora: " +
                "fica guardado na pasta dos saves, com .bad no fim do nome.");
            view.Answer("Voltar", app.Pop, true);
            return view;
        }

        /// <param name="retry">True when this time it was saved.</param>
        /// <param name="leave">Goes on without saving; also what follows a retry that worked.</param>
        public static ErrorView NoSpace(App app, Func<bool> retry, Action leave)
        {
            var view = new ErrorView(app, "Não deu para salvar",
                "Pode ser disco cheio, pasta sem permissão ou, no navegador, uma aba anônima. " +
                "O último save que deu certo continua guardado.");
            view.Answer("Tentar de novo", () =>
            {
                if (retry())
                {
                    leave();
                    return;
                }
                app.Play("erro");
                view.words.text = "Ainda não deu. Libere um espaço e tente de novo.";
            }, true);
            view.Answer("Voltar ao jogo", app.Pop);
            view.Answer("Sair sem salvar", leave);
            return view;
        }

        public static ErrorView FilmMissing(App app)
        {
            var view = new ErrorView(app, "O filme não está aqui",
                "O arquivo do filme não foi encontrado ou não abriu. O resto do jogo segue normal sem ele.");
            view.Answer("Voltar", app.Pop, true);
            return view;
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            app.Pop();
            return true;
        }
    }

    /// <summary>What a list with nothing in it shows: Ventania, a sentence and, when there is one, the way out.</summary>
    public static class EmptyState
    {
        // docs/design/screens.md, "Estados vazios"
        public const string CupBeforeDraw = "As bolinhas ainda estão no saco.";
        public const string NoYouth = "Só o Ventania, por enquanto.";
        public const string NoSponsor = "Camisa limpa, caixa também.";

        public static VisualElement Build(string text, Button action = null)
        {
            var box = Ui.Element("empty-state", Ui.Text(text, "semi t24 empty-words"));
            box.styleSheets.Add(Resources.Load<StyleSheet>("UI/ExtrasStyle"));
            if (SeasonArt.Picture("mascot/ventania-blink", Art.Pixel) is SeasonStrip ventania)
                box.Insert(0, ventania);
            if (action != null)
                box.Add(action);
            return box;
        }
    }
}
