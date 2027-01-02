using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;
using Position = UaiFoot.Core.Position;

namespace UaiFoot.Game
{
    /// <summary>The player card (E03-03), a window over any career screen; Esc or "Fechar" closes it.</summary>
    public static class PlayerCard
    {
        private const int Positions = 4, SpriteScale = 10;
        private static readonly string[] Traits = { "Líder", "Esquentado", "Vaidoso", "Caseiro", "Festeiro", "Dedicado", "Calado" };
        private static readonly string[] Effects =
        {
            "Com moral alta puxa o grupo para cima; com moral baixa, para baixo.",
            "Resultado mexe em dobro com a moral dele, para os dois lados.",
            "Gol vale moral em dobro; ficar no banco também pesa em dobro.",
            "A folga vale o dobro para ele.",
            "Depois de vitória ganha moral e perde condição.",
            "O treino tático não cansa.",
            "A moral muda pela metade, mas promessa quebrada pesa mais.",
        };

        public static string TraitName(Trait trait) => Traits[(int)trait];

        public static string TraitIcon(Trait trait) => "locker/persona-" + trait.ToString().ToLowerInvariant();

        public static string PromiseText(PromiseKind kind) =>
            kind == PromiseKind.Starter ? "ser titular" : kind == PromiseKind.Place ? "jogar na posição"
            : kind == PromiseKind.Rest ? "descansar" : "renovar";

        public static void Open(App app, VisualElement root, int playerId)
        {
            Career career = app.Career;
            Player player = app.Data.GetPlayer(playerId);
            PlayerState state = career.Player(playerId);
            Club club = app.Data.GetClub(career.State.ClubId);
            Trait trait = career.TraitOf(playerId);

            Focusable back = root.focusController?.focusedElement;
            var covered = new List<VisualElement>();
            foreach (VisualElement child in root.Children())
            {
                if (child.enabledSelf)
                    covered.Add(child);
            }
            // "confirm" and the action in userData: Esc closes it before the page (CareerUi.Dismiss)
            var box = Ui.Element("pause-box confirm");
            box.styleSheets.Add(Resources.Load<StyleSheet>("UI/PlayerCardStyle"));
            void Close()
            {
                box.RemoveFromHierarchy();
                foreach (VisualElement element in covered)
                    element.SetEnabled(true);
                back?.Focus();
            }

            var stage = new ActorStage();
            var portrait = Ui.Element("card-portrait");
            Ui.Paint(portrait, club);
            Kit kit = club.Kits[0];
            SpriteActor actor = stage.Add(portrait, player.NaturalPosition == Position.Gol
                ? ActorStage.KeeperColors(0, kit, club.Kits[club.Kits.Count - 1], playerId)
                : ActorStage.Colors(kit, playerId), SpriteScale);
            actor.Play("breathe");
            box.schedule.Execute(() => stage.Tick(Time.unscaledTime, app.Still)).Every(60);
            box.RegisterCallback<DetachFromPanelEvent>(_ => stage.Dispose());

            var left = Ui.Element("card-left", portrait,
                Ui.Text("Camisa " + player.ShirtNumber + " · " + Ui.PositionName(player.NaturalPosition)
                    + " · " + career.Age(playerId) + " anos", "bold t24"),
                Ui.Element("card-trait", ApproachUi.Piece(TraitIcon(trait), 3), Ui.Text(TraitName(trait), "bold t24")),
                Ui.Text(Effects[(int)trait], "card-text"));

            if (state.Homegrown)
                left.Add(Ui.Element("card-trait", ApproachUi.Piece("club/mini-homegrown", 3), Ui.Text("Da casa", "bold t24")));

            var right = Ui.Element("card-right-side", Ui.Text("Força por posição", "j t28"));
            foreach (Position position in BestPositions(career, player))
            {
                int strength = career.StrengthAt(playerId, position);
                right.Add(Ui.Element("card-line",
                    Ui.Text(Ui.PositionName(position), "bold card-position"),
                    Ui.Meter((strength + 5) / 10),
                    Ui.Text(strength.ToString(), "bold card-number")));
            }
            right.Add(Number("Condição", state.Condition.ToString()));
            right.Add(Number("Moral", state.Morale.ToString()));
            right.Add(Ui.Text("Na temporada", "j t28 card-head"));
            right.Add(Ui.Element("card-pairs",
                Number("Jogos", state.Apps.ToString()),
                Number("Gols", state.Goals.ToString()),
                Number("Passes p/ gol", state.Assists.ToString()),
                Number("Nota média", state.RatingCount == 0 ? "s/n"
                    : Ui.Rating((state.RatingSum + state.RatingCount / 2) / state.RatingCount)),
                Number("Amarelos", state.Yellows.ToString()),
                Number("Suspensão", state.Suspended.ToString())));
            if (state.InjuredUntil > career.State.Date)
                right.Add(Ui.Text(state.OnLeave ? "De folga." : "Machucado.", "bold card-text"));
            if (MarketUi.Ready && state.ContractYear > 0)
            {
                right.Add(Ui.Text("Contrato", "j t28 card-head"));
                right.Add(Ui.Text((state.OwnerId != state.ClubId ? "Emprestado · " : "") + "Vai até o fim de " + state.ContractYear,
                    "card-text"));
                right.Add(Ui.Text("Salário: " + MarketUi.Money(state.Wage) + " por rodada", "card-text"));
            }

            var foot = Ui.Element("card-foot");
            foreach (Promise promise in career.OpenPromises)
            {
                if (promise.PlayerId == playerId)
                    foot.Add(Ui.Text($"Promessa: {PromiseText(promise.Kind)} · {promise.Done} de {promise.Needed} · "
                        + RoundsText(promise.RoundsLeft), "bold card-text"));
            }
            for (int i = career.State.Inbox.Count - 1; i >= 0; i--)
            {
                InboxItem item = career.State.Inbox[i];
                if (item.PlayerId != playerId || item.Chosen < 0)
                    continue;
                InboxText text = career.Describe(item);
                foot.Add(Ui.Text("Última conversa (" + text.Title + "): " + text.Reply, "card-text card-reply"));
                break;
            }

            Button close = CareerUi.Button(app, "Fechar", Close, "btn-primary", "card-close");
            box.Add(Ui.Element("panel card-window",
                Ui.Element("panel-bar card-title", Ui.Text(player.Name, "j t36 on-dark one-line")),
                Ui.Element("card-columns", left, right),
                foot,
                close));
            foreach (VisualElement element in covered)
                element.SetEnabled(false);
            box.userData = (Action)Close;
            root.Add(box);
            box.schedule.Execute(() => close.Focus());
        }

