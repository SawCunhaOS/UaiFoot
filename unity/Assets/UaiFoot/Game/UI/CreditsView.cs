using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>Créditos e licenças (E09-01): who made it, what it is made with, and the cast walking past.</summary>
    public sealed class CreditsView : ScreenView
    {
        // panel px per second
        private const float RollSpeed = 40f, ParadeSpeed = 60f;
        private const int ActorScale = Art.Pixel, MascotScale = Art.Pixel, FaceScale = 2;
        private const float Gap = 200f;

        private static readonly (string Code, string Name)[] Cast =
        {
            ("tiao", "Tião"), ("cida", "Dona Cida"), ("presi", "Astolfo"), ("katia", "Kátia Prado"),
            ("pacheco", "Pacheco"), ("juca", "Juca da Corneta"), ("bia", "Bia"), ("ze", "Zé"),
            ("lourdes", "Dona Lourdes"), ("prefeito", "Hermínio"),
        };

        private static readonly (string Title, string Text)[] Sections =
        {
            ("UaiFoot", "Um jogo de SawCunhaOS."),
            ("Tudo inventado",
                "Os clubes, os jogadores, os personagens e os campeonatos deste jogo são inventados. " +
                "Qualquer semelhança com gente ou time de verdade é coincidência."),
            ("Desenhos, filmes e sons",
                "Feitos para o UaiFoot com programas próprios em Python, Pillow, NumPy e SciPy, e montados com FFmpeg."),
            ("Ferramentas",
                "Unity 6.7, da Unity Technologies. Código escrito com assistência de IA (Claude Code)."),
            ("Fontes",
                "IBM Plex Sans, © 2017 IBM Corp., nome reservado \"Plex\".\n" +
                "Jersey 10 e Jersey 15, © 2023 The Soft Type Project Authors.\n" +
                "As três sob a SIL Open Font License 1.1."),
            ("Bibliotecas", "Newtonsoft.Json, © 2007 James Newton-King, licença MIT."),
        };

        private const string MitText =
            "The MIT License (MIT)\n\nCopyright (c) 2007 James Newton-King\n\nPermission is hereby granted, free of " +
            "charge, to any person obtaining a copy of this software and associated documentation files (the " +
            "\"Software\"), to deal in the Software without restriction, including without limitation the rights to " +
            "use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to " +
            "permit persons to whom the Software is furnished to do so, subject to the following conditions:\n\n" +
            "The above copyright notice and this permission notice shall be included in all copies or substantial " +
            "portions of the Software.\n\nTHE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS " +
            "OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR " +
            "PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, " +
            "DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF " +
            "OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.";

        private readonly ActorStage stage = new ActorStage();
        private readonly List<(VisualElement Element, float At, float Width)> parade =
            new List<(VisualElement, float, float)>();
        private readonly List<SpriteActor> walkers = new List<SpriteActor>();
        private readonly SeasonStrip tortoise;
        private readonly ScrollView roll;
        private readonly VisualElement street;
        private readonly Button back, licences;
        private readonly Label fullText;
        private float time, rolled, length;
        private bool reading;

        public override VisualElement FirstFocus => back;

        public CreditsView(App app) : base(app, "Stage")
        {
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/ExtrasStyle"));
            Get<VisualElement>("ground").Add(Ui.Stripes());
            VisualElement body = Get<VisualElement>("body");

            street = Ui.Element("credits-street");
            street.pickingMode = PickingMode.Ignore;
            body.Add(street);

            roll = new ScrollView(ScrollViewMode.Vertical);
            roll.AddToClassList("grow");
            roll.horizontalScrollerVisibility = ScrollerVisibility.Hidden;
            foreach ((string title, string text) in Sections)
            {
                roll.Add(Ui.Text(title, "j t36 credits-title"));
                roll.Add(Ui.Text(text, "semi t24 credits-words"));
            }
            fullText = Ui.Text(Licences(), "credits-words credits-licence hidden");
            roll.Add(fullText);
            // touching the list takes it over
            roll.RegisterCallback<WheelEvent>(_ => reading = true);
            roll.RegisterCallback<PointerDownEvent>(_ => reading = true, TrickleDown.TrickleDown);

            licences = Ui.Button("Ler as licenças", ToggleLicences);
            back = Ui.Button(Ui.Words("Voltar (Esc)", "Voltar"), () =>
            {
                app.Play("clique");
                app.Pop();
            }, "btn-primary");
            body.Add(Ui.Element("panel credits-panel",
                Ui.Element("panel-bar", Ui.Text("Créditos e licenças", "j t36 on-dark")),
                roll,
                Ui.Element("row", licences, back)));

            float at = 0f;
            tortoise = SeasonArt.Picture("mascot/ventania-walk", MascotScale);
            IReadOnlyList<Club> clubs = app.Data.Clubs;
            for (int i = 0; i < Cast.Length; i++)
            {
                (string code, string name) = Cast[i];
                var card = Ui.Element("parade-card",
                    SeasonArt.Portrait(code, name, "neutral", FaceScale),
                    Ui.Text(name, "semi parade-name"));
                Join(card, ref at, Gap);

                Club club = clubs[(i * 7) % clubs.Count];
                var spot = Ui.Element("parade-spot");
                SpriteActor actor = stage.Add(spot, ActorStage.Colors(club.Kits[0], i), ActorScale);
                actor.Place(Gap / 4f, SpriteActor.PivotY * ActorScale);
                actor.Offset = i * 0.17f;
                walkers.Add(actor);
                Join(spot, ref at, Gap / 2f);
            }
            if (tortoise != null)
                Join(Ui.Element("parade-card", tortoise), ref at, Gap);
            length = at;
        }

        private void Join(VisualElement element, ref float at, float width)
        {
            element.style.position = UnityEngine.UIElements.Position.Absolute;
            element.style.bottom = 0;
            element.style.width = width;
            element.pickingMode = PickingMode.Ignore;
            street.Add(element);
            parade.Add((element, at, width));
            at += width;
        }

        // OFL asks for the licence to travel with the font: it is read from the same folder
        private static string Licences()
        {
            var text = new System.Text.StringBuilder();
            foreach (string font in new[] { "IBMPlexSans", "Jersey10", "Jersey15" })
            {
                var file = Resources.Load<TextAsset>("UI/Fonts/OFL-" + font);
                if (file != null)
                    text.Append(file.text.Trim()).Append("\n\n");
            }
            return text.Append(MitText).ToString();
        }

        private void ToggleLicences()
        {
            app.Play("clique");
            bool show = fullText.ClassListContains("hidden");
            fullText.EnableInClassList("hidden", !show);
            licences.text = show ? "Fechar as licenças" : "Ler as licenças";
            reading = true;
            if (show)
                fullText.schedule.Execute(() => roll.ScrollTo(fullText));
            else
                roll.scrollOffset = Vector2.zero;
        }

        public override bool Key(KeyCode key)
        {
            if (key == KeyCode.Escape)
            {
                app.Pop();
                return true;
            }
            if (key == KeyCode.UpArrow || key == KeyCode.DownArrow)
            {
                reading = true;
                roll.scrollOffset += new Vector2(0f, key == KeyCode.UpArrow ? -80f : 80f);
            }
            return false;
        }

        public override void Update(float dt)
        {
            bool still = app.Still;
            if (!still)
                time += dt;
            if (!reading && !still && time > 3f)
            {
                rolled += RollSpeed * dt;
                roll.scrollOffset = new Vector2(0f, Mathf.Floor(rolled));
                // the view holds it at the end
                rolled = Mathf.Min(rolled, roll.verticalScroller.highValue);
            }

            float width = street.resolvedStyle.width;
            if (!(width > 0f))
                return;
            // a loop longer than the street, so nobody pops in on screen
            float loop = Mathf.Max(length, width + Gap);
            foreach ((VisualElement element, float at, float own) in parade)
                element.style.left = Motion.Snap(Mathf.Repeat(at + time * ParadeSpeed, loop) - own);
            foreach (SpriteActor actor in walkers)
                actor.Play(still ? "breathe" : "walk");
            stage.Tick(time, still);
            if (tortoise != null)
                tortoise.Loop(time);
        }

        public override void Dispose() => stage.Dispose();
    }
}
