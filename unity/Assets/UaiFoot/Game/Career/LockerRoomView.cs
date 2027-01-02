using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;
using Position = UaiFoot.Core.Position;

namespace UaiFoot.Game
{
    /// <summary>The locker room (E03-02): who is how, the focus of the week and the words given.</summary>
    public sealed class LockerRoomView : CareerScreen
    {
        private static readonly string[] FocusNames = { "Físico", "Tático", "Folga" };
        private static readonly string[] FocusIds = { "physical", "tactical", "rest" };
        private static readonly string[] FocusEffects =
        {
            "Pernas: +1 de condição por dia", "+2 de ensaio no jeito, cansa um pouco", "Cabeça: sobe a moral, o ensaio esfria",
        };
        private static readonly string[] Drills = { "physical", "setpiece", "rest" };
        private static readonly string[] Props = { "locker/prop-dumbbells", "locker/prop-board", "locker/prop-radio" };
        // three rows from the back to the front, by where the feet are; whoever has something going on sits in front
        private static readonly int[] Rows = { 356, 246, 136 };
        private const int Marked = 8, PerRow = 8, RowWidth = 768;
        private const int ManWidth = 100, ManScale = 3, SpriteHeight = 84;
        private static readonly string[] Tags = { "líder", "animado", "pra baixo", "promessa" };
        private static readonly string[] Marks = { "leader", "up", "down", "promise" };
        private const int DrillWidth = 240, DrillHeight = 135;

        private readonly VisualElement room, training, focus, promises, group;
        private readonly ActorStage stage = new ActorStage();
        private KitPainter wallPainter, drillPainter;
        private Image drill;

        public override VisualElement FirstFocus => Root.Q<Button>("focus-" + (int)Career.State.Focus) ?? base.FirstFocus;

        public LockerRoomView(App app) : base(app, CareerPage.Squad, "LockerRoom")
        {
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/LockerRoomStyle"));
            room = Get<VisualElement>("room");
            training = Get<VisualElement>("training");
            focus = Get<VisualElement>("focus");
            promises = Get<VisualElement>("promises");
            group = Get<VisualElement>("group");
            Content.Insert(0, SquadTabs.Build(app, SquadTab.LockerRoom, Leaving));
            Build();
        }

        /// <summary>The line of today's focus for the home screen; it leads here.</summary>
        public static Button FocusLine(App app)
        {
            int now = (int)app.Career.State.Focus;
            string text = "Foco: " + FocusNames[now]
                + (app.Career.State.Focus == Focus.Tactical ? " · " + ApproachUi.Name(app.Career.State.FocusApproach) : "");
            Button line = CareerUi.Holder(app, () => app.Show(new LockerRoomView(app)), "btn home-focus",
                ApproachUi.Piece("locker/focus-" + FocusIds[now], 2), Ui.Text(text, "semi one-line home-focus-text"));
            line.name = "home-focus";
            line.styleSheets.Add(Resources.Load<StyleSheet>("UI/LockerRoomStyle"));
            return line;
        }

        /// <summary>Who has a mark: who was promised something, the most down, the most up and the leaders; up to eight.</summary>
        public static IReadOnlyList<(int Id, string Tag)> Cast(Career career, IReadOnlyList<int> squad)
        {
            var cast = new List<(int, string)>();
            var taken = new HashSet<int>();
            void Take(int id, string tag)
            {
                if (cast.Count < Marked && taken.Add(id))
                    cast.Add((id, tag));
            }
            foreach (Promise promise in career.OpenPromises)
                Take(promise.PlayerId, "promessa");
            List<int> byMorale = ByMorale(career, squad);
            if (byMorale.Count > 0)
            {
                Take(byMorale[byMorale.Count - 1], "pra baixo");
                Take(byMorale[0], "animado");
            }
            foreach (int id in squad)
            {
                if (career.TraitOf(id) == Trait.Leader)
                    Take(id, "líder");
            }
            return cast;
        }

