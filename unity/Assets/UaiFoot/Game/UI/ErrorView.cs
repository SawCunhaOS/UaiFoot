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
        // a window that took the whole screen has nothing under it to go back to
        private bool alone;

        public override VisualElement FirstFocus => first;

        private ErrorView(App app, string title, string text, string drawing = null) : base(app, "Stage")
        {
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/ExtrasStyle"));
            Get<VisualElement>("ground").Add(Ui.Stripes());
            words = Ui.Text(text, "semi t24 error-words");
            actions = Ui.Element("row");
            var panel = Ui.Element("panel error-panel", Ui.Text(title, "j t36"), words, actions);
            SeasonStrip picture = drawing == null ? null : SeasonArt.Picture(drawing, 3);
            if ((picture ?? SeasonArt.Picture("mascot/ventania-blink", 2 * Art.Pixel)) is SeasonStrip shown)
                panel.Insert(0, shown);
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
                "O último save que deu certo continua guardado.", "empty/slot-full");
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

        /// <summary>E08-06: something broke. Shown in place of the screen that broke, not over it.</summary>
        /// <param name="hasCareer">There is a last saved day to go back to.</param>
        public static ErrorView Unexpected(App app, bool hasCareer)
        {
            var view = new ErrorView(app, "Algo deu errado", hasCareer
                ? "O jogo tropeçou. Volte ao último dia salvo: o que foi salvo continua guardado."
                : "O jogo tropeçou. Volte ao início: o que foi salvo continua guardado.", "empty/error");
            view.alone = true;
            if (hasCareer)
                view.Answer("Voltar ao último dia salvo", () => app.Recover(false), true).name = "error-recover";
            view.Answer("Ir para o início", () => app.Recover(true), !hasCareer).name = "error-home";
            view.Answer("Contar o problema", () => app.Push(new ReportView(app))).name = "error-report";
            return view;
        }

        /// <summary>E08-07: the tab keeps nothing.</summary>
        public static ErrorView PrivateTab(App app)
        {
            var view = new ErrorView(app, "Esta aba não guarda o save",
                "Parece uma aba anônima, ou o navegador está bloqueando o armazenamento. Dá para jogar, mas ao fechar a aba " +
                "a carreira se perde. Abra o jogo numa aba normal, ou leve o save antes de sair.", "empty/private-tab");
            view.Answer("Entendi", app.Pop, true).name = "notice-ok";
            return view;
        }

        /// <summary>E08-07: the window is too small for the words to be read.</summary>
        public static ErrorView SmallScreen(App app)
        {
            var view = new ErrorView(app, "A tela é pequena demais",
                "Vire o aparelho, aumente a janela ou ligue a tela cheia. Assim como está, as letras ficam difíceis de ler.",
                "empty/small-screen");
            view.Answer("Entendi", app.Pop, true).name = "notice-ok";
            return view;
        }

        /// <summary>E08-08: there is a newer version. Who finds out calls <see cref="App.OfferUpdate"/>.</summary>
        public static ErrorView NewVersion(App app, string version, Action update)
        {
            var view = new ErrorView(app, "Tem versão nova",
                "A versão " + version + " está pronta. O que foi salvo continua guardado.", "empty/update");
            view.Answer("Atualizar agora", update, true).name = "update-now";
            view.Answer("Depois", app.Pop).name = "update-later";
            return view;
        }

        /// <summary>The save took too long to be written: the version in use stays.</summary>
        public static ErrorView UpdateFailed(App app)
        {
            var view = new ErrorView(app, "Não deu para atualizar",
                "O save ainda estava sendo escrito. A versão atual continua; o jogo pergunta de novo quando abrir.", "empty/update");
            view.Answer("Entendi", app.Pop, true).name = "notice-ok";
            return view;
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            if (!alone)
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
