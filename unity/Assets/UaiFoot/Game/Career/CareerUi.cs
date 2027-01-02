using System;
using System.Collections.Generic;
using System.Globalization;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>Which of the drawn coaches the player picked, kept in the save.</summary>
    public static class CoachFace
    {
        public const int Count = 8;

        public static int Of(CareerState state) => Mathf.Clamp(state.CoachFace, 1, Count);

        /// <summary>The drawing with the chosen face; the plain one while the art has none.</summary>
        public static string Art(CareerState state, string name)
        {
            string own = name + "-coach-" + Of(state);
            return SeasonArt.Find(own) != null ? own : name;
        }
    }

    /// <summary>Words, dates and small pieces shared by the career screens.</summary>
    public static class CareerUi
    {
        private static readonly string[] Days = { "Dom", "Seg", "Ter", "Qua", "Qui", "Sex", "Sáb" };

        public static DateTime ToDate(int day) => new DateTime(1970, 1, 1).AddDays(day);

        public static string Date(int day) => Days[(int)ToDate(day).DayOfWeek] + ", " + ToDate(day).ToString("dd/MM/yyyy", CultureInfo.InvariantCulture);

        public static string ShortDate(int day) => ToDate(day).ToString("dd/MM", CultureInfo.InvariantCulture);

        public static string Weekday(int day) => Days[(int)ToDate(day).DayOfWeek];

        public static string LastName(string name) => name.Substring(name.LastIndexOf(' ') + 1);

        public static string Goal(int position) => position <= 1 ? "Ser campeão" : "Terminar até " + position + "º";

        public static string DivisionName(SeasonContent content, int level)
        {
            foreach (DivisionInfo division in content.Divisions)
            {
                if (division.Level == level)
                    return division.Name;
            }
            return "Reserva";
        }

        /// <summary>Cuts a line that would leave its balloon.</summary>
        public static string Cut(string text, int letters) =>
            string.IsNullOrEmpty(text) || text.Length <= letters ? text ?? "" : text.Substring(0, letters - 1).TrimEnd() + "…";

        /// <summary>A scene of the season across the foot of the screen, under a plain sky. The caller disposes it.</summary>
        public static SceneView Backdrop(VisualElement ground, string name, Kit kit)
        {
            ground.Clear();
            var sky = Ui.Element("backdrop");
            sky.pickingMode = PickingMode.Ignore;
            ground.Add(sky);
            SceneView scene = SeasonArt.Scene(name, kit, Art.Pixel);
            if (scene != null)
            {
                // a panel wider than the drawing shows it again, mirrored, on both sides: no bare edge, whole pixels
                float width = scene.style.width.value.value, height = scene.style.height.value.value;
                Texture2D drawing = SeasonArt.Texture("scene/" + name);
                foreach (int side in new[] { -1, 1 })
                {
                    var wing = new Image { image = drawing, scaleMode = ScaleMode.StretchToFill, pickingMode = PickingMode.Ignore };
                    wing.AddToClassList("backdrop-wing");
                    wing.style.width = width;
                    wing.style.height = height;
                    wing.style.marginLeft = side * width - width / 2f;
                    sky.Add(wing);
                }
                sky.Add(scene);
            }
            return scene;
        }

        /// <summary>A framed panel with a dark title bar; returns its body.</summary>
        public static VisualElement Card(VisualElement parent, string title, string right, string classes = null)
        {
            var card = Ui.Element("panel card " + classes);
            var bar = Ui.Element("panel-bar card-bar", Ui.Text(title, "j t36 on-dark one-line grow"));
            if (!string.IsNullOrEmpty(right))
                bar.Add(Ui.Text(right, "semi on-dark card-right"));
            var body = Ui.Element("card-body");
            card.Add(bar);
            card.Add(body);
            parent.Add(card);
            return body;
        }

        /// <summary>A button that holds other elements instead of a text of its own.</summary>
        public static Button Holder(App app, Action click, string classes, params VisualElement[] children)
        {
            var button = new Button(() =>
            {
                app.Play("clique");
                click();
            });
            foreach (string name in classes.Split(' '))
                button.AddToClassList(name);
            foreach (VisualElement child in children)
            {
                child.pickingMode = PickingMode.Ignore;
                button.Add(child);
            }
            return button;
        }

        public static Button Button(App app, string text, Action click, string classes = null, string name = null)
        {
            Button button = Ui.Button(text, () =>
            {
                app.Play("clique");
                click();
            }, classes);
            button.name = name;
            return button;
        }

        /// <summary>One job on the table: used when a career starts and when a season or a job ends.</summary>
        public static Button OfferCard(App app, SeasonContent content, JobOffer offer, Action take, ActorStage stage)
        {
            Club club = content.Base.GetClub(offer.ClubId);
            // three of the squad in the club's kit, before its colour
            var men = Ui.Element("offer-squad");
            Ui.Paint(men, club);
            men.Add(Ui.Crest(club, 3));
            for (int i = 1; i < club.DefaultLineup.Starters.Count && men.childCount < 4; i += 4)
            {
                SpriteActor man = stage.Add(men, ActorStage.Colors(club.Kits[0], club.DefaultLineup.Starters[i].PlayerId), 3);
                man.Offset = i * 0.31f;
            }
            var card = Holder(app, take, "btn offer",
                men,
                Ui.Text(club.Name, "bold t24 offer-line"),
                Ui.Text(DivisionName(content, offer.Level) + " · " + Ui.StateName(club.State), "offer-line"),
                Ui.Meter(Mathf.Clamp((club.Strength + 5) / 10, 1, 10)),
                Ui.Text("Força " + club.Strength + " · " + offer.StrengthRank + "º da divisão", "semi offer-line"),
                Ui.Text("Meta: " + Goal(offer.Goal), "semi offer-line"),
                Ui.Text("“" + President(offer) + "”", "offer-line offer-quote"));
            card.name = "offer-" + offer.ClubId;
            return card;
        }

        private static string President(JobOffer offer)
        {
            if (offer.StrengthRank <= 4)
                return "Aqui se joga para levantar taça.";
            if (offer.StrengthRank <= 10)
                return "Meio de tabela já não me serve.";
            return "Segura a gente aqui e eu pago o café.";
        }

        /// <summary>Esc answers "no" to an open question; false when there is none.</summary>
        public static bool Dismiss(VisualElement root)
        {
            VisualElement box = root.Q<VisualElement>(className: "confirm");
            if (!(box?.userData is Action close))
                return false;
            close();
            return true;
        }

        /// <summary>A question over the screen; the rest of it cannot be pressed until answered.</summary>
        public static void Confirm(App app, VisualElement root, string question, string yes, Action accept, string no = "Voltar")
        {
            Focusable back = root.focusController?.focusedElement;
            var covered = new List<VisualElement>(root.Children());
            var box = Ui.Element("pause-box confirm");
            void Close()
            {
                box.RemoveFromHierarchy();
                foreach (VisualElement element in covered)
                    element.SetEnabled(true);
                back?.Focus();
            }
            Button keep = Button(app, no, Close, null, "confirm-no");
            box.Add(Ui.Element("panel pause-panel",
                Ui.Text(question, "bold t24 confirm-text"),
                Ui.Element("row", keep, Button(app, yes, () =>
                {
                    Close();
                    accept();
                }, "btn-primary", "confirm-yes"))));
            foreach (VisualElement element in covered)
                element.SetEnabled(false);
            box.userData = (Action)Close;
            root.Add(box);
            box.schedule.Execute(() => keep.Focus());
        }
    }
}