        // the happiest first; the same morale by id, so the room does not shuffle
        private static List<int> ByMorale(Career career, IReadOnlyList<int> squad)
        {
            var ids = new List<int>(squad);
            ids.Sort((a, b) =>
            {
                int by = career.Player(b).Morale.CompareTo(career.Player(a).Morale);
                return by != 0 ? by : a.CompareTo(b);
            });
            return ids;
        }

        public override void Enter()
        {
            int index = 0;
            foreach (VisualElement panel in new[] { focus, promises, group })
                Fx.Enter(Motion, panel, index++);
        }

        public override void Update(float dt)
        {
            base.Update(dt);
            stage.Tick(Motion.Time, app.Still);
            if (drill != null && drill.image != null)
            {
                int count = drill.image.width / DrillWidth;
                int frame = app.Still ? 0 : (int)(Motion.Time * 8f) % count;
                Art.Crop(drill, new Rect(frame * DrillWidth, 0, DrillWidth, DrillHeight));
            }
        }

        public override void Dispose()
        {
            stage.Dispose();
            wallPainter?.Dispose();
            drillPainter?.Dispose();
        }

        private void Build()
        {
            BuildRoom();
            BuildTraining();
            BuildFocus();
            BuildPromises();
            BuildGroup();
        }

        private void BuildRoom()
        {
            room.Clear();
            stage.Dispose();
            var wall = new Image { scaleMode = ScaleMode.StretchToFill, pickingMode = PickingMode.Ignore };
            wall.AddToClassList("locker-wall");
            // the room as the works left it; without a level it is the old one
            int level = Career.WorkLevel(Career.State.ClubId, Work.Lockers);
            if (level > 0)
                wall.image = SeasonArt.Texture("club/lockers-" + level, ActorStage.Colors(MyClub.Kits[0], 0));
            var lockers = wall.image == null ? Resources.Load<Texture2D>("UI16/lockers") : null;
            if (lockers != null && lockers.isReadable)
            {
                // drawn in the key colours: painted with the club's kit
                wallPainter = wallPainter ?? new KitPainter(lockers);
                wall.image = wallPainter.Paint(ActorStage.Colors(MyClub.Kits[0], 0));
            }
            room.Add(wall);

            VisualElement prop = ApproachUi.Piece(Props[(int)Career.State.Focus], 2);
            prop.AddToClassList("locker-prop");
            room.Add(prop);

            bool beaten = LostLast();
            IReadOnlyList<int> squad = Career.Squad(Career.State.ClubId);
            var people = new List<(int Id, string Tag)>(Cast(Career, squad));
            var marked = new HashSet<int>();
            foreach ((int id, string _) in people)
                marked.Add(id);
            foreach (int id in squad)
            {
                if (!marked.Contains(id))
                    people.Add((id, ""));
            }
            int perRow = Mathf.Max(PerRow, (people.Count + Rows.Length - 1) / Rows.Length);
            // the back rows first, so that the front is drawn over them
            for (int i = people.Count - 1; i >= 0; i--)
            {
                float x = RowWidth / (float)perRow * (i % perRow + 0.5f) - RowWidth / 2f;
                room.Add(Man(people[i].Id, people[i].Tag, new Vector2(x, Rows[i / perRow]), beaten, i));
            }

            var legend = Ui.Element("locker-legend");
            for (int i = 0; i < Tags.Length; i++)
                legend.Add(Ui.Text(Tags[i], "bold one-line locker-name locker-mark-" + Marks[i]));
            room.Add(legend);
        }

        private VisualElement Man(int id, string tag, Vector2 feet, bool beaten, int index)
        {
            Player player = app.Data.GetPlayer(id);
            Club club = MyClub;
            var holder = Ui.Element("locker-man-sprite");
            SpriteActor actor = stage.Add(holder, player.NaturalPosition == Position.Gol
                ? ActorStage.KeeperColors(0, club.Kits[0], club.Kits[club.Kits.Count - 1], id)
                : ActorStage.Colors(club.Kits[0], id), ManScale);
            actor.Offset = index * 0.37f;
            actor.Play(beaten || tag == "pra baixo" ? "sit" : tag == "animado" ? "clap" : tag == "promessa" ? "talk" : "breathe");
            Label name = Ui.Text(CareerUi.LastName(player.Name), "locker-name semi one-line");
            int mark = Array.IndexOf(Tags, tag);
            if (mark >= 0)
                name.AddToClassList("locker-mark-" + Marks[mark]);
            Button man = CareerUi.Holder(app, () => PlayerCard.Open(app, Root, id), "btn locker-man", holder, name);
            man.name = "room-" + id;
            man.style.marginLeft = feet.x - ManWidth / 2;
            // the feet stand right over the name
            man.style.top = feet.y - SpriteHeight;
            return man;
        }

