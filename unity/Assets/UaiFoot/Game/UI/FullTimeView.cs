using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    public sealed class FullTimeView : ScreenView
    {
        private readonly Button rematch;

        public override VisualElement FirstFocus => rematch;

        public FullTimeView(App app, FriendlyMatch match) : base(app, "FullTime")
        {
            MatchChoice choice = app.Choice;
            Club[] clubs = { app.Data.GetClub(choice.Home), app.Data.GetClub(choice.Away) };

            rematch = Bind("rematch", () =>
            {
                choice.Seed = MatchChoice.NewSeed();
                app.Show(new PreMatchView(app));
            });
            Bind("new", () =>
            {
                choice.Seed = MatchChoice.NewSeed();
                choice.Home = choice.Away = -1;
                app.Show(new ClubSelectView(app));
            });

            for (int side = 0; side < 2; side++)
            {
                VisualElement head = Get<VisualElement>(side == 0 ? "head-home" : "head-away");
                Label name = Ui.Text(clubs[side].Name, "title one-line");
                if (side == 0)
                {
                    head.Add(name);
                    head.Add(new VisualElement { style = { width = 16f } });
                    head.Add(Ui.Crest(clubs[side]));
                }
                else
                {
                    head.Add(Ui.Crest(clubs[side]));
                    head.Add(name);
                }
            }
            Get<Label>("score").text = $"{match.Score(0)} x {match.Score(1)}";
            int[] kicks = match.ShootoutScore;
            Get<Label>("shootout").text = kicks == null ? "" : $"Nos pênaltis: {kicks[0]} x {kicks[1]}";

            IReadOnlyList<PlayerRating> ratings = match.Ratings();
            var summary = Get<ScrollView>("summary");
            AddManOfTheMatch(summary, ratings);
            AddScorers(summary, match.Events, clubs);
            summary.Add(Ui.Text("Números", "state-title"));
            MatchScreen.StatRows(summary, match.Stats(0), match.Stats(1));

            AddRatings(Get<ScrollView>("ratings-home"), ratings, clubs[0]);
            AddRatings(Get<ScrollView>("ratings-away"), ratings, clubs[1]);
        }

        private void AddManOfTheMatch(VisualElement into, IReadOnlyList<PlayerRating> ratings)
        {
            foreach (PlayerRating rating in ratings)
            {
                if (!rating.IsManOfTheMatch)
                    continue;
                var star = Resources.Load<Texture2D>("Sprites/star");
                var icon = new VisualElement { style = { width = 40f, height = 40f, marginRight = 12f } };
                if (star != null)
                    icon.style.backgroundImage = star;
                var box = Ui.Element("row mom", icon, Ui.Element("grow",
                    Ui.Text("Craque do jogo", "s"),
                    Ui.Text($"{app.Data.GetPlayer(rating.PlayerId).Name} ({Ui.Rating(rating.HalfStars)})", "bold")));
                box.style.paddingLeft = box.style.paddingTop = box.style.paddingBottom = 10f;
                into.Add(box);
                return;
            }
        }

        private void AddScorers(VisualElement into, IReadOnlyList<MatchEvent> events, Club[] clubs)
        {
            into.Add(Ui.Text("Gols", "state-title"));
            int goals = 0, home = 0;
            foreach (MatchEvent e in events)
            {
                if (e.Kind != MatchEventKind.Goal && e.Kind != MatchEventKind.OwnGoal)
                    continue;
                goals++;
                Club club = clubs[e.HomeScore > home ? 0 : 1];
                home = e.HomeScore;
                string own = e.Kind == MatchEventKind.OwnGoal ? ", contra" : "";
                string minute = e.Stoppage > 0 ? $"{e.Minute}+{e.Stoppage}'" : $"{e.Minute}'";
                into.Add(Ui.Element("feed-line",
                    Ui.Text(minute, "feed-min"),
                    Ui.Text($"{app.Data.GetPlayer(e.PlayerId).Name} ({Ui.Initials(club.Name)}{own})", "feed-text")));
            }
            if (goals == 0)
                into.Add(Ui.Text("Ninguém balançou a rede.", "s soft"));
        }

        private void AddRatings(VisualElement into, IReadOnlyList<PlayerRating> ratings, Club club)
        {
            into.Add(Ui.Text("Notas: " + club.Name, "bold one-line"));
            foreach (PlayerRating rating in ratings)
            {
                if (rating.ClubId != club.Id)
                    continue;
                string badges = (rating.Goals > 0 ? $"{rating.Goals} {(rating.Goals == 1 ? "gol" : "gols")} " : "")
                    + (rating.Assists > 0 ? $"{rating.Assists} assist." : "");
                var line = Ui.Element(rating.IsManOfTheMatch ? "rating-line mom" : "rating-line",
                    Ui.Text(app.Data.GetPlayer(rating.PlayerId).Name, "squad-name s one-line"),
                    Ui.Text(badges, "badges"),
                    Ui.Text(Ui.Rating(rating.HalfStars), "rating"));
                into.Add(line);
            }
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            app.Choice.Seed = MatchChoice.NewSeed();
            app.Show(new ClubSelectView(app));
            return true;
        }
    }
}
