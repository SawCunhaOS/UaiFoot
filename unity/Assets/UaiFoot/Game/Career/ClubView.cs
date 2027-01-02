using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// My club (E06-01): the whole ground on top, and under it the work, the sponsor and the youth house.
    /// </summary>
    public sealed class ClubView : CareerScreen
    {
        private const int FaceScale = 3;

        private static readonly string[] Names = { "Arquibancada", "Gramado", "Treino", "Base", "Vestiário" };
        // 0 is the least room to grow
        private static readonly string[] Hints = { "Tião acha que é esforçado.", "Tião acha que promete.", "Tião nunca viu igual." };

        // the delivered works already inaugurated since the game was opened
        private static readonly HashSet<string> inaugurated = new HashSet<string>();

        private readonly VisualElement frame, work, sponsor, house;
        private readonly StadiumScene scene;
        private readonly ActorStage faces = new ActorStage();
        private readonly Button[] rows = new Button[5];
        private SeasonStrip worker;
        private Label refusal, looked;
        private VisualElement about;
        private Button first;
        private Work seen = Work.Stands;
        private int kid = -1;
        private readonly TalkTopic topic;

        public override VisualElement FirstFocus => first ?? base.FirstFocus;

        public static string WorkName(Work work) => Names[(int)work];

        /// <summary>The club screens exist only with their data and the market.</summary>
        public static bool Exists(App app) =>
            MarketUi.Ready && app.Content.ClubRules != null && app.Content.Market != null
            && app.Career.State.Phase != CareerPhase.Unemployed && app.Career.LevelOf(app.Career.State.ClubId) > 0;

        public ClubView(App app, TalkTopic topic = TalkTopic.None) : base(app, CareerPage.Club, "Club")
        {
            this.topic = topic;
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/ClubStyle"));
            frame = Get<VisualElement>("scene");
            work = Get<VisualElement>("work");
            sponsor = Get<VisualElement>("sponsor");
            house = Get<VisualElement>("house");
            scene = new StadiumScene(app, Career.State.ClubId);
            scene.Chosen += Choose;
            scene.Looked += Look;
            frame.Add(scene);
            if (Career.Book?.Plaques.Count > 0)
            {
                Button plaques = CareerUi.Button(app, "Placas", () => PlaqueWindow.Open(app, Root), "club-plaques", "club-plaques");
                frame.Add(plaques);
            }
            Build();
        }

        public override void Enter()
        {
            if (Inaugurate())
                return;
            int index = 0;
            foreach (VisualElement panel in new[] { work, sponsor, house })
                Fx.Enter(Motion, panel, index++);
            if (topic == TalkTopic.Sponsor && Career.State.SponsorOffers.Count > 0)
                Offers();
        }

        // the work delivered in the last weeks is opened with a ribbon the first time the club is visited
        private bool Inaugurate()
        {
            ClubBook book = Career.Book;
            if (book == null || book.Plaques.Count == 0 || book.Delivered <= 0
                || Career.State.Date - book.Delivered > app.Content.ClubRules.TalkEveryRounds * 7)
                return false;
            Plaque last = book.Plaques[book.Plaques.Count - 1];
            if (!inaugurated.Add(Career.State.Seed + ":" + book.ClubId + ":" + last.Work + ":" + last.Level + ":" + last.Year))
                return false;
            app.Show(new OpeningScene(app, last.Work, () => app.Show(new ClubView(app))));
            return true;
        }

        public override void Update(float dt)
        {
            base.Update(dt);
            scene.Tick(Motion.Time, app.Still);
            faces.Tick(Motion.Time, app.Still);
            worker?.Loop(app.Still ? 0f : Motion.Time);
        }

        public override void Dispose() => faces.Dispose();

        private void Build()
        {
            first = null;
            BuildWork();
            BuildSponsor();
            BuildHouse();
        }

        private void Rebuild()
        {
            RefreshFrame();
            scene.Redraw();
            KeepFocus(Build);
        }

        private int Next(Work which) => Mathf.Min(ClubRules.MaxLevel, Career.WorkLevel(Career.State.ClubId, which) + 1);

        private string Effect(Work which)
        {
            ClubRules rules = app.Content.ClubRules;
            switch (which)
            {
                case Work.Stands: return "Renda +" + rules.GatePerStands + "% por nível";
                case Work.Pitch: return "Lesão em casa " + rules.InjuryPerPitch + "%";
                case Work.Training:
                    int level = Next(which);
                    if (level >= rules.TrainingConditionLevel)
                        return "+1 condição sem jogo";
                    return rules.DrillEveryDays[level] > 1 ? "Ensaio +1 a cada " + rules.DrillEveryDays[level] + " dias" : "Ensaio +1 por dia";
                case Work.Academy: return "Peneira melhor";
                default: return "Moral de base +" + rules.MoralePerLockers;
            }
        }

        private static VisualElement Levels(int level)
        {
            var boxes = Ui.Element("club-levels");
            for (int i = 0; i < ClubRules.MaxLevel; i++)
                boxes.Add(Ui.Element(i < level ? "club-level club-level-on" : "club-level"));
            return boxes;
        }

        private void BuildWork()
        {
            work.Clear();
            worker = null;
            looked = null;
            about = null;
            refusal = Ui.Text("", "bold one-line club-refusal");
            work.Add(Ui.Element("club-head", Ui.Text("Obra", "j t28"), refusal));
            ClubBook book = Career.Book;
            if (book != null && book.Building != 0)
            {
                Building(book);
                return;
            }
            for (int i = 0; i < rows.Length; i++)
            {
                var which = (Work)i;
                int level = Career.WorkLevel(Career.State.ClubId, which), cost = Career.WorkCost(which);
                Button row = CareerUi.Holder(app, () => Ask(which), i % 2 == 0 ? "btn club-row" : "btn club-row zebra",
                    Ui.Text(Names[i], "bold one-line club-row-name"), Levels(level),
                    Ui.Text(cost == 0 ? "Aqui não cabe mais nada" : Effect(which), "one-line club-row-effect"),
                    Ui.Text(cost == 0 ? "" : MarketUi.Money(cost), "semi one-line club-row-cost"));
                row.name = "club-work-" + which.ToString().ToLowerInvariant();
                row.RegisterCallback<FocusInEvent>(_ => Look(which));
                rows[i] = row;
                work.Add(row);
            }
            first = rows[(int)seen];
        }

        private void Building(ClubBook book)
        {
            var which = (Work)(book.Building - 1);
            int level = book.Levels[(int)which];
            int total = app.Content.ClubRules.Works[(int)which].Rounds[Mathf.Min(level, ClubRules.MaxLevel - 1)];
            var fill = Ui.Element("club-bar-fill");
            fill.style.width = Length.Percent(100f * Mathf.Clamp01((total - book.RoundsLeft) / (float)total));
            string left = book.RoundsLeft == 1 ? "Falta 1 rodada" : "Faltam " + book.RoundsLeft + " rodadas";
            var words = Ui.Element("club-building-words",
                Ui.Text(Names[(int)which] + " · nível " + (level + 1), "bold t24 one-line"),
                Ui.Element("club-bar", fill),
                Ui.Text(left + " · na entrega: " + MarketUi.Money(book.Owed), "one-line"));
            if (book.Stopped)
                words.Add(Ui.Text("Parada: falta caixa. A lona cobre a obra.", "bold club-warn"));
            worker = SeasonArt.Picture(book.Stopped ? "club/worker-wave" : "club/worker-hammer", Art.Pixel);
            var row = Ui.Element("club-building", words);
            if (worker != null)
                row.Insert(0, worker);
            work.Add(row);
            looked = Ui.Text("", "one-line");
            about = Ui.Element("club-about", looked);
            work.Add(about);
            Look(seen);
        }

        // what the place looked at would give next
        private void Look(Work which)
        {
            seen = which;
            for (int i = 0; i < rows.Length; i++)
                rows[i]?.EnableInClassList("picked", i == (int)which);
            if (looked == null)
                return;
            int cost = Career.WorkCost(which);
            looked.text = Names[(int)which] + ": " + (cost == 0 ? "aqui não cabe mais nada"
                : Effect(which) + " · " + MarketUi.Money(cost));
        }

        private void Choose(Work which)
        {
            Look(which);
            if (about == null)
                rows[(int)which]?.Focus();
        }

        private void Ask(Work which)
        {
            int cost = Career.WorkCost(which);
            if (cost == 0)
            {
                Refuse("Aqui não cabe mais nada.");
                return;
            }
            int rounds = app.Content.ClubRules.Works[(int)which].Rounds[Career.WorkLevel(Career.State.ClubId, which)];
            CareerUi.Confirm(app, Root,
                Names[(int)which] + ", nível " + Next(which) + ": " + Effect(which) + ".\nAgora " + MarketUi.Money(cost / 2)
                + ", na entrega " + MarketUi.Money(cost - cost / 2) + ". Leva " + rounds + " rodadas.",
                "Começar a obra", () =>
                {
                    MarketResult result = Career.StartWork(which);
                    if (!result.Ok)
                    {
                        Refuse(result.Message);
                        return;
                    }
                    app.Play("apito");
                    app.SaveCareer();
                    Rebuild();
                });
        }

        private void Refuse(string why)
        {
            app.Play("erro");
            refusal.text = why;
        }

        private static VisualElement Logo(Brand brand, int scale)
        {
            SeasonStrip logo = SeasonArt.Picture("club/sponsor-" + brand.Art, scale);
            return logo ?? (VisualElement)Ui.Text(brand.Name, "bold one-line");
        }

        private void Offers() => SponsorWindow.Open(app, Root, Rebuild);

        private void BuildSponsor()
        {
            sponsor.Clear();
            sponsor.Add(Ui.Element("club-head", Ui.Text("Patrocinador", "j t28")));
            SponsorDeal deal = Career.State.Sponsor;
            if (deal != null)
            {
                Brand brand = Career.Brands[deal.Brand];
                int pay = deal.Failed ? deal.PerRound * app.Content.ClubRules.MissedPayPercent / 100 : deal.PerRound;
                sponsor.Add(Logo(brand, 4));
                sponsor.Add(Ui.Text(brand.Name, "bold club-centre"));
                sponsor.Add(Ui.Text(MarketUi.Money(pay) + " por rodada", "semi club-centre"));
                (int done, int target, string text) = Career.SponsorProgress;
                sponsor.Add(Ui.Text(text, "club-centre"));
                string state = deal.Demand == Demand.None ? "" : deal.Met ? "Exigência cumprida"
                    : deal.Failed ? "Não cumpriu: paga a metade" : target > 1 ? "Feito: " + done + " de " + target : "Ainda valendo";
                sponsor.Add(Ui.Text(state, deal.Failed ? "bold club-centre club-warn" : "bold club-centre"));
            }
            else if (Career.State.SponsorOffers.Count > 0)
            {
                foreach (SponsorDeal offer in Career.State.SponsorOffers)
                    sponsor.Add(Logo(Career.Brands[offer.Brand], 2));
                Button see = CareerUi.Button(app, "Ver as propostas", Offers, "btn-primary", "club-offers");
                sponsor.Add(see);
                if (topic == TalkTopic.Sponsor)
                    first = see;
            }
            else
            {
                VisualElement empty = SeasonArt.Picture("empty/sponsor", Art.Pixel);
                if (empty != null)
                    sponsor.Add(empty);
                sponsor.Add(Ui.Text(EmptyState.NoSponsor, "semi club-centre"));
            }
        }

        private void BuildHouse()
        {
            house.Clear();
            faces.Dispose();
            house.Add(Ui.Element("club-head", Ui.Text("Base", "j t28")));
            List<Youngster> kids = Career.State.House;
            if (Career.Trial.Count > 0)
                house.Add(CareerUi.Button(app, "Ver a peneira",
                    () => app.Show(new TrialView(app, () => app.Show(new ClubView(app)))), "btn-primary club-trial", "club-trial"));
            if (kids.Count == 0)
            {
                VisualElement empty = SeasonArt.Picture("empty/academy", Art.Pixel);
                if (empty != null)
                    house.Add(empty);
                house.Add(Ui.Text(EmptyState.NoYouth, "semi club-centre"));
                return;
            }
            var grid = Ui.Element("club-kids");
            var words = Ui.Text("", "club-kid-words");
            Button up = CareerUi.Button(app, "Subir", () => Promote(kid), "club-up", "club-up");
            void Read(Youngster one)
            {
                kid = one.PlayerId;
                words.text = CareerUi.LastName(one.Name) + ". " + Hints[Mathf.Clamp(one.Hint, 0, Hints.Length - 1)];
                foreach (VisualElement face in grid.Children())
                    face.EnableInClassList("picked", face.name == "club-kid-" + one.PlayerId);
            }
            Club club = MyClub;
            foreach (Youngster one in kids)
            {
                Youngster youngster = one;
                var head = Ui.Element("club-face");
                faces.Add(head, ActorStage.Colors(club.Kits[0], youngster.PlayerId), FaceScale).Play("breathe");
                Button face = CareerUi.Holder(app, () => Read(youngster), "btn club-kid", head,
                    Ui.Text(Career.State.Year - youngster.BornYear + " anos", "one-line"));
                face.name = "club-kid-" + youngster.PlayerId;
                face.RegisterCallback<FocusInEvent>(_ => Read(youngster));
                grid.Add(face);
                if (topic == TalkTopic.Trial && first != null && grid.childCount == 1)
                    first = face;
            }
            house.Add(grid);
            house.Add(Ui.Element("club-kid-line", words, up));
            Read(kids.Find(k => k.PlayerId == kid) ?? kids[0]);
        }

        private void Promote(int playerId)
        {
            MarketResult result = Career.Promote(playerId);
            if (!result.Ok)
            {
                Refuse(result.Message);
                return;
            }
            app.Play("torcida");
            app.SaveCareer();
            kid = -1;
            Rebuild();
        }
    }
}
