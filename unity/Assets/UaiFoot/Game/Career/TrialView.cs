using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The trial (E06-04): each kid runs in and does a move, then the coach says who stays.</summary>
    public sealed class TrialView : ScreenView
    {
        private const float RunTime = 1f, KickTime = 1f, KidTime = RunTime + KickTime;
        private const int KidScale = 2 * Art.Pixel, Drawings = 4;
        // Youngster.Hint is the third of the room to grow it falls in: 0 the least
        private static readonly string[] Hints = { "Esforçado.", "Promete.", "Nunca vi igual!" };

        private readonly Action then;
        private readonly ClubRules rules;
        private readonly List<Youngster> kids;
        private readonly HashSet<int> keep = new HashSet<int>(), release = new HashSet<int>();
        private readonly VisualElement field, cards, leaving;
        private readonly Label words, places;
        private readonly Button confirm, back;
        private readonly List<SeasonStrip> looping = new List<SeasonStrip>();
        private SeasonStrip run, kick;
        private int playing;
        private float time, clock;
        private bool done;

        private Career Career => app.Career;

        public override VisualElement FirstFocus => done && kids.Count > 0 ? cards.Q<Button>("keep-" + kids[0].PlayerId) : back;
        public override bool Cutscene => !done;

        /// <param name="shown">The tour's own kids; null = who came this year.</param>
        public TrialView(App app, Action then, IReadOnlyList<Youngster> shown = null) : base(app, "Stage")
        {
            this.then = then;
            rules = app.Content.ClubRules;
            kids = new List<Youngster>(shown ?? Career.Trial);
            foreach (string sheet in new[] { "UI/Career", "UI/Story", "UI/TrialStyle" })
                Root.styleSheets.Add(Resources.Load<StyleSheet>(sheet));
            Club club = app.Data.GetClub(Career.State.ClubId);
            var ground = Get<VisualElement>("ground");
            SceneView scenery = SeasonArt.Scene("training", club.Kits[0], Art.Pixel);
            ground.Add(Ui.Stripes());
            if (scenery != null)
            {
                scenery.AddToClassList("trial-scenery");
                ground.Add(scenery);
            }

            var body = Get<VisualElement>("body");
            body.AddToClassList("trial");
            body.Add(Ui.Text("Peneira", "story-plate j t48"));
            field = Ui.Element("trial-field");
            body.Add(field);
            words = Ui.Text("", "semi t24 trial-words");
            body.Add(Ui.Element("draw-talk",
                SeasonArt.Portrait("tiao", "Tião", "neutral", 3),
                Ui.Element("bubble trial-bubble", words)));
            cards = Ui.Element("trial-cards");
            body.Add(cards);
            leaving = Ui.Element("trial-leaving");
            body.Add(leaving);
            places = Ui.Text("", "story-plate bold t24");
            confirm = CareerUi.Button(app, "Confirmar", Confirm, "btn-primary", "trial-confirm");
            back = CareerUi.Button(app, "Voltar (Esc)", AskLeave, null, "trial-back");
            body.Add(Ui.Element("trial-foot", back, places, confirm));
            if (app.Still)
                Finish();
            else
                Bring(0);
        }

        // the next kid on the grass
        private void Bring(int index)
        {
            playing = index;
            time = 0f;
            field.Clear();
            if (index >= kids.Count)
            {
                Finish();
                return;
            }
            string art = "club/kid-" + (kids[index].PlayerId % Drawings + 1);
            run = SeasonArt.Picture(art + "-run", KidScale);
            kick = SeasonArt.Picture(art + "-kick", KidScale);
            foreach (SeasonStrip strip in new[] { run, kick })
            {
                if (strip == null)
                    continue;
                strip.AddToClassList("trial-kid");
                field.Add(strip);
            }
            words.text = kids[index].Name + "...";
        }

        private void Finish()
        {
            if (done)
                return;
            done = true;
            field.Clear();
            field.style.display = DisplayStyle.None;
            cards.Clear();
            foreach (Youngster kid in kids)
                cards.Add(Card(kid));
            words.text = kids.Count == 0 ? "Hoje não apareceu ninguém, chefe." : "Escolha até " + rules.TrialPicks + ", chefe.";
            Refresh();
        }

        private VisualElement Card(Youngster kid)
        {
            Player player = app.Data.GetPlayer(kid.PlayerId);
            var card = Ui.Element("panel trial-card",
                Ui.Text(kid.Name, "bold t24 one-line"),
                Ui.Text((Career.State.Year - kid.BornYear) + " anos · " + Ui.PositionName(player.NaturalPosition), "semi"),
                Ui.Text("Força " + Career.StrengthOfKid(kid), "semi"),
                Ui.Text("Tião: " + Hints[Mathf.Clamp(kid.Hint, 0, Hints.Length - 1)], "t24 trial-hint"));
            card.name = "kid-" + kid.PlayerId;
            SeasonStrip face = SeasonArt.Picture("club/kid-" + (kid.PlayerId % Drawings + 1) + "-run", Art.Pixel);
            if (face != null)
            {
                card.Insert(0, face);
                looping.Add(face);
            }
            Button stay = CareerUi.Button(app, "Fica", () => Pick(kid.PlayerId, true), null, "keep-" + kid.PlayerId);
            Button go = CareerUi.Button(app, "Boa sorte", () => Pick(kid.PlayerId, false), null, "drop-" + kid.PlayerId);
            card.Add(Ui.Element("row", stay, go));
            return card;
        }

        private void Pick(int id, bool stays)
        {
            if (!stays)
            {
                keep.Remove(id);
                words.text = "Aperto de mão e um lanche da Dona Cida.";
            }
            else if (keep.Count >= rules.TrialPicks && !keep.Contains(id))
            {
                app.Play("erro");
                words.text = "São só " + rules.TrialPicks + " vagas, chefe.";
                return;
            }
            else
            {
                keep.Add(id);
                words.text = "Boa! Esse fica.";
            }
            Refresh();
        }

        /// <summary>How many of the house must go for the ones picked to fit.</summary>
        private int Excess => Mathf.Max(0, Career.State.House.Count + keep.Count - rules.HouseMax);

        private void Refresh()
        {
            foreach (Youngster kid in kids)
                cards.Q("keep-" + kid.PlayerId)?.EnableInClassList("btn-on", keep.Contains(kid.PlayerId));
            if (Excess == 0)
                release.Clear();
            Button focused = leaving.panel?.focusController?.focusedElement as Button;
            string name = focused?.name;
            leaving.Clear();
            if (Excess > 0)
            {
                leaving.Add(Ui.Text("A casa está cheia. Quem sai?", "story-plate bold t24"));
                foreach (Youngster old in Career.State.House)
                {
                    int id = old.PlayerId;
                    Button button = CareerUi.Button(app, old.Name + " · " + (Career.State.Year - old.BornYear), () =>
                    {
                        if (!release.Remove(id))
                            release.Add(id);
                        words.text = release.Contains(id) ? "Vou falar com ele com jeito." : "Ele fica, então.";
                        Refresh();
                    }, null, "release-" + id);
                    button.EnableInClassList("btn-on", release.Contains(id));
                    leaving.Add(button);
                }
                if (name != null)
                    leaving.Q<Button>(name)?.Focus();
            }
            places.text = "Vagas: " + keep.Count + " de " + rules.TrialPicks + " · Na casa: " + Career.State.House.Count + " de " + rules.HouseMax;
            confirm.SetEnabled(done && release.Count >= Excess);
            PixelType.ApplyAll(Root);
        }

        private void AskLeave() =>
            CareerUi.Confirm(app, Root, "Sair sem escolher? Os garotos voltam para casa.", "Sair", () => Close(new int[0], new int[0]), "Continuar a peneira");

        private void Confirm() => Close(new List<int>(keep), new List<int>(release));

        private void Close(IReadOnlyList<int> stay, IReadOnlyList<int> go)
        {
            Career.CloseTrial(stay, go);
            app.SaveCareer();
            then();
        }

        public override void Enter() => app.Play("apito");

        public override void Skip()
        {
            base.Skip();
            Finish();
        }

        public override void Update(float dt)
        {
            clock += Mathf.Min(dt, 0.1f);
            foreach (SeasonStrip face in looping)
                face.Loop(app.Still ? 0f : clock);
            if (done)
                return;
            time += Mathf.Min(dt, 0.1f);
            if (time >= KidTime)
            {
                Bring(playing + 1);
                return;
            }
            bool running = time < RunTime;
            // in from the left to the middle of the grass, then the move where the run ended
            float left = Mathf.Lerp(0f, 50f, Mathf.Clamp01(time / RunTime));
            foreach (SeasonStrip strip in new[] { run, kick })
            {
                if (strip == null)
                    continue;
                strip.style.left = Length.Percent(left);
                strip.style.display = (strip == run) == running ? DisplayStyle.Flex : DisplayStyle.None;
                strip.Loop(running ? time : time - RunTime);
            }
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            if (!CareerUi.Dismiss(Root))
                AskLeave();
            return true;
        }
    }
}