        /// <summary>A name that opens the card, for a screen that shows a player: CareerHomeView's spot.</summary>
        public static Button NameButton(App app, VisualElement root, int playerId)
        {
            Player player = app.Data.GetPlayer(playerId);
            Button name = CareerUi.Button(app, player.ShirtNumber + " " + CareerUi.LastName(player.Name),
                () => Open(app, root, playerId), "card-name one-line semi", "card-" + playerId);
            name.styleSheets.Add(Resources.Load<StyleSheet>("UI/PlayerCardStyle"));
            return name;
        }

        internal static string RoundsText(int rounds) => rounds == 1 ? "falta 1 rodada" : "faltam " + rounds + " rodadas";

        // the natural one first, then the strongest of the rest; the goal only for who keeps it
        private static IEnumerable<Position> BestPositions(Career career, Player player)
        {
            var positions = new List<Position>();
            foreach (Position position in (Position[])Enum.GetValues(typeof(Position)))
            {
                if ((position == Position.Gol) == (player.NaturalPosition == Position.Gol))
                    positions.Add(position);
            }
            positions.Sort((a, b) => a == player.NaturalPosition ? -1 : b == player.NaturalPosition ? 1
                : career.StrengthAt(player.Id, b).CompareTo(career.StrengthAt(player.Id, a)));
            if (positions.Count > Positions)
                positions.RemoveRange(Positions, positions.Count - Positions);
            return positions;
        }

        private static VisualElement Number(string what, string value) =>
            Ui.Element("card-line", Ui.Text(what, "card-what"), Ui.Text(value, "bold card-number"));
    }
}
