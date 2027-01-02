using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;
using Position = UaiFoot.Core.Position;

namespace UaiFoot.Game
{
    /// <summary>Who plays and where: pitch and bench on the left, the whole squad on the right. Two taps swap.</summary>
    public sealed class SquadView : CareerScreen
    {
        private readonly SquadEditor editor;
        private readonly IReadOnlyList<int> squad;
        private readonly VisualElement tools, pitch, bench, list, hint;
        private int picked;
        private string message;
        // the two who have just changed places flash in
        private int swappedA = -1, swappedB = -1;
        private Button confirm;
        // the warning about a broken promise is given once
        private bool warned;
        private readonly ActorStage stage = new ActorStage();
        // one sprite for each player of the pitch, moved from card to card
        private readonly Dictionary<int, SpriteActor> sprites = new Dictionary<int, SpriteActor>();

        public override VisualElement FirstFocus => Root.Q<Button>(picked >= 0 ? "row-" + picked : "best") ?? base.FirstFocus;

        public SquadView(App app, int playerId = -1) : base(app, CareerPage.Squad, "Squad")
        {
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/SquadStyle"));
            squad = app.Content.Squad(Career.State.ClubId);
            editor = new SquadEditor(new CareerSquadRules(Career), squad, Career.State.Lineup);
            picked = playerId;
            tools = Get<VisualElement>("tools");
            pitch = Get<VisualElement>("pitch");
            bench = Get<VisualElement>("bench");
            list = Get<ScrollView>("list");
            hint = Get<VisualElement>("hint");
            confirm = CareerUi.Button(app, "Confirmar", Confirm, "btn-primary", "confirm");
            Actions.Add(confirm);
            Content.Insert(0, SquadTabs.Build(app, SquadTab.Team, Leaving));
            Build();
        }

        public override void Enter()
        {
            Fx.Enter(Motion, Get<VisualElement>("field-panel"), 0);
            Fx.Enter(Motion, Get<VisualElement>("list-panel"), 1);
        }

        protected override void Leaving(System.Action go)
        {
            if (editor.Changed)
                CareerUi.Confirm(app, Root, "A escalação mudou e não foi confirmada.", "Sair sem salvar", go);
            else
                go();
        }

        private void Build()
        {
            BuildTools();
            BuildPitch();
            BuildList();
            BuildHint();
            confirm.SetEnabled(editor.Changed);
        }

        private void Change()
        {
            // another eleven gets its own warning
            warned = false;
            KeepFocus(Build);
        }

        private void BuildTools()
        {
            tools.Clear();
            var shapes = Ui.Element("tool-row formations", Ui.Text("Formação", "bold tool-name"));
            foreach (string name in Career.Formations)
            {
                string formation = name;
                Button button = CareerUi.Button(app, name, () =>
                {
                    editor.SetFormation(formation);
                    Change();
                }, "tool plain", "formation-" + name);
                button.EnableInClassList("btn-on", name == editor.Formation);
                shapes.Add(button);
            }
            var postures = Ui.Element("tool-row", Ui.Text("Postura", "bold tool-name"));
            foreach (Posture value in (Posture[])System.Enum.GetValues(typeof(Posture)))
            {
                Posture posture = value;
                Button button = CareerUi.Button(app, Ui.PostureName(value), () =>
                {
                    editor.SetPosture(posture);
                    Change();
                }, "tool plain", "posture-" + (int)value);
                button.EnableInClassList("btn-on", value == editor.Posture);
                postures.Add(button);
            }
            postures.Add(CareerUi.Button(app, "Escalar melhor time", () =>
            {
                editor.Best();
                picked = -1;
                message = null;
                Change();
            }, "tool plain", "best"));
            tools.Add(shapes);
            tools.Add(postures);
        }

        private void BuildPitch()
        {
            pitch.Clear();
            foreach (string part in new[] { "turf-line", "turf-circle", "turf-box" })
                pitch.Add(Ui.Element(part));
            for (int i = 0; i < editor.Starters.Count; i++)
            {
                SlotChoice slot = editor.Starters[i];
                Button card = Card(slot.PlayerId, editor.PositionOf(i), "slot-card-pitch", "pitch-");
                // own goal at the bottom; row 0 is nearest to it
                float x = slot.Row < 0 ? 2 : slot.Col;
                card.style.left = Length.Percent(x * 20f);
                // the keeper's man stands clear of the row in front
                card.style.bottom = Length.Percent(slot.Row < 0 ? 0f : 23f + slot.Row * 10.5f);
                card.Insert(0, Sprite(slot.PlayerId, slot.Row < 0));
                pitch.Add(card);
            }
            bench.Clear();
            foreach (int id in editor.Bench)
                bench.Add(Card(id, app.Data.GetPlayer(id).NaturalPosition, "slot-card-bench", "bench-"));
        }

