using System;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    public enum SquadTab { Team, Approach, LockerRoom }

    /// <summary>The three pages of "Elenco e tática": one item of the menu, three tabs.</summary>
    public static class SquadTabs
    {
        private static readonly string[] Names = { "Time", "Jeito de jogar", "Vestiário" };
        private static readonly string[] Ids = { "tab-team", "tab-approach", "tab-locker" };

        /// <param name="leaving">A page with unfinished changes asks before running what it gets.</param>
        public static VisualElement Build(App app, SquadTab current, Action<Action> leaving)
        {
            var tabs = Ui.Element("tabs squad-tabs");
            for (int i = 0; i < Names.Length; i++)
            {
                var tab = (SquadTab)i;
                Button button = CareerUi.Button(app, Names[i], () =>
                {
                    if (tab != current)
                        leaving(() => app.Show(Page(app, tab)));
                }, tab == current ? "tab tab-on j t28" : "tab j t28", Ids[i]);
                button.style.width = 240;
                button.style.height = button.style.minHeight = 48;
                tabs.Add(button);
            }
            return tabs;
        }

        private static ScreenView Page(App app, SquadTab tab)
        {
            if (tab == SquadTab.Approach)
                return new ApproachView(app);
            if (tab == SquadTab.LockerRoom)
                return new LockerRoomView(app);
            return new SquadView(app);
        }
    }
}
