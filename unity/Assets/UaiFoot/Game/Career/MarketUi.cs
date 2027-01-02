using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;
using Position = UaiFoot.Core.Position;

namespace UaiFoot.Game
{
    public enum MarketTab { Search, Deals, Contracts }

    /// <summary>Words and small pieces shared by the market screens.</summary>
    public static class MarketUi
    {
        /// <summary>The market's place in the career menu. Not a name of CareerPage so the frame needs only its one line.</summary>
        public const CareerPage Page = (CareerPage)4;

        private const int NewsMost = 3;

        /// <summary>One switch for every market entry.</summary>
        public static readonly bool Ready = true;

        /// <summary>"R$ 240 mil", "R$ 1,2 mi", "-R$ 30 mil". The only way money is written.</summary>
        public static string Money(int thousand)
        {
            long value = Math.Abs((long)thousand);
            string sign = thousand < 0 ? "-" : "";
            if (value < 1000)
                return sign + (value == 0 ? "R$ 0" : "R$ " + value + " mil");
            // cut, never rounded up: nobody is shown more than there is
            long tenths = value / 100;
            return sign + "R$ " + tenths / 10 + (tenths % 10 == 0 ? "" : "," + tenths % 10) + " mi";
        }

        public static string Hint(GrowthHint hint) =>
            hint == GrowthHint.Growing ? "pode crescer" : hint == GrowthHint.Falling ? "na descida" : "no auge";

        /// <summary>His strength against my man of the same position.</summary>
        public static string Compare(int difference, string mine) =>
            mine == null ? "Você não tem ninguém na posição"
            : difference == 0 ? "Igual a " + mine
            : Math.Abs(difference) + (difference > 0 ? " a mais que " : " a menos que ") + mine;

        /// <summary>The man of mine to compare with: the starter of that position, else the best of the squad in it; -1 none.</summary>
        public static int Rival(Career career, int playerId)
        {
            Position position = career.Data.GetPlayer(playerId).NaturalPosition;
            var starters = new HashSet<int>();
            foreach (SlotChoice slot in career.State.Lineup?.Starters ?? Array.Empty<SlotChoice>())
                starters.Add(slot.PlayerId);
            int found = -1;
            bool starts = false;
            foreach (int id in career.Squad(career.State.ClubId))
            {
                if (id == playerId || career.Data.GetPlayer(id).NaturalPosition != position)
                    continue;
                bool starter = starters.Contains(id);
                if (found < 0 || (starter && !starts)
                    || (starter == starts && career.StrengthOf(id) > career.StrengthOf(found)))
                {
                    found = id;
                    starts = starter;
                }
            }
            return found;
        }

        /// <summary>Who else of mine plays there, best first.</summary>
        public static List<int> Others(Career career, int playerId)
        {
            Position position = career.Data.GetPlayer(playerId).NaturalPosition;
            var others = new List<int>();
            foreach (int id in career.Squad(career.State.ClubId))
            {
                if (id != playerId && career.Data.GetPlayer(id).NaturalPosition == position)
                    others.Add(id);
            }
            others.Sort((a, b) => career.StrengthOf(b).CompareTo(career.StrengthOf(a)));
            return others;
        }

        /// <summary>A "no" that was heard closes the door for some days; a lack of money does not.</summary>
        public static bool DoorClosed(Career career, int playerId) =>
            career.State.Doors != null && career.State.Doors.Exists(d => d.PlayerId == playerId && d.Until > career.State.Date);

        public static int ValueOf(SeasonContent content, Career career, int playerId)
        {
            if (content.Market == null)
                return 0;
            PlayerState state = Array.Find(career.State.Players, p => p.Id == playerId);
            bool last = state != null && state.ContractYear <= career.State.Year;
            return MarketMath.Value(content.Market, career.StrengthOf(playerId), career.Age(playerId), last);
        }

        public static string ClubName(FriendlyData data, int clubId) => clubId < 0 ? "Sem clube" : data.GetClub(clubId).Name;

        /// <summary>Up to three deals of the season for the paper, mine first, newest first (docs/design/market.md).</summary>
        public static List<string> NewsLines(Career career)
        {
            var lines = new List<string>();
            int mine = career.State.ClubId;
            for (int pass = 0; pass < 2; pass++)
            {
                for (int i = (career.State.Deals?.Count ?? 0) - 1; i >= 0 && lines.Count < NewsMost; i--)
                {
                    Deal deal = career.State.Deals[i];
                    bool own = deal.From == mine || deal.To == mine;
                    if (own != (pass == 0))
                        continue;
                    string words = DealWords(career.Data, deal, career.NameOf(deal.PlayerId));
                    if (words != null)
                        lines.Add(words);
                }
            }
            return lines;
        }

