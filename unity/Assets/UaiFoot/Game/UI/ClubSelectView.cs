using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    public sealed class ClubSelectView : ScreenView
    {
        private const string AllStates = "Todos os estados";

        private sealed class Group
        {
            public string State;
            public VisualElement Header, Grid;
            public readonly List<(Button Tile, string Key)> Tiles = new List<(Button, string)>();
        }

        private readonly System.Random random = new System.Random();
        private readonly List<Group> groups = new List<Group>();
        private readonly Button[] slots = new Button[2];
        private readonly Button[] coach = new Button[3];
        private readonly Button next;
        private readonly TextField search;
        private readonly DropdownField state;
        private readonly ScrollView list;
        private int active;

        private MatchChoice Choice => app.Choice;

        public override VisualElement FirstFocus => search;

        public ClubSelectView(App app) : base(app, "ClubSelect")
        {
            slots[0] = Bind("slot-home", () => SelectSlot(0));
            slots[1] = Bind("slot-away", () => SelectSlot(1));
            coach[0] = Bind("coach-home", () => Coach(0));
            coach[1] = Bind("coach-away", () => Coach(1));
            coach[2] = Bind("coach-none", () => Coach(-1));
            Bind("back", () => app.Show(new HomeView(app)));
            Bind("random", Randomize);
            next = Bind("next", () => app.Show(new PreMatchView(app)));

            search = Get<TextField>("search");
            search.textEdition.placeholder = "Buscar clube pelo nome";
            search.RegisterValueChangedCallback(_ => Filter());
            state = Get<DropdownField>("state");
            list = Get<ScrollView>("list");
            list.mouseWheelScrollSize = 40f;
            list.RegisterCallback<FocusInEvent>(e =>
            {
                if (e.target is Button tile)
                    list.ScrollTo(tile);
            });

            BuildList();
            active = Choice.Home < 0 ? 0 : 1;
            Refresh();
        }

        private void BuildList()
        {
            var clubs = new List<Club>(app.Data.Clubs);
            clubs.Sort((a, b) =>
            {
                bool abroadA = string.IsNullOrEmpty(a.State), abroadB = string.IsNullOrEmpty(b.State);
                if (abroadA != abroadB)
                    return abroadA ? 1 : -1;
                int byState = string.CompareOrdinal(TextSearch.Fold(Ui.StateName(a.State)), TextSearch.Fold(Ui.StateName(b.State)));
                return byState != 0 ? byState : string.CompareOrdinal(TextSearch.Fold(a.Name), TextSearch.Fold(b.Name));
            });

            var choices = new List<string> { AllStates };
            Group group = null;
            foreach (Club club in clubs)
            {
                if (group == null || group.State != Ui.StateName(club.State))
                {
                    group = new Group { State = Ui.StateName(club.State), Grid = Ui.Element("grid") };
                    group.Header = Ui.Text(group.State, "state-title");
                    groups.Add(group);
                    choices.Add(group.State);
                    list.Add(group.Header);
                    list.Add(group.Grid);
                }
                Button tile = Tile(club);
                group.Grid.Add(tile);
                group.Tiles.Add((tile, TextSearch.Fold(club.Name)));
            }

            state.choices = choices;
            state.SetValueWithoutNotify(AllStates);
            state.RegisterValueChangedCallback(_ => Filter());
        }

        private Button Tile(Club club)
        {
            Button tile = Ui.Button("", () => Pick(club.Id), "club");
            var stripe = Ui.Element("club-stripe");
            stripe.style.backgroundColor = Ui.Color(club.PrimaryColor);
            var second = Ui.Element("club-stripe-2");
            second.style.backgroundColor = Ui.Color(club.SecondaryColor);
            tile.Add(stripe);
            tile.Add(second);
            tile.Add(Ui.Text(club.Name, "club-name bold"));
            tile.Add(Ui.Text(club.Strength.ToString(), "strength"));
            return tile;
        }

        private void Filter()
        {
            string text = TextSearch.Fold(search.value ?? "");
            foreach (Group group in groups)
            {
                bool wanted = state.value == AllStates || state.value == group.State;
                bool any = false;
                foreach ((Button tile, string key) in group.Tiles)
                {
                    bool shown = wanted && key.Contains(text);
                    tile.EnableInClassList("hidden", !shown);
                    any |= shown;
                }
                group.Header.EnableInClassList("hidden", !any);
                group.Grid.EnableInClassList("hidden", !any);
            }
            list.scrollOffset = Vector2.zero;
        }

        private void SelectSlot(int slot)
        {
            active = slot;
            Refresh();
        }

        private void Coach(int side)
        {
            Choice.UserSide = side;
            Refresh();
        }

        private void Set(int slot, int clubId)
        {
            if (slot == 0)
                Choice.Home = clubId;
            else
                Choice.Away = clubId;
        }

        private int Get(int slot) => slot == 0 ? Choice.Home : Choice.Away;

        private void Pick(int clubId)
        {
            app.Play("clique");
            Set(active, clubId);
            if (Get(1 - active) == clubId)
                Set(1 - active, -1);
            if (Get(1 - active) < 0)
                active = 1 - active;
            Refresh();
            if (Choice.Ready)
                next.Focus();
        }

        // Draws the opponent of whoever you coach; with nothing chosen, both clubs.
        private void Randomize()
        {
            int keep = Choice.UserSide == 1 ? 1 : 0;
            if (Get(keep) < 0)
                Set(keep, Draw(-1));
            Set(1 - keep, Draw(Get(keep)));
            Refresh();
        }

        private int Draw(int except)
        {
            int id;
            do
                id = app.Data.Clubs[random.Next(app.Data.Clubs.Count)].Id;
            while (id == except);
            return id;
        }

        private void Refresh()
        {
            for (int i = 0; i < 2; i++)
            {
                slots[i].Clear();
                slots[i].EnableInClassList("slot-active", active == i);
                string role = i == 0 ? "Mandante" : "Visitante";
                if (Get(i) < 0)
                {
                    slots[i].Add(Ui.Text(role + ": escolha na lista abaixo", "grow bold"));
                    continue;
                }
                Club club = app.Data.GetClub(Get(i));
                slots[i].Add(Ui.Crest(club));
                slots[i].Add(Ui.Element("grow",
                    Ui.Text(role, "s soft"),
                    Ui.Text(club.Name, "bold one-line"),
                    Ui.Text($"{Ui.StateName(club.State)}, força {club.Strength}", "s one-line")));
            }
            coach[0].EnableInClassList("btn-on", Choice.UserSide == 0);
            coach[1].EnableInClassList("btn-on", Choice.UserSide == 1);
            coach[2].EnableInClassList("btn-on", Choice.UserSide < 0);
            next.SetEnabled(Choice.Ready);
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            app.Show(new HomeView(app));
            return true;
        }
    }
}
