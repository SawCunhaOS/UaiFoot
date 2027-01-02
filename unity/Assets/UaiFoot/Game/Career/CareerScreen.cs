using System;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    public enum CareerPage { Home, Inbox, Squad, League, Club = 5 }

    /// <summary>The frame of the career: menu, top bar and the "salvo" sign. A page fills the middle.</summary>
    public abstract class CareerScreen : ScreenView
    {
        private const float SavedTime = 1f, FailedTime = 3f;

        private readonly CareerPage page;
        private readonly VisualElement side, top, actions;
        private readonly Label saved;
        private Button current;

        protected Career Career => app.Career;
        protected VisualElement Content { get; }
        /// <summary>The page's buttons in the top bar.</summary>
        protected VisualElement Actions => actions;
        protected Club MyClub => app.Data.GetClub(Career.State.ClubId);
        public override VisualElement FirstFocus => current;

        protected CareerScreen(App app, CareerPage page, string layout) : base(app, "CareerFrame")
        {
            this.page = page;
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Career"));
            Get<VisualElement>("ground").Add(Ui.Stripes());
            side = Get<VisualElement>("side");
            top = Get<VisualElement>("top");
            Content = Get<VisualElement>("content");
            var asset = Resources.Load<VisualTreeAsset>("UI/" + layout);
            if (asset == null)
                Debug.LogError("UaiFoot: missing layout Resources/UI/" + layout);
            else
            {
                asset.CloneTree(Content);
                PixelType.WatchAll(Content);
                Content.Query<ScrollView>().ForEach(view => view.horizontalScrollerVisibility = ScrollerVisibility.Hidden);
            }
            actions = Ui.Element("top-actions");
            saved = Ui.Text("", "badge bold saved hidden");
            Root.Add(saved);
            RefreshFrame();
        }

        /// <summary>After any change of state.</summary>
        protected void RefreshFrame()
        {
            side.Clear();
            side.Add(Ui.Text("UaiFoot", "n t72 on-dark side-title"));
            side.Add(Ui.Text("Temporada " + Career.State.Year, "on-dark side-season"));
            int open = Career.State.Phase == CareerPhase.Unemployed ? 0 : Career.OpenDecisions.Count;
            Item("nav-home", "Início", "home", page == CareerPage.Home, () => app.ShowCareer());
            Item("nav-inbox", "Caixa de entrada", "inbox", page == CareerPage.Inbox, () => app.Show(new InboxView(app)),
                open > 0 ? open.ToString() : null);
            Item("nav-squad", "Elenco e tática", "squad", page == CareerPage.Squad, () => app.Show(new SquadView(app)));
            if (MarketUi.Ready)
                Item("nav-market", "Mercado", "transfers", page == MarketUi.Page, () => app.Show(new MarketView(app)),
                    Career.OpenBids?.Count > 0 ? Career.OpenBids.Count.ToString() : null);
            if (ClubView.Exists(app))
                Item("nav-club", "Meu clube", "club", page == CareerPage.Club, () => app.Show(new ClubView(app)));
            Item("nav-league", "Competições", "trophy", page == CareerPage.League, () => app.Show(new LeagueView(app)));
            Item("nav-gallery", "Galeria", "camera", false,
                () => app.Show(new GalleryView(app, app.Career, () => app.ShowCareer())));
            Item("nav-settings", "Configurações", "settings", false, () => app.Push(new SettingsView(app)));
            side.Add(Ui.Element("grow"));
            Item("nav-save", "Salvar", "save", false, () => app.SaveCareer());
            Item("nav-exit", "Sair", "exit", false, () => app.LeaveCareer());

            top.Clear();
            Club club = MyClub;
            top.Add(Ui.Crest(club, 3));
            Label plate = Ui.NamePlate(club, "j t36 top-club");
            top.Add(plate);
            SeasonStrip me = SeasonArt.Picture("portrait/coach-" + CoachFace.Of(Career.State) + "-neutral", 1);
            if (me != null)
            {
                me.AddToClassList("top-coach");
                top.Add(me);
            }
            top.Add(Ui.Element("top-date",
                Ui.Text(CareerUi.Date(Career.State.Date), "bold t24 on-dark one-line"),
                Ui.Text("Téc. " + Career.State.CoachName.Replace("Téc. ", ""), "on-dark one-line")));
            if (MarketUi.Ready)
                top.Add(MarketUi.CashBadge(app));
            top.Add(actions);
        }

        private void Item(string name, string text, string icon, bool on, Action click, string badge = null)
        {
            Button item = CareerUi.Holder(app, () =>
            {
                // saving and the settings leave the page where it is
                if (name == "nav-save" || name == "nav-settings")
                    click();
                else if (!on)
                    Leaving(click);
            }, on ? "btn side-item btn-on" : "btn side-item",
                Art.Icon(icon, on ? Ui.Cream : Ui.Ivory),
                Ui.Text(text, on ? "j t28 side-text side-text-on one-line" : "j t28 side-text on-dark one-line"));
            item.name = name;
            if (badge != null)
                item.Add(Ui.Text(badge, "badge bold side-badge"));
            side.Add(item);
            if (on)
                current = item;
        }

        /// <summary>A page with unfinished changes asks before running this.</summary>
        protected virtual void Leaving(Action go) => go();

        /// <summary>Rebuilds part of the page without losing where the keyboard was.</summary>
        protected void KeepFocus(Action rebuild)
        {
            string name = (Root.focusController?.focusedElement as VisualElement)?.name;
            rebuild();
            if (string.IsNullOrEmpty(name))
                return;
            Root.schedule.Execute(() => Root.Q<VisualElement>(name)?.Focus());
        }

        public override void Update(float dt)
        {
            float since = Time.unscaledTime - app.SavedAt;
            bool show = since < (app.SaveFailed ? FailedTime : SavedTime);
            saved.EnableInClassList("hidden", !show);
            if (show)
                saved.text = app.SaveFailed ? "Não foi possível salvar" : "Salvo";
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            if (CareerUi.Dismiss(Root))
                return true;
            // the pages go back to Home, Home to the title screen
            if (page == CareerPage.Home)
                Leaving(() => app.LeaveCareer());
            else
                Leaving(() => app.ShowCareer());
            return true;
        }
    }
}