        private bool LostLast()
        {
            int level = Career.LevelOf(Career.State.ClubId);
            if (level == 0)
                return false;
            Fixture last = null;
            foreach (Fixture f in Career.State.Divisions[level - 1].Fixtures)
            {
                if (f.Played && (f.Home == Career.State.ClubId || f.Away == Career.State.ClubId)
                    && (last == null || f.Date > last.Date))
                    last = f;
            }
            if (last == null)
                return false;
            bool home = last.Home == Career.State.ClubId;
            return home ? last.HomeGoals < last.AwayGoals : last.AwayGoals < last.HomeGoals;
        }

        // today's work on the pitch, drawn by the art of the training ground
        private void BuildTraining()
        {
            training.Clear();
            int now = (int)Career.State.Focus;
            training.Add(Ui.Text("Treino: " + FocusNames[now], "j t28 locker-title"));
            drill = null;
            var sheet = Resources.Load<Texture2D>("UI16/stage2/training/" + Drills[now]);
            if (sheet != null && sheet.isReadable)
            {
                drillPainter?.Dispose();
                drillPainter = new KitPainter(sheet);
                drill = new Image
                {
                    image = drillPainter.Paint(ActorStage.Colors(MyClub.Kits[0], Career.State.ClubId)),
                    scaleMode = ScaleMode.StretchToFill, pickingMode = PickingMode.Ignore,
                };
                drill.AddToClassList("locker-drill");
                Art.Crop(drill, new Rect(0, 0, DrillWidth, DrillHeight));
                training.Add(drill);
            }
            training.Add(Ui.Text(Career.FocusTired ? "O grupo enjoou: metade do efeito" : FocusEffects[now],
                Career.FocusTired ? "bold locker-line" : "locker-line"));
        }

        private void SetFocus(Focus chosen, Approach approach)
        {
            Career.SetFocus(chosen, approach);
            app.SaveCareer();
            // everything: the room's rebuild frees the sprites the promises use too
            KeepFocus(Build);
        }

        private void BuildFocus()
        {
            focus.Clear();
            focus.Add(Ui.Text("Foco da semana", "j t28 locker-title"));
            foreach (Focus value in (Focus[])Enum.GetValues(typeof(Focus)))
            {
                Focus chosen = value;
                Button button = CareerUi.Holder(app, () => SetFocus(chosen, Career.State.FocusApproach),
                    value == Career.State.Focus ? "btn locker-focus-pick btn-on" : "btn locker-focus-pick",
                    ApproachUi.Piece("locker/focus-" + FocusIds[(int)value], 3),
                    Ui.Element("locker-words",
                        Ui.Text(FocusNames[(int)value], "j t28 one-line"),
                        Ui.Text(FocusEffects[(int)value], "semi locker-effect")));
                button.name = "focus-" + (int)value;
                focus.Add(button);
            }
            if (Career.State.Focus != Focus.Tactical)
                return;
            var row = Ui.Element("locker-styles");
            foreach (Approach value in (Approach[])Enum.GetValues(typeof(Approach)))
            {
                Approach approach = value;
                bool on = approach == Career.State.FocusApproach;
                Button button = CareerUi.Holder(app, () => SetFocus(Focus.Tactical, approach),
                    on ? "btn locker-style btn-on" : "btn locker-style",
                    ApproachUi.Picture(approach, 2, on ? Ui.Cream : Ui.Ink));
                button.name = "drill-" + (int)approach;
                row.Add(button);
            }
            focus.Add(row);
            focus.Add(Ui.Text($"Ensaiar: {ApproachUi.Name(Career.State.FocusApproach)} · {Career.Rehearsal(Career.State.FocusApproach)}",
                "bold locker-line one-line"));
        }

