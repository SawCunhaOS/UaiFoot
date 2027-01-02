using System;
using UaiFoot.Core;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    public enum CupTab { League, National, State }

    /// <summary>"Competições": the league and the cups of the year. A cup that is not played has no tab.</summary>
    public static class CupTabs
    {
        public static VisualElement Build(App app, CupTab current)
        {
            var row = Ui.Element("tabs cup-tabs");
            void Tab(CupTab tab, string text, Func<ScreenView> open)
            {
                Button button = CareerUi.Button(app, text, () =>
                {
                    if (tab != current)
                        app.Show(open());
                }, tab == current ? "tab tab-on" : "tab", "cup-tab-" + tab.ToString().ToLowerInvariant());
                row.Add(button);
            }
            Tab(CupTab.League, "Série", () => new LeagueView(app));
            if (app.Career.FindCup(Cup.National) != null)
                Tab(CupTab.National, "Copa", () => new CupView(app, Cup.National));
            if (app.Career.FindCup(Cup.State) != null)
                Tab(CupTab.State, "Estadual", () => new CupView(app, Cup.State));
            return row;
        }
    }
}
