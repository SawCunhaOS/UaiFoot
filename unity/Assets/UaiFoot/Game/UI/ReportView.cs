using System;
using System.IO;
using System.Text;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>"Contar um problema" (E08-04): a file with the words, the version and the save, for the player to keep.</summary>
    public sealed class ReportView : ScreenView
    {
        private const string Reports = "relatos";

        private readonly TextField words;
        private readonly Label status;
        private readonly Button back;

        public override VisualElement FirstFocus => words;

        public ReportView(App app) : base(app, "Stage")
        {
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/ExtrasStyle"));
            Get<VisualElement>("ground").Add(Ui.Stripes());
            words = new TextField { name = "report-text", multiline = true, maxLength = 2000 };
            words.AddToClassList("report-words");
            status = Ui.Text("", "semi t24 error-words");
            back = CareerUi.Button(app, "Voltar (Esc)", app.Pop, null, "report-back");
            var actions = Ui.Element("row",
                back,
                CareerUi.Button(app, "Copiar", Copy, null, "report-copy"),
                CareerUi.Button(app, Display.IsWeb ? "Baixar arquivo" : "Salvar arquivo", Save, "btn-primary", "report-save"));
            actions.Add(CareerUi.Button(app, "Apagar os números", () =>
            {
                TestLog.Clear();
                status.text = "Números apagados.";
            }, null, "report-clear"));
            if (!Display.IsWeb)
                actions.Add(CareerUi.Button(app, "Abrir a pasta", () => Support.OpenFolder(Reports), null, "report-folder"));
            var panel = Ui.Element("panel error-panel",
                Ui.Text("Contar um problema", "j t36"),
                Ui.Text("O que aconteceu? O arquivo leva o que você escrever, a versão, a tela e o aparelho, o último erro, " +
                    "o save (com o nome do técnico) e os números do seu jogo neste aparelho. " +
                    "Nada é enviado: você escolhe para quem mandar.", "semi t24 error-words"),
                words, status, actions);
            if (SeasonArt.Picture("empty/report", 2) is SeasonStrip drawing)
                panel.Insert(0, drawing);
            Get<VisualElement>("body").Add(panel);
        }

        private string Compose()
        {
            int slot = app.Career != null ? app.Slot : App.LastSlot;
            byte[] save = null;
            try
            {
                save = app.Saves.Bytes(slot);
            }
            catch (Exception e) when (e is IOException || e is UnauthorizedAccessException)
            {
                Debug.LogWarning("UaiFoot: the save could not go with the report: " + e.Message);
            }
            // every web package says "1.0": the page knows which one is running
            string page = Support.PageVersion;
            return Support.Report(words.value, page.Length > 0 ? page : Application.version,
                Application.platform + ", " + Screen.width + "x" + Screen.height, DateTime.Now, app.LastError, slot, save,
                TestLog.Summary());
        }

        private void Copy()
        {
            Support.Copy(Compose());
            status.text = "Copiado. É só colar na mensagem.";
        }

        private void Save()
        {
            try
            {
                string path = Support.Deliver(Reports, "uaifoot-relato-" + DateTime.Now.ToString("yyyyMMdd-HHmmss") + ".txt",
                    Encoding.UTF8.GetBytes(Compose()));
                status.text = path == null ? "O arquivo foi para os downloads." : "Salvo em " + path;
            }
            catch (Exception e) when (e is IOException || e is UnauthorizedAccessException)
            {
                app.Play("erro");
                status.text = "Não deu para salvar o arquivo. Tente copiar.";
            }
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            app.Pop();
            return true;
        }
    }
}
