using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The plaques of the works of your time (E06-06); they also hang in the gallery.</summary>
    public static class PlaqueWindow
    {
        public static void Open(App app, VisualElement root)
        {
            Career career = app.Career;
            VisualElement box = MarketUi.Window(root, "plaque", null, out Action close);
            box.styleSheets.Add(Resources.Load<StyleSheet>("UI/SponsorStyle"));
            var list = new ScrollView { horizontalScrollerVisibility = ScrollerVisibility.Hidden };
            list.AddToClassList("plaque-list");
            ClubBook book = career.Book;
            foreach (VisualElement plaque in Plates(career, book, null))
                list.Add(plaque);
            Button back = CareerUi.Button(app, "Voltar", close, "btn-primary", "plaque-close");
            Button gallery = CareerUi.Button(app, "Ver na galeria", () =>
            {
                close();
                app.Show(new GalleryView(app, career, () => app.Show(new ClubView(app)), GalleryTab.Club));
            }, null, "plaque-gallery");
            box.Add(Ui.Element("panel plaque-panel",
                Ui.Text("Placas do clube", "j t48"), list, Ui.Element("row", gallery, back)));
            back.schedule.Execute(() => back.Focus());
        }

        /// <summary>One plate for each work delivered, and a last one when nothing else fits.</summary>
        internal static List<VisualElement> Plates(Career career, ClubBook book, Predicate<Plaque> which)
        {
            var plates = new List<VisualElement>();
            if (book == null)
                return plates;
            foreach (Plaque plaque in book.Plaques)
            {
                if (which != null && !which(plaque))
                    continue;
                var plate = Ui.Element("plaque",
                    Ui.Text(ClubView.WorkName(plaque.Work) + " · nível " + plaque.Level + " · " + plaque.Year, "bold t24 plaque-words"),
                    Ui.Text("Obra do tempo de " + career.State.CoachName.Replace("Téc. ", ""), "plaque-words"));
                SeasonStrip icon = SeasonArt.Picture("club/mini-" + plaque.Work.ToString().ToLowerInvariant(), Art.Pixel);
                if (icon != null)
                    plate.Insert(0, icon);
                plates.Add(plate);
            }
            if (Array.TrueForAll(book.Levels, level => level >= ClubRules.MaxLevel))
                plates.Add(Ui.Element("plaque", Ui.Text("Aqui não cabe mais nada", "bold t24 plaque-words")));
            return plates;
        }
    }
}
