using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>Slots, the coach's name and the first job. Esc goes one step back.</summary>
    public sealed class CareerStartView : ScreenView
    {
        public const string DefaultName = "Téc. Uai";
        private const int NameMax = 24;
        private static readonly string[] ReadyNames =
        {
            "Tonico Quitanda", "Dirce do Apito", "Bené Pamonha", "Cida Prancheta", "Nilo Cafezal",
            "Zuleica do Trem", "Juraci Broa", "Toninho Sossego", "Marlene Quiabo", "Gegê Torresmo",
        };

        private readonly VisualElement body;
        private bool naming;

        public override int PhoneHeight => naming ? UiScale.PhoneMinHeight : UiScale.MinHeight;
        private readonly Label title;
        private Action back;
        private VisualElement first;
        private int slot;
        private string coach = DefaultName;
        private int face = 1;
        private ulong seed;
        private bool entered;
        private readonly ActorStage stage = new ActorStage();
        private SceneView backdrop;
        // the second button of the bottom bar, while a step has one
        private Button extra;

        public override VisualElement FirstFocus => first;

        public CareerStartView(App app) : base(app, "CareerStart")
        {
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Career"));
            body = Get<VisualElement>("body");
            title = Get<Label>("title");
            Bind("back", () => back());
            Slots();
        }

        public override void Enter()
        {
            entered = true;
            Arrive();
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            if (!CareerUi.Dismiss(Root))
                back();
            return true;
        }

        public override void Update(float dt)
        {
            float time = Motion.Time;
            stage.Tick(time, app.Still);
            backdrop?.Tick(time, app.Still);
        }

        public override void Dispose()
        {
            stage.Dispose();
        }

        private void Step(string heading, Action previous, string place)
        {
            backdrop = CareerUi.Backdrop(Get<VisualElement>("ground"), place, null);
            body.Clear();
            body.RemoveFromClassList("top");
            naming = false;
            extra?.RemoveFromHierarchy();
            extra = null;
            title.text = heading;
            back = previous;
            first = null;
        }

        // the cards rise one after another; the keyboard starts on the first one
        private void Arrive()
        {
            if (!entered)
                return;
            int index = 0;
            foreach (VisualElement card in body.Query(className: "arrive").ToList())
                Fx.Enter(Motion, card, index++);
            body.schedule.Execute(() => first?.Focus());
        }

        private void Slots()
        {
            Step("Carreiras", () => app.Show(new HomeView(app)), "town");
            var row = Ui.Element("row cards");
            body.Add(row);
            for (int i = 1; i <= SaveStore.Slots; i++)
                row.Add(SlotCard(i));
            if (app.Content == null)
                body.Add(Ui.Text("Os dados da temporada não puderam ser lidos.", "badge bold"));
            else
            {
                extra = CareerUi.Button(app, "Levar ou trazer o save",
                    () => app.Show(new TransferView(app, () => app.Show(new CareerStartView(app)))), null, "transfer");
                Get<Button>("back").parent.Add(extra);
            }
            Arrive();
        }

        private VisualElement SlotCard(int index)
        {
            var card = Ui.Element("panel slot-card arrive");
            card.Add(Ui.Element("panel-bar card-bar", Ui.Text("Espaço " + index, "j t36 on-dark")));
            LoadError error = LoadError.Damaged;
            SaveSummary summary = null;
            bool fromBackup = false;
            try
            {
                error = app.Saves.Summary(index, out summary, out fromBackup);
            }
            catch (Exception e)
            {
                Debug.LogWarning("UaiFoot: slot " + index + " could not be read: " + e.Message);
            }

            Button main;
            bool content = app.Content != null;
            if (error == LoadError.None && content && summary.Retired)
            {
                card.Add(Retired(summary));
                card.Add(Ui.Text("Téc. " + summary.CoachName.Replace("Téc. ", ""), "bold offer-line"));
                main = CareerUi.Button(app, "Rever", () => Gallery(index), "btn-primary", "slot-gallery-" + index);
            }
            else if (error == LoadError.None && content)
            {
                Club club = app.Content.Base.GetClub(summary.ClubId < 0 ? app.Content.Base.Clubs[0].Id : summary.ClubId);
                if (summary.ClubId >= 0)
                    card.Add(Ui.Element("row", Ui.Crest(club, 4)));
                card.Add(Ui.Text(summary.ClubId < 0 ? "Sem clube" : club.Name, "bold t24 offer-line"));
                card.Add(Ui.Text("Téc. " + summary.CoachName.Replace("Téc. ", ""), "offer-line"));
                if (summary.ClubId >= 0)
                    card.Add(Ui.Text(CareerUi.DivisionName(app.Content, summary.Level) + " · " + summary.Position + "º lugar", "offer-line"));
                card.Add(Ui.Text(CareerUi.Date(summary.Date), "offer-line"));
                if (fromBackup)
                    card.Add(Ui.Text("Arquivo estragado: esta é a cópia anterior.", "badge bold offer-line"));
                main = CareerUi.Button(app, "Continuar", () => Load(index), "btn-primary", "slot-continue-" + index);
                card.Add(CareerUi.Button(app, "Galeria", () => Gallery(index), null, "slot-gallery-" + index));
            }
            else
            {
                string text = error == LoadError.Empty ? "Vazio"
                    : error == LoadError.TooNew ? "Salvo por uma versão mais nova do jogo. Atualize para abrir."
                    : "Este arquivo está estragado e não abre.";
                bool empty = error == LoadError.Empty;
                // the drawing is 112x176; smaller when a long message and three buttons share the card
                SeasonStrip locker = SeasonArt.Picture(empty ? "slots/locker-empty" : "slots/locker-damaged", empty ? 2 : 1);
                if (locker != null)
                {
                    locker.AddToClassList("slot-locker");
                    card.Add(locker);
                }
                card.Add(Ui.Text(text, empty && locker != null ? "offer-line bold" : "offer-line slot-empty"));
                if (error == LoadError.Damaged)
                    card.Add(CareerUi.Button(app, "O que houve?", () => app.Push(ErrorView.DamagedSave(app)), null, "slot-why-" + index));
                main = CareerUi.Button(app, "Nova carreira", () => New(index), "btn-primary", "slot-new-" + index);
                main.SetEnabled(content);
                // an unreadable file is never written over without asking
                if (error != LoadError.Empty)
                {
                    main = CareerUi.Button(app, "Nova carreira", () => CareerUi.Confirm(app, Root,
                        "O arquivo que não abre fica guardado com .bad no nome. Começar aqui?", "Começar aqui", () => New(index)),
                        "btn-primary", "slot-new-" + index);
                    main.SetEnabled(content);
                }
            }
            card.Add(Ui.Element("grow"));
            card.Add(main);
            if (error != LoadError.Empty)
            {
                card.Add(CareerUi.Button(app, "Apagar", () => CareerUi.Confirm(app, Root,
                    "Apagar a carreira do espaço " + index + "? Não dá para desfazer.", "Apagar", () =>
                    {
                        app.Saves.Delete(index);
                        Slots();
                    }), null, "slot-delete-" + index));
            }
            if (first == null || (index == App.LastSlot && error == LoadError.None))
                first = main;
            return card;
        }

        // the locker of who has stopped, with the years and the cups written on it
        private VisualElement Retired(SaveSummary summary)
        {
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/BookStyle"));
            string words = summary.FirstYear + " a " + summary.Year + " · "
                + (summary.Titles == 1 ? "1 taça" : summary.Titles + " taças");
            var locker = new ArtStage("slots/locker-retired", 2);
            locker.AddToClassList("slot-locker");
            locker.Fit(Ui.Text(words, "bold retired-info"), locker.Box("info", 24, 108, 64, 40));
            return locker;
        }

        private void Gallery(int index)
        {
            try
            {
                if (app.Saves.Load(index, out CareerState state, out _) == LoadError.None)
                    app.Show(new GalleryView(app, Career.Resume(app.Content, state), () => app.Show(new CareerStartView(app))));
            }
            catch (Exception e)
            {
                Debug.LogWarning("UaiFoot: slot " + index + " could not be opened: " + e.Message);
            }
        }

        private void Load(int index)
        {
            if (!app.Continue(index))
                Slots();
        }

        private void New(int index)
        {
            slot = index;
            seed = app.CareerSeed ?? MatchChoice.NewSeed();
            Name();
        }

        private void Name()
        {
            Step("Seu nome", Slots, "president-congrats");
            naming = true;
            var field = new TextField { maxLength = NameMax, name = "coach-name", value = coach == DefaultName ? "" : coach };
            field.AddToClassList("coach-field");
            var panel = Ui.Element("panel name-panel arrive",
                Ui.Text("Como a torcida vai te chamar?", "bold t24"),
                Ui.Element("row", field, CareerUi.Button(app, "Sortear nome", () => field.value = Another(field.value), null, "name-random")),
                Ui.Text("De 2 a 24 letras. Em branco, fica " + DefaultName + ".", null));
            var faces = Ui.Element("row faces");
            var choices = new List<Button>();
            for (int i = 1; i <= CoachFace.Count; i++)
            {
                int pick = i;
                SeasonStrip picture = SeasonArt.Picture("portrait/coach-" + i + "-neutral", 3);
                if (picture == null)
                    continue;
                Button choice = CareerUi.Holder(app, () =>
                {
                    face = pick;
                    for (int c = 0; c < choices.Count; c++)
                        choices[c].EnableInClassList("btn-on", c == pick - 1);
                }, i == face ? "btn face-pick btn-on" : "btn face-pick", picture);
                choice.name = "face-" + i;
                choices.Add(choice);
                faces.Add(choice);
            }
            panel.Add(faces);
            Button next = CareerUi.Button(app, "Seguir", () => Named(field.value), "btn-primary t36", "name-next");
            panel.Add(next);
            body.Add(panel);
            field.RegisterCallback<KeyDownEvent>(e =>
            {
                if (e.keyCode == KeyCode.Return || e.keyCode == KeyCode.KeypadEnter)
                    Named(field.value);
            });
            first = field;
            Arrive();
        }

        // never the one already there
        private static string Another(string current)
        {
            int at = Array.IndexOf(ReadyNames, current);
            int pick = UnityEngine.Random.Range(0, at < 0 ? ReadyNames.Length : ReadyNames.Length - 1);
            return ReadyNames[at >= 0 && pick >= at ? pick + 1 : pick];
        }

        private void Named(string typed)
        {
            string name = (typed ?? "").Trim();
            coach = name.Length < 2 ? DefaultName : name;
            Offers();
        }

        private void Offers()
        {
            Step("Três clubes querem você", Name, "president-congrats");
            var row = Ui.Element("row cards");
            foreach (JobOffer offer in Career.OpeningOffers(app.Content, seed))
            {
                JobOffer taken = offer;
                Button card = CareerUi.OfferCard(app, app.Content, offer, () => Take(taken.ClubId), stage);
                card.AddToClassList("arrive");
                first = first ?? card;
                row.Add(card);
            }
            body.Add(row);
            body.AddToClassList("top");
            extra = CareerUi.Button(app, "Escolher outro clube", ClubList, null, "other-club");
            Root.Q(className: "bottombar").Add(extra);
            Arrive();
        }

        private void ClubList()
        {
            Step("Escolha o clube", Offers, "town");
            var search = new TextField { name = "club-search", maxLength = 40 };
            search.AddToClassList("search");
            var list = new ScrollView { horizontalScrollerVisibility = ScrollerVisibility.Hidden };
            list.AddToClassList("grow");
            body.Add(Ui.Element("panel filters", Ui.Text("Buscar", "bold t24"), search));
            body.Add(Ui.Element("panel list-panel", list));

            void Fill(string typed)
            {
                list.Clear();
                string wanted = TextSearch.Fold(typed);
                foreach (DivisionInfo division in app.Content.Divisions)
                {
                    var grid = Ui.Element("grid");
                    foreach (int id in division.ClubIds)
                    {
                        Club club = app.Content.Base.GetClub(id);
                        if (!TextSearch.Fold(club.Name).Contains(wanted))
                            continue;
                        int clubId = id;
                        Button button = CareerUi.Holder(app, () => Take(clubId), "btn club",
                            Ui.Crest(club, 2), Ui.Text(club.Name, "club-name"), Ui.Text(club.Strength.ToString(), "bold strength"));
                        button.name = "club-" + id;
                        grid.Add(button);
                    }
                    if (grid.childCount == 0)
                        continue;
                    list.Add(Ui.Text(division.Name, "j t36 state-title"));
                    list.Add(grid);
                }
                if (list.childCount == 0)
                    list.Add(Ui.Text("Nenhum clube com esse nome.", "bold t24 state-title"));
            }

            search.RegisterValueChangedCallback(e => Fill(e.newValue));
            Fill("");
            first = search;
            Arrive();
        }

        private void Take(int clubId)
        {
            Career career = Career.Start(app.Content, seed, coach, clubId);
            career.State.CoachFace = face;
            app.StartCareer(career, slot);
        }
    }
}
