using System;
using UaiFoot.Core;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    public enum CupTab { League, National, State, Continental }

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
            foreach ((CupTab tab, Cup cup) in new[]
                { (CupTab.National, Cup.National), (CupTab.Continental, Cup.Continental), (CupTab.State, Cup.State) })
            {
                Cup kind = cup;
                if (app.Career.FindCup(kind) != null)
                    Tab(tab, CupUi.Short(kind), () => new CupView(app, kind));
            }
            return row;
        }
    }
}