        private void BuildPromises()
        {
            promises.Clear();
            promises.Add(Ui.Text("Promessas", "j t28 locker-title"));
            IReadOnlyList<Promise> open = Career.OpenPromises;
            if (open.Count == 0)
            {
                promises.Add(Ui.Element("locker-empty",
                    SeasonArt.Portrait("tiao", "Tião", "happy", 3),
                    Ui.Text("Tião: nenhuma promessa na praça, chefe. Cabeça leve!", "semi locker-said")));
            }
            foreach (Promise promise in open)
            {
                Player player = app.Data.GetPlayer(promise.PlayerId);
                var face = Ui.Element("locker-face");
                stage.Add(face, ActorStage.Colors(MyClub.Kits[0], promise.PlayerId), 3);
                var boxes = Ui.Element("locker-boxes",
                    ApproachUi.Piece(promise.RoundsLeft <= 1 ? "locker/promise-due" : "locker/promise-open", 2));
                for (int i = 0; i < promise.Needed; i++)
                    boxes.Add(Ui.Element(i < promise.Done ? "locker-box locker-box-done" : "locker-box"));
                boxes.Add(Ui.Text(PlayerCard.RoundsText(promise.RoundsLeft), "one-line locker-left"));
                int id = promise.PlayerId;
                Button card = CareerUi.Holder(app, () => PlayerCard.Open(app, Root, id), "btn locker-promise",
                    face,
                    Ui.Element("locker-words",
                        Ui.Text(CareerUi.LastName(player.Name) + ": " + PlayerCard.PromiseText(promise.Kind), "bold one-line locker-line"),
                        boxes));
                card.name = "promise-" + promise.Id;
                promises.Add(card);
            }
        }

        private void BuildGroup()
        {
            group.Clear();
            group.Add(Ui.Text("O grupo", "j t28 locker-title"));
            IReadOnlyList<int> squad = Career.Squad(Career.State.ClubId);
            int total = 0;
            var leaders = new List<string>();
            foreach (int id in squad)
            {
                total += Career.Player(id).Morale;
                if (Career.TraitOf(id) == Trait.Leader)
                    leaders.Add(CareerUi.LastName(app.Data.GetPlayer(id).Name));
            }
            int morale = total / Mathf.Max(1, squad.Count);
            ClubState club = Array.Find(Career.State.Clubs, c => c.Id == Career.State.ClubId);
            group.Add(Ui.Element("locker-stat",
                ApproachUi.Piece("status/morale-" + (morale < 40 ? "low" : morale < 70 ? "mid" : "high"), 2),
                Ui.Text("Moral média " + morale + " · Entrosamento " + (club?.Cohesion ?? 0), "semi locker-line")));
            group.Add(Ui.Text("Líderes: " + (leaders.Count > 0 ? string.Join(", ", leaders) : "ninguém"), "locker-line one-line"));

            List<int> byMorale = ByMorale(Career, squad);
            var up = Ui.Element("locker-column", Ui.Text("Animados", "bold locker-line"));
            var down = Ui.Element("locker-column", Ui.Text("Pra baixo", "bold locker-line"));
            for (int i = 0; i < Mathf.Min(3, byMorale.Count); i++)
            {
                up.Add(Name(byMorale[i], "up-"));
                down.Add(Name(byMorale[byMorale.Count - 1 - i], "down-"));
            }
            group.Add(Ui.Element("locker-columns", up, down));
        }

        private Button Name(int id, string prefix)
        {
            Button button = CareerUi.Button(app,
                CareerUi.LastName(app.Data.GetPlayer(id).Name) + " " + Career.Player(id).Morale,
                () => PlayerCard.Open(app, Root, id), "plain locker-pick one-line", prefix + id);
            return button;
        }
    }
}