        private SpriteActor Sprite(int id, bool goal)
        {
            if (sprites.TryGetValue(id, out SpriteActor actor))
                return actor;
            Club club = MyClub;
            Kit kit = club.Kits[0];
            KitColors colors = goal ? ActorStage.KeeperColors(0, kit, club.Kits[club.Kits.Count - 1], id) : ActorStage.Colors(kit, id);
            var holder = new VisualElement();
            actor = stage.Add(holder, colors, 2);
            actor.Offset = id % 7 * 0.23f;
            return sprites[id] = actor;
        }

        public override void Update(float dt)
        {
            base.Update(dt);
            stage.Tick(Motion.Time, app.Still);
        }

        public override void Dispose() => stage.Dispose();

        private Button Card(int id, Position position, string classes, string prefix)
        {
            Player player = app.Data.GetPlayer(id);
            bool available = Career.IsAvailable(id);
            string state = available ? "" : " · fora";
            Button card = CareerUi.Holder(app, () => Pick(id), "btn pitch-card " + classes,
                Ui.Text(player.ShirtNumber + " " + CareerUi.LastName(player.Name), "bold one-line pitch-plate"),
                Ui.Text(Ui.PositionName(position) + " " + Career.StrengthAt(id, position) + state, "one-line pitch-plate"));
            card.name = prefix + id;
            card.EnableInClassList("picked", id == picked);
            card.EnableInClassList("unavailable", !available);
            if (!available)
            {
                Image warning = Art.Icon("warning", Ui.Color("#8e0f24"));
                warning.AddToClassList("pitch-warning");
                card.Add(warning);
            }
            if (id == swappedA || id == swappedB)
                Fx.Pop(Motion, card);
            return card;
        }

        private void BuildList()
        {
            var scroll = (ScrollView)list;
            scroll.Clear();
            var order = new List<int>(squad);
            // starters, bench, the rest; by shirt inside each
            order.Sort((a, b) =>
            {
                int group = Group(a).CompareTo(Group(b));
                return group != 0 ? group : app.Data.GetPlayer(a).ShirtNumber.CompareTo(app.Data.GetPlayer(b).ShirtNumber);
            });
            int index = 0;
            foreach (int id in order)
            {
                Player player = app.Data.GetPlayer(id);
                PlayerState state = Career.Player(id);
                int slot = editor.SlotOf(id);
                Position position = slot >= 0 ? editor.PositionOf(slot) : player.NaturalPosition;
                (string words, string icon) = Status(state, Career.State.Date);
                int chosen = id;
                var role = Ui.Element("col-role-line", ApproachUi.Piece(PlayerCard.TraitIcon(Career.TraitOf(id)), 2));
                foreach (Promise promise in Career.OpenPromises)
                {
                    if (promise.PlayerId == id)
                        role.Add(ApproachUi.Piece(promise.RoundsLeft <= 1 ? "locker/promise-due" : "locker/promise-open", 2));
                }
                role.Add(Ui.Text(Group(id) == 0 ? "Titular" : Group(id) == 1 ? "Banco" : "Fora da lista", "one-line col-role"));
                var line = CareerUi.Holder(app, () => Pick(chosen), index++ % 2 == 0 ? "btn player-row" : "btn player-row zebra",
                    Ui.Text(player.ShirtNumber.ToString(), "col-num bold"),
                    Ui.Element("col-name",
                        Ui.Text(player.Name, "semi one-line"),
                        role),
                    Ui.Text(Ui.PositionName(position), "col-pos bold"),
                    Ui.Text(Career.StrengthAt(id, position).ToString(), "col-value bold"),
                    Ui.Text(state.Condition.ToString(), "col-value"),
                    Mood(state.Morale),
                    Ui.Text(state.Yellows.ToString(), "col-card"),
                    Ui.Element("col-status", Sign(icon), Ui.Text(words, "one-line")));
                line.name = "row-" + id;
                line.EnableInClassList("picked", id == picked);
                line.EnableInClassList("unavailable", !Career.IsAvailable(id));
                if (id == swappedA || id == swappedB)
                    Fx.Slide(Motion, line, 160f, 0f, 0.25f);
                scroll.Add(line);
            }
            if (picked >= 0)
                scroll.schedule.Execute(() =>
                {
                    VisualElement row = scroll.Q<VisualElement>("row-" + picked);
                    if (row != null)
                        scroll.ScrollTo(row);
                });
        }

