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
        private SceneView office;

        private Career Career => app.Career;
        public override VisualElement FirstFocus => first;

        public OffersView(App app) : base(app, "Offers")
        {
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Career"));
            Get<VisualElement>("ground").Add(Ui.Stripes());
            body = Get<VisualElement>("body");
            Bind("back", () => app.LeaveCareer());

            bool over = Career.State.Phase == CareerPhase.SeasonOver;
            bool sacked = !over || Career.Summary.Sacked;
            Get<Label>("title").text = sacked ? "Demitido" : "Propostas";
            IReadOnlyList<JobOffer> offers = Career.Offers;
            if (sacked)
            {
                // the club just left, while there is one to colour the office with
                Kit kit = Career.State.ClubId >= 0 ? app.Data.GetClub(Career.State.ClubId).Kits[0] : null;
                office = SeasonArt.Scene("president-sacking", kit);
                if (office != null)
                {
                    office.AddToClassList("arrive");
                    body.Add(office);
                    // the goodbye is said inside the office, so the offers stay in sight
                    VisualElement words = Farewell(offers.Count);
                    words.AddToClassList("farewell-over");
                    office.Add(words);
                }
                else
                {
                    body.Add(Farewell(offers.Count));
                }
            }

            var row = Ui.Element("row cards");
            foreach (JobOffer offer in offers)
            {
                int club = offer.ClubId;
                Button card = CareerUi.OfferCard(app, app.Content, offer, () => Take(club));
                card.AddToClassList("arrive");
                first = first ?? card;
                row.Add(card);
            }
            body.Add(row);

            if (!sacked)
            {
                first = CareerUi.Button(app, "Ficar no clube", Stay, "btn-primary t36", "stay");
                body.Add(Ui.Element("row", first));
            }
            else if (offers.Count == 0)
            {
                body.Add(History());
            }
        }

        public override void Enter()
        {
            int index = 0;
            foreach (VisualElement element in body.Query(className: "arrive").ToList())
                Fx.Enter(Motion, element, index, 0.2f * index++);
        }

        public override void Update(float dt) => office?.Tick(Motion.Time, app.Still);

        public override void Dispose() => office?.Dispose();

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            app.LeaveCareer();
            return true;
        }

        // the president behind the desk says goodbye
        private static VisualElement Farewell(int offers)
        {
            string words = offers > 0
                ? "Acabou o seu tempo aqui. Mas o telefone já tocou."
                : "Acabou o seu tempo aqui. E o telefone não tocou.";
            return Ui.Element("panel end-board arrive",
                Ui.Element("message-head",
                    SeasonArt.Portrait("presi", "Presidência", "angry", 2),
                    Ui.Element("bubble message-bubble", Ui.Text(words, "t24 message-text"))));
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
            app.ShowCareer();
        }
    }
}
