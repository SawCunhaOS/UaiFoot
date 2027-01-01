using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    public sealed class PreMatchView : ScreenView
    {
        private readonly Button start;
        private FriendlyMatch match;

        private MatchChoice Choice => app.Choice;

        public override VisualElement FirstFocus => start;

        public PreMatchView(App app) : base(app, "PreMatch")
        {
            Bind("back", () => app.Show(new ClubSelectView(app)));
            start = Bind("start", () => app.Show(new MatchScreen(app, match)));

            var knockout = Get<Toggle>("knockout");
            knockout.SetValueWithoutNotify(Choice.Knockout);
            knockout.RegisterValueChangedCallback(e =>
            {
                Choice.Knockout = e.newValue;
                Create();
            });
            Create();
            Draw();
        }

        private void Create() =>
            match = new FriendlyMatch(app.Data, Choice.Home, Choice.Away, Choice.Seed, Choice.UserSide, Choice.Knockout);

        private void Draw()
        {
            VisualElement pitch = Get<VisualElement>("pitch");
            pitch.Add(Ui.Element("mini-line"));
            for (int side = 0; side < 2; side++)
            {
                Club club = app.Data.GetClub(side == 0 ? Choice.Home : Choice.Away);
                Kit kit = club.Kits[match.KitIndex(side)];
                IReadOnlyList<PitchPlayer> eleven = match.OnPitch(side);

                DrawHeader(Get<VisualElement>(side == 0 ? "head-home" : "head-away"), club, kit, side);
                var squad = Get<ScrollView>(side == 0 ? "squad-home" : "squad-away");
                for (int i = 0; i < eleven.Count; i++)
                {
                    Player player = app.Data.GetPlayer(eleven[i].PlayerId);
                    squad.Add(Ui.Element("squad-line",
                        Ui.Text(player.ShirtNumber.ToString(), "num"),
                        Ui.Text(Ui.PositionName(eleven[i].Position), "pos"),
                        Ui.Text(player.Name, "squad-name one-line"),
                        Ui.Text(player.Strength.ToString(), "squad-value bold")));
                    pitch.Add(Marker(player, eleven[i], side, kit));
                }
            }
        }

        private void DrawHeader(VisualElement head, Club club, Kit kit, int side)
        {
            var info = Ui.Element("grow",
                Ui.Text(club.Name, "title one-line"),
                Ui.Text($"Força {club.Strength}. Técnico: {club.CoachName}", "s one-line"),
                Ui.Text(side == 0 ? "Em casa: " + club.StadiumName : "Visitante", "s soft one-line"));
            var swatches = Ui.Element("row", Swatch(kit.Shirt), Swatch(kit.Shorts), Swatch(kit.Socks));
            if (Choice.UserSide == side)
                swatches.Add(Ui.Text("Você comanda", "s bold"));
            info.Add(swatches);
            head.Add(Ui.Crest(club));
            head.Add(info);
        }

        private static VisualElement Swatch(string hex)
        {
            var swatch = new VisualElement();
            swatch.style.width = 34f;
            swatch.style.height = 16f;
            swatch.style.marginRight = 6f;
            swatch.style.backgroundColor = Ui.Color(hex);
            swatch.style.borderTopWidth = swatch.style.borderBottomWidth = 2f;
            swatch.style.borderLeftWidth = swatch.style.borderRightWidth = 2f;
            Ui.Border(swatch, Ui.Color("#2a1e18"));
            return swatch;
        }

        // Home defends the left half and away the right one, both facing the middle.
        private static VisualElement Marker(Player player, PitchPlayer slot, int side, Kit kit)
        {
            bool keeper = slot.Row < 0;
            float depth = keeper ? 4f : 10f + slot.Row * 7f;
            float lane = keeper ? 50f : 10f + slot.Col * 20f;
            float x = side == 0 ? depth : 100f - depth;
            float y = side == 0 ? lane : 100f - lane;

            Color shirt = Ui.Color(kit.Shirt);
            var circle = Ui.Element("mini-shirt");
            circle.style.backgroundColor = shirt;
            Ui.Border(circle, Ui.Color(kit.Shorts));
            var number = Ui.Text(player.ShirtNumber.ToString());
            number.style.color = Ui.On(shirt);
            circle.Add(number);

            // numbers only: the names are in the lists beside the pitch
            var marker = Ui.Element("mini-player", circle);
            marker.style.left = Length.Percent(x);
            marker.style.top = Length.Percent(y);
            return marker;
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            app.Show(new ClubSelectView(app));
            return true;
        }
    }
}