        /// <summary>One deal in a sentence; null for what is not news (renewals and the turn of the year).</summary>
        public static string DealWords(FriendlyData data, Deal deal, string player)
        {
            switch (deal.Kind)
            {
                case DealKind.Transfer:
                    return player + " vai do " + ClubName(data, deal.From) + " para o " + ClubName(data, deal.To)
                        + " por " + Money(deal.Price) + ".";
                case DealKind.Loan:
                    return player + " vai emprestado para o " + ClubName(data, deal.To) + ".";
                case DealKind.Free:
                    return ClubName(data, deal.To) + " contrata " + player + ", que estava livre.";
                case DealKind.Release:
                    return ClubName(data, deal.From) + " dispensa " + player + ".";
                default:
                    return null;
            }
        }

        public static void Style(VisualElement element) =>
            element.styleSheets.Add(Resources.Load<StyleSheet>("UI/MarketStyle"));

        public static VisualElement Tabs(App app, MarketTab current)
        {
            var row = Ui.Element("tabs market-tabs");
            void Tab(MarketTab tab, string text, Func<ScreenView> open)
            {
                Button button = CareerUi.Button(app, text, () =>
                {
                    if (tab != current)
                        app.Show(open());
                }, tab == current ? "tab tab-on" : "tab", "market-tab-" + tab.ToString().ToLowerInvariant());
                row.Add(button);
            }
            Tab(MarketTab.Search, "Buscar", () => new MarketView(app));
            Tab(MarketTab.Deals, "Meus negócios", () => new MarketView(app, -1, MarketTab.Deals));
            Tab(MarketTab.Contracts, "Contratos", () => new ContractsView(app));
            return row;
        }

        /// <summary>The cash for the top bar: yellow when short, red with an icon when below zero.</summary>
        public static VisualElement CashBadge(App app)
        {
            Career career = app.Career;
            if (app.Content?.Market == null || career.State.ClubId < 0)
                return Ui.Element("missing-art");
            int cash = career.Cash;
            bool low = cash < app.Content.Market.LowCashRounds * career.WageBill(career.State.ClubId);
            var badge = Ui.Element("top-cash", Ui.Text("Caixa " + Money(cash), "badge bold"));
            Style(badge);
            badge.EnableInClassList("cash-low", cash >= 0 && low);
            badge.EnableInClassList("cash-red", cash < 0);
            if (cash < 0)
                badge.Insert(0, Art.Icon("warning", Ui.Ivory));
            return badge;
        }

        /// <summary>The window's clock for the home page, in its last days (E04-06); null the rest of the year.</summary>
        public static VisualElement LastDayClock(App app)
        {
            if (app.Content?.Market == null)
                return null;
            WindowInfo window = app.Career.Window;
            if (!window.Open || window.DaysLeft > app.Content.Market.LastDays)
                return null;
            var box = Ui.Element("last-day");
            Style(box);
            // 48x48 art: at one panel px each it fits the line of the home card's button
            SeasonStrip clock = SeasonArt.Picture("market/clock", 1);
            if (clock != null)
            {
                box.Add(clock);
                if (!app.Still)
                    clock.schedule.Execute(() => clock.Loop(Time.unscaledTime)).Every(100);
            }
            box.Add(Ui.Text(window.DaysLeft <= 1 ? "Janela: hoje" : "Janela: " + window.DaysLeft + " dias", "badge bold"));
            return box;
        }

        public static string DaysLeft(int days) =>
            days <= 1 ? "Último dia da janela" : "Faltam " + days + " dias da janela";

        /// <summary>
        /// A window over the page: the rest cannot be pressed, Esc closes it (CareerUi.Dismiss finds it) and the focus
        /// goes back. Returns the box; <paramref name="close"/> takes it away.
        /// </summary>
        public static VisualElement Window(VisualElement root, string classes, Action closed, out Action close)
        {
            var back = root.focusController?.focusedElement as VisualElement;
            string name = back?.name;
            var covered = new List<VisualElement>(root.Children());
            var box = Ui.Element("confirm market-window " + classes);
            Style(box);
            bool gone = false;
            void Close()
            {
                if (gone)
                    return;
                gone = true;
                box.RemoveFromHierarchy();
                foreach (VisualElement element in covered)
                    element.SetEnabled(true);
                // the page may be rebuilt by what follows: the focus is found again by name
                closed?.Invoke();
                VisualElement target = back?.panel != null ? back : string.IsNullOrEmpty(name) ? null : root.Q(name);
                target?.Focus();
            }
            foreach (VisualElement element in covered)
                element.SetEnabled(false);
            box.userData = (Action)Close;
            root.Add(box);
            close = Close;
            return box;
        }
    }
}
