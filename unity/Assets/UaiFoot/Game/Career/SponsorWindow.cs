using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>Three offers side by side (E06-03): the brand, the pay, what it asks and the shirt with it.</summary>
    public static class SponsorWindow
    {
        public static void Open(App app, VisualElement root, Action closed)
        {
            Career career = app.Career;
            List<SponsorDeal> offers = career.State.SponsorOffers;
            if (offers.Count == 0)
                return;
            VisualElement box = MarketUi.Window(root, "sponsor", closed, out Action close);
            box.styleSheets.Add(Resources.Load<StyleSheet>("UI/SponsorStyle"));
            Label refusal = Ui.Text("", "bold one-line sponsor-refusal");
            var cards = Ui.Element("sponsor-cards");
            int left = RoundsLeft(career);
            Club club = app.Data.GetClub(career.State.ClubId);
            Button first = null;
            for (int i = 0; i < offers.Count; i++)
            {
                int index = i;
                SponsorDeal offer = offers[i];
                Brand brand = Career.Brands[offer.Brand];
                Button sign = CareerUi.Button(app, "Fechar negócio", () =>
                {
                    MarketResult result = career.SignSponsor(index);
                    if (!result.Ok)
                    {
                        app.Play("erro");
                        refusal.text = result.Message;
                        return;
                    }
                    app.Play("torcida");
                    app.SaveCareer();
                    close();
                }, "btn-primary sponsor-sign", "sponsor-sign-" + i);
                first = first ?? sign;

                var demand = Ui.Element("sponsor-demand");
                SeasonStrip icon = SeasonArt.Picture("club/mini-sponsor", 2);
                if (icon != null)
                    demand.Add(icon);
                demand.Add(Ui.Text(Career.DemandText(offer.Demand, offer.Target) + Penalty(app, offer.Kind), "sponsor-words"));

                SeasonStrip logo = SeasonArt.Picture("club/sponsor-" + brand.Art, 4);
                var card = Ui.Element("panel sponsor-card",
                    logo ?? (VisualElement)Ui.Text(brand.Name, "bold"),
                    Ui.Text(brand.Name, "bold one-line sponsor-name"),
                    Ui.Text(MarketUi.Money(offer.PerRound), "j t72 sponsor-pay"),
                    Ui.Text("por rodada", "sponsor-name"),
                    demand,
                    Ui.Text("Até o fim do ano: " + MarketUi.Money(offer.PerRound * left), "semi one-line sponsor-name"),
                    Shirt(club.Kits[0], brand),
                    sign);
                cards.Add(card);
            }
            Button later = CareerUi.Button(app, "Pensar mais um pouco", close, "sponsor-later", "sponsor-later");
            box.Add(Ui.Element("panel sponsor-panel",
                Ui.Element("sponsor-head", Ui.Text("Três propostas", "j t48"), refusal, later),
                cards));
            first?.schedule.Execute(() => first.Focus());
        }

        /// <summary>The shirt of the club with the brand on the chest.</summary>
        internal static VisualElement Shirt(Kit kit, Brand brand)
        {
            Color main = Ui.Color(kit.Shirt);
            var shirt = Ui.Element("shirt");
            foreach (string part in new[] { "shirt-sleeve shirt-left", "shirt-sleeve shirt-right", "shirt-body", "shirt-neck" })
            {
                VisualElement piece = Ui.Element(part);
                if (part != "shirt-neck")
                    piece.style.backgroundColor = main;
                shirt.Add(piece);
            }
            SeasonStrip logo = SeasonArt.Picture("club/sponsor-" + brand.Art, 2);
            if (logo != null)
            {
                logo.AddToClassList("shirt-logo");
                shirt.Add(logo);
            }
            return shirt;
        }

        private static int RoundsLeft(Career career)
        {
            int level = career.LevelOf(career.State.ClubId), left = 0;
            if (level == 0)
                return 0;
            foreach (Fixture f in career.State.Divisions[level - 1].Fixtures)
            {
                if (!f.Played && (f.Home == career.State.ClubId || f.Away == career.State.ClubId))
                    left++;
            }
            return left;
        }

        private static string Penalty(App app, SponsorKind kind)
        {
            ClubRules rules = app.Content.ClubRules;
            if (kind == SponsorKind.Goal)
                return " Se falhar, paga " + (rules.MissedPayPercent == 50 ? "a metade." : rules.MissedPayPercent + "%.");
            return kind == SponsorKind.Bold ? " Se falhar, vai embora e a diretoria cobra." : "";
        }
    }
}
