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
        private const int Preview = 3;
        private const float WalkTime = 0.6f, FeetY = 168f;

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
        private readonly Shine shine;
        private int active;

        private readonly ActorStage stage = new ActorStage();
        private readonly VisualElement[] slotInfo = new VisualElement[2];
        private readonly VisualElement[] slotGrass = new VisualElement[2];
        private readonly SpriteActor[,] walkers = new SpriteActor[2, Preview];
        private readonly int[] walked = { -1, -1 };
        private bool entered;

        private MatchChoice Choice => app.Choice;

        public override VisualElement FirstFocus => search;

        public ClubSelectView(App app) : base(app, "ClubSelect")
        {
            Get<VisualElement>("ground").Add(Ui.Stripes());
            slots[0] = Bind("slot-home", () => SelectSlot(0));
            slots[1] = Bind("slot-away", () => SelectSlot(1));
            coach[0] = Bind("coach-home", () => Coach(0));
            coach[1] = Bind("coach-away", () => Coach(1));
            coach[2] = Bind("coach-none", () => Coach(-1));
            foreach (Button choice in coach)
                Ui.Markable(choice);
            Bind("back", () => app.Show(new HomeView(app)));
            Bind("random", Randomize);
            next = Bind("next", () => app.Show(new PreMatchView(app)));
            shine = new Shine(next);

            for (int i = 0; i < 2; i++)
            {
                slotInfo[i] = Ui.Element("slot-info");
                VisualElement turf = Art.Tiled("grass-band");
                turf.AddToClassList("slot-turf");
                slotGrass[i] = Ui.Element("slot-grass", turf);
                slotInfo[i].pickingMode = slotGrass[i].pickingMode = PickingMode.Ignore;
                slots[i].Add(slotInfo[i]);
                slots[i].Add(slotGrass[i]);
                for (int n = 0; n < Preview; n++)
                    walkers[i, n] = stage.Add(slotGrass[i], new KitColors());
            }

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
                    group.Header = Ui.Text(group.State, "state-title j t36");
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
            tile.Add(Ui.Crest(club, 2));
            tile.Add(Ui.Text(club.Name, "club-name semi one-line"));
            tile.Add(Ui.Text(club.Strength.ToString(), "strength n t48"));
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
                VisualElement info = slotInfo[i];
                info.Clear();
                slots[i].EnableInClassList("slot-active", active == i);
                string role = i == 0 ? "Mandante" : "Visitante";
                slotGrass[i].EnableInClassList("hidden", Get(i) < 0);
                if (Get(i) < 0)
                {
                    info.Add(Ui.Element("slot-text",
                        Ui.Text(role, "j t36"),
                        Ui.Text("Escolha na lista abaixo", "bold t24")));
                    continue;
                }
                Club club = app.Data.GetClub(Get(i));
                info.Add(Ui.Crest(club, 4));
                info.Add(Ui.Element("slot-text",
                    Ui.Text(Choice.UserSide == i ? role + " · você" : role, "bold"),
                    Ui.NamePlate(club, "j t36"),
                    Ui.Text($"{Ui.StateName(club.State)}, força {club.Strength}", "one-line"),
                    Ui.Meter(Mathf.RoundToInt(club.Strength / 10f))));
            }
            DressWalkers();
            coach[0].EnableInClassList("btn-on", Choice.UserSide == 0);
            coach[1].EnableInClassList("btn-on", Choice.UserSide == 1);
            coach[2].EnableInClassList("btn-on", Choice.UserSide < 0);
            next.SetEnabled(Choice.Ready);
        }

        // The chosen clubs' players, in the kits they will wear, walk in.
        private void DressWalkers()
        {
            KitChoice.Picked picked = default;
            if (Choice.Ready)
                picked = KitChoice.Pick(app.Data.GetClub(Choice.Home).Kits, app.Data.GetClub(Choice.Away).Kits);
            for (int side = 0; side < 2; side++)
            {
                if (Get(side) < 0)
                {
                    walked[side] = -1;
                    continue;
                }
                Club club = app.Data.GetClub(Get(side));
                Kit kit = club.Kits[side == 0 ? picked.Home : picked.Away];
                IReadOnlyList<Starter> starters = club.DefaultLineup.Starters;
                for (int n = 0; n < Preview; n++)
                {
                    // the captain's side of the sheet: one from each end and one from the middle
                    int id = starters[Math.Min(starters.Count - 1, n * 5)].PlayerId;
                    stage.Dress(walkers[side, n], ActorStage.Colors(kit, id));
                }
                if (walked[side] != club.Id && entered)
                    Walk(side);
                if (entered)
                    walked[side] = club.Id;
            }
        }

        private void Walk(int side)
        {
            for (int n = 0; n < Preview; n++)
            {
                SpriteActor walker = walkers[side, n];
                float target = 64f + n * 100f;
                walker.Play("walk");
                Motion.Tween(WalkTime, t => walker.Place(Motion.Snap(Mathf.Lerp(target - 360f, target, t)), FeetY),
                    Motion.Stagger(n, 0.08f), () => walker.Play("breathe"));
            }
        }

        public override void Enter()
        {
            entered = true;
            for (int side = 0; side < 2; side++)
            {
                for (int n = 0; n < Preview; n++)
                    walkers[side, n].Place(64f + n * 100f, FeetY);
            }
            DressWalkers();
            Fx.Enter(Motion, slots[0], 0);
            Fx.Enter(Motion, slots[1], 1);
            Fx.Enter(Motion, Get<VisualElement>("filters"), 2);
            Fx.Enter(Motion, Get<VisualElement>("list-panel"), 3);
        }

        public override void Update(float dt)
        {
            stage.Tick(Motion.Time, app.Still);
            shine.Update(Motion.Time, app.Still);
        }

        public override void Dispose() => stage.Dispose();

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            app.Show(new HomeView(app));
            return true;
        }
    }
}
