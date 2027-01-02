using System;
using System.IO;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// "Levar ou trazer o save" (E08-05). On the PC through a folder; in the browser by download and upload. A file
    /// that does not open is refused before any slot is touched.
    /// </summary>
    public sealed class TransferView : ScreenView
    {
        private const string Swaps = "trocas";

        private readonly Action back;
        private readonly VisualElement panel;
        private readonly Label status;
        private Button first;
        // the slot waiting for a file of the browser; 0 = none
        private int waiting;

        public override VisualElement FirstFocus => first;

        public TransferView(App app, Action back) : base(app, "Stage")
        {
            this.back = back;
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/ExtrasStyle"));
            Get<VisualElement>("ground").Add(Ui.Stripes());
            status = Ui.Text("", "semi t24 error-words");
            status.name = "transfer-status";
            panel = Ui.Element("panel error-panel transfer-panel");
            Get<VisualElement>("body").Add(panel);
            Slots();
        }

        private void Slots()
        {
            panel.Clear();
            if (SeasonArt.Picture("empty/save-export", 2) is SeasonStrip drawing)
                panel.Add(drawing);
            panel.Add(Ui.Text("Levar ou trazer o save", "j t36"));
            for (int i = 1; i <= SaveStore.Slots; i++)
            {
                int slot = i;
                LoadError error = app.Saves.Summary(slot, out SaveSummary save, out _);
                string what = error == LoadError.Empty ? "vazio" : error != LoadError.None ? "não abre"
                    : "Téc. " + save.CoachName.Replace("Téc. ", "") + " · " + CareerUi.Date(save.Date);
                Button export = CareerUi.Button(app, "Levar", () => Export(slot), null, "export-" + slot);
                export.SetEnabled(error == LoadError.None);
                Button import = CareerUi.Button(app, "Trazer para cá", () => Import(slot), null, "import-" + slot);
                panel.Add(Ui.Element("transfer-line",
                    Ui.Text("Espaço " + slot + " · " + what, "bold t24 grow one-line"), export, import));
            }
            status.text = "";
            panel.Add(status);
            first = CareerUi.Button(app, "Voltar (Esc)", back, "btn-primary", "transfer-back");
            var row = Ui.Element("row", first);
            if (!Display.IsWeb)
                row.Add(CareerUi.Button(app, "Abrir a pasta", () => Support.OpenFolder(Swaps), null, "transfer-folder"));
            panel.Add(row);
            PixelType.ApplyAll(panel);
        }

        private void Export(int slot)
        {
            try
            {
                byte[] bytes = app.Saves.Bytes(slot);
                if (bytes == null)
                {
                    Refuse("Não há save neste espaço.");
                    return;
                }
                string path = Support.Deliver(Swaps, "uaifoot-espaco" + slot + Support.SaveExtension, bytes);
                status.text = path == null ? "O arquivo foi para os downloads." : "Salvo em " + path;
            }
            catch (Exception e) when (e is IOException || e is UnauthorizedAccessException)
            {
                Refuse("Não deu para salvar o arquivo.");
            }
        }

        private void Import(int slot)
        {
            if (Display.IsWeb)
            {
                waiting = slot;
                Support.Pick();
                return;
            }
            Files(slot);
        }

        // the files the player put in the folder, newest first
        private void Files(int slot)
        {
            panel.Clear();
            if (SeasonArt.Picture("empty/save-import", 2) is SeasonStrip drawing)
                panel.Add(drawing);
            panel.Add(Ui.Text("Trazer para o espaço " + slot, "j t36"));
            var list = new ScrollView { horizontalScrollerVisibility = ScrollerVisibility.Hidden };
            list.AddToClassList("transfer-files");
            FileInfo[] files;
            try
            {
                files = Directory.CreateDirectory(Support.Folder(Swaps)).GetFiles("*" + Support.SaveExtension);
            }
            catch (Exception e) when (e is IOException || e is UnauthorizedAccessException)
            {
                files = Array.Empty<FileInfo>();
            }
            Array.Sort(files, (a, b) => b.LastWriteTimeUtc.CompareTo(a.LastWriteTimeUtc));
            for (int i = 0; i < files.Length; i++)
            {
                FileInfo file = files[i];
                list.Add(CareerUi.Button(app, file.Name, () => Read(slot, file), null, "file-" + i));
            }
            panel.Add(Ui.Text(files.Length == 0 ? "Ponha o arquivo na pasta e atualize a lista." : "Qual arquivo?", "semi t24 error-words"));
            panel.Add(list);
            status.text = "";
            panel.Add(status);
            first = CareerUi.Button(app, "Voltar (Esc)", Slots, "btn-primary", "files-back");
            panel.Add(Ui.Element("row", first,
                CareerUi.Button(app, "Atualizar", () => Files(slot), null, "files-again"),
                CareerUi.Button(app, "Abrir a pasta", () => Support.OpenFolder(Swaps), null, "files-folder")));
            PixelType.ApplyAll(panel);
            first.schedule.Execute(() => first.Focus());
        }

        private void Read(int slot, FileInfo file)
        {
            byte[] bytes;
            try
            {
                file.Refresh();
                if (file.Length > Support.LargestSave)
                {
                    Refuse("Esse arquivo não é um save do jogo.");
                    return;
                }
                bytes = File.ReadAllBytes(file.FullName);
            }
            catch (Exception e) when (e is IOException || e is UnauthorizedAccessException)
            {
                Refuse("Não deu para ler o arquivo.");
                return;
            }
            Take(slot, bytes);
        }

        /// <summary>Checks the file and only then writes it, asking first when the slot has something.</summary>
        public void Take(int slot, byte[] bytes)
        {
            LoadError error = SaveStore.Check(app.Content, bytes);
            if (error != LoadError.None)
            {
                Refuse(error == LoadError.TooNew ? "Esse save é de uma versão mais nova do jogo. Nada mudou."
                    : "Esse arquivo não é um save que abra. Nada mudou.");
                return;
            }
            void Write()
            {
                bool saved = app.Saves.Import(slot, bytes);
                Slots();
                if (saved)
                    status.text = "Pronto: a carreira está no espaço " + slot + ".";
                else
                    Refuse("Não deu para gravar. O que havia continua lá.");
                first.schedule.Execute(() => first.Focus());
            }
            if (app.Saves.Summary(slot, out _, out _) == LoadError.Empty)
                Write();
            else
                CareerUi.Confirm(app, Root, "O espaço " + slot + " já tem um arquivo. Trocar pelo que você trouxe?", "Trocar", Write);
        }

        private void Refuse(string why)
        {
            app.Play("erro");
            status.text = why;
        }

        public override void Update(float dt)
        {
            if (waiting == 0)
                return;
            int state = Support.Picked(out byte[] bytes);
            if (state == Support.Choosing)
                return;
            int slot = waiting;
            waiting = 0;
            if (state == Support.Unreadable)
                Refuse("Não deu para ler o arquivo.");
            else if (state >= 0)
                Take(slot, bytes);
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            if (!CareerUi.Dismiss(Root))
                back();
            return true;
        }
    }
}