        private int Group(int id) => editor.SlotOf(id) >= 0 ? 0 : Contains(editor.Bench, id) ? 1 : 2;

        private static bool Contains(IReadOnlyList<int> ids, int id)
        {
            for (int i = 0; i < ids.Count; i++)
            {
                if (ids[i] == id)
                    return true;
            }
            return false;
        }

        // a face, or the number while there is none
        private static VisualElement Mood(int morale)
        {
            SeasonStrip face = SeasonArt.Picture("status/morale-" + (morale < 40 ? "low" : morale < 70 ? "mid" : "high"), 2);
            return Ui.Element("col-value col-mood", face ?? (VisualElement)Ui.Text(morale.ToString(), null));
        }

        // the season's sign when it has been drawn, the match's icon otherwise
        private static VisualElement Sign(string state)
        {
            string name = state == "injury" ? "status/injured" : state == "cross" ? "status/suspended"
                : state == "warning" ? "status/yellow-2" : null;
            return name != null && SeasonArt.Find(name) != null ? SeasonArt.Picture(name, 2) : (VisualElement)Art.Icon(state, Ui.Ink);
        }

        /// <summary>A state is always a word and an icon, never a colour alone.</summary>
        private static (string, string) Status(PlayerState state, int today)
        {
            if (state.InjuredUntil > today)
                return ("Lesionado até " + CareerUi.ShortDate(state.InjuredUntil), "injury");
            if (state.Suspended > 0)
                return ("Suspenso (" + state.Suspended + (state.Suspended == 1 ? " jogo)" : " jogos)"), "cross");
            if (state.Yellows >= 2)
                return ("Pendurado", "warning");
            return ("Disponível", "check");
        }

        // the card of the one picked, and the way back to where the keyboard was
        private void OpenCard() => PlayerCard.Open(app, Root, picked);

        // the first tap picks, the second swaps
        private void Pick(int id)
        {
            swappedA = swappedB = -1;
            if (picked < 0 || picked == id)
            {
                picked = picked == id ? -1 : id;
                message = null;
            }
            else
            {
                message = editor.Swap(picked, id);
                if (message == null)
                {
                    swappedA = picked;
                    swappedB = id;
                }
                picked = -1;
            }
            Change();
        }

        // the reason of a refusal, the suggestion for who cannot play, or how to use the screen
        private void BuildHint()
        {
            hint.Clear();
            foreach (SlotChoice slot in editor.Starters)
            {
                int missing = slot.PlayerId;
                if (Career.IsAvailable(missing))
                    continue;
                int replacement = editor.Suggest(missing);
                if (replacement < 0)
                    continue;
                hint.Add(Art.Icon("warning", Ui.Ink));
                hint.Add(Ui.Text(CareerUi.LastName(app.Data.GetPlayer(missing).Name) + " não pode jogar.", "bold grow"));
                hint.Add(CareerUi.Button(app, "Colocar " + CareerUi.LastName(app.Data.GetPlayer(replacement).Name), () =>
                {
                    picked = missing;
                    Pick(replacement);
                }, "btn-primary", "suggest"));
                return;
            }
            LineupCheck check = editor.Check();
            string text = message ?? (!check.Ok && check.Problems.Count > 0 ? check.Problems[0]
                : picked >= 0 ? "Agora toque em quem troca com " + CareerUi.LastName(app.Data.GetPlayer(picked).Name) + "."
                : "Toque em um jogador e depois no outro para trocar.");
            hint.Add(Art.Icon(message != null || !check.Ok ? "warning" : "info", Ui.Ink));
            hint.Add(Ui.Text(text, "semi grow"));
            if (picked >= 0)
                hint.Add(CareerUi.Button(app, "Ficha", OpenCard, null, "card"));
        }

        private void Confirm()
        {
            editor.CleanBench();
            IReadOnlyList<int> risk = Career.PromisesAtRisk(editor.Choice());
            if (!warned && risk.Count > 0)
            {
                warned = true;
                CareerUi.Confirm(app, Root, "Essa escalação quebra a promessa feita a "
                    + app.Data.GetPlayer(risk[0]).Name + (risk.Count > 1 ? " e a outros." : "."), "Confirmar assim", Confirm);
                return;
            }
            LineupCheck check = Career.SetLineup(editor.Choice());
            if (!check.Ok)
            {
                message = check.Problems.Count > 0 ? check.Problems[0] : "Escalação inválida.";
                Change();
                return;
            }
            editor.Saved();
            warned = false;
            app.SaveCareer();
            message = "Escalação confirmada.";
            app.Play("apito");
            Change();
        }
    }
}
