using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The jobs on the table, after a sacking or at the end of a season.</summary>
    public sealed class OffersView : ScreenView
    {
        private readonly VisualElement body;
        private Button first;
        private readonly ActorStage stage = new ActorStage();
        private readonly SceneView backdrop;

        private Career Career => app.Career;
        public override VisualElement FirstFocus => first;

        public OffersView(App app) : base(app, "Offers")
        {
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Career"));
            backdrop = CareerUi.Backdrop(Get<VisualElement>("ground"), "president-congrats", null);
            body = Get<VisualElement>("body");
            Bind("back", () => app.LeaveCareer());

            bool over = Career.State.Phase == CareerPhase.SeasonOver;
            bool sacked = !over || Career.Summary.Sacked;
            Get<Label>("title").text = "Propostas";
            IReadOnlyList<JobOffer> offers = Career.Offers;
            if (sacked)
            {
                // the goodbye has been said; here only the telephone
                body.Add(Ui.Text(offers.Count > 0 ? "O telefone já tocou." : "O telefone não tocou.", "story-plate bold t24 arrive"));
            }

            var row = Ui.Element("row cards");
            foreach (JobOffer offer in offers)
            {
                int club = offer.ClubId;
                Button card = CareerUi.OfferCard(app, app.Content, offer, () => Take(club), stage);
                card.AddToClassList("arrive");
                first = first ?? card;
                row.Add(card);
            }
            body.Add(row);

            // the gallery is also where a career can be ended
            Button gallery = CareerUi.Button(app, "Galeria",
                () => app.Show(new GalleryView(app, Career, () => app.Show(new OffersView(app)))), null, "offers-gallery");
            if (!sacked)
            {
                first = CareerUi.Button(app, "Ficar no clube", Stay, "btn-primary t36", "stay");
                body.Add(Ui.Element("row", first, gallery));
            }
            else
            {
                if (offers.Count == 0)
                    body.Add(History());
                body.Add(Ui.Element("row", gallery));
                first = first ?? gallery;
            }
        }

        public override void Enter()
        {
            int index = 0;
            foreach (VisualElement element in body.Query(className: "arrive").ToList())
                Fx.Enter(Motion, element, index, 0.2f * index++);
        }

        public override void Update(float dt)
        {
            stage.Tick(Motion.Time, app.Still);
            backdrop?.Tick(Motion.Time, app.Still);
        }

        public override void Dispose()
        {
            stage.Dispose();
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            app.LeaveCareer();
            return true;
        }

        private VisualElement History()
        {
            var list = Ui.Element("panel end-prizes arrive", Ui.Text("Sua carreira", "j t48"));
            foreach (SeasonRecord record in Career.State.History)
            {
                list.Add(Ui.Text(record.Year + " · " + app.Data.GetClub(record.ClubId).Name + " · " + record.Position + "º na " +
                    CareerUi.DivisionName(app.Content, record.Level), "t24 one-line"));
            }
            return list;
        }

        private void Take(int clubId)
        {
            bool over = Career.State.Phase == CareerPhase.SeasonOver;
            Career.AcceptOffer(clubId);
            if (over)
                Career.StartNextSeason();
            app.SaveCareer();
            app.ShowCareer();
        }

        private void Stay()
        {
            Career.StartNextSeason();
            app.SaveCareer();
            // who stays gets the same look at the squad as after a season with no offers
            if (Career.YearChanges.Count > 0)
                app.Show(new YearChangesView(app, app.ShowCareer));
            else
                app.ShowCareer();
        }
    }
}
