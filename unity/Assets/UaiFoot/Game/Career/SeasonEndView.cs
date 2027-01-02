using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The year closes in four steps: the scene, who went up and down, the prizes and the board.</summary>
    public sealed class SeasonEndView : ScreenView
    {
        private const int Steps = 4, Party = 6, ConfettiCount = 24;

        private readonly ActorStage stage = new ActorStage();
        private readonly List<Strip> confetti = new List<Strip>();
        private readonly VisualElement body;
        private readonly Label title;
        private readonly Button next;
        private readonly SeasonSummary summary;
        private readonly List<SeasonStrip> strips = new List<SeasonStrip>();
        private SceneView scenery;
        private int step;
        private bool entered;

        private Career Career => app.Career;
        public override VisualElement FirstFocus => next;

        public SeasonEndView(App app) : base(app, "SeasonEnd")
        {
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Career"));
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Story"));
            Get<VisualElement>("ground").Add(Ui.Stripes());
            body = Get<VisualElement>("body");
            title = Get<Label>("title");
            next = Bind("next", Next);
            summary = Career.Summary;
            Show();
        }

        public override void Enter()
        {
            entered = true;
            Animate();
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            if (step > 0)
            {
                step--;
                Show();
            }
            else
            {
                app.LeaveCareer();
            }
            return true;
        }

        private void Next()
        {
            if (step < Steps - 1)
            {
                step++;
                Show();
                next.Focus();
                return;
            }
            if (Career.State.FarewellDue)
            {
                app.Show(new FarewellView(app));
                return;
            }
            if (summary.Sacked || Career.Offers.Count > 0)
            {
                app.Show(new OffersView(app));
                return;
            }
            Career.StartNextSeason();
            app.SaveCareer();
            if (Career.YearChanges.Count > 0)
                app.Show(new YearChangesView(app, app.ShowCareer));
            else
                app.ShowCareer();
        }

        private void Show()
        {
            body.Clear();
            body.RemoveFromClassList("ceremony");
            confetti.Clear();
            strips.Clear();
            scenery = null;
            stage.Dispose();
            if (step == 0)
                Scene();
            else if (step == 1)
                Tables();
            else if (step == 2)
                Prizes();
            else
                Board();
            next.text = step < Steps - 1 ? "Continuar"
                : summary.Sacked ? "Despedida" : Career.Offers.Count > 0 ? "Ver propostas" : "Próxima temporada";
            next.name = "next";
            Animate();
        }

        private void Animate()
        {
            if (!entered)
                return;
            if (step == 0 && (summary.Record.Champion || summary.Record.Promoted))
                app.Play("gol");
            int index = 0;
            foreach (VisualElement element in body.Query(className: "arrive").ToList())
                Fx.Enter(Motion, element, index++, index * 0.15f);
        }

        private Club ClubOfRecord => app.Data.GetClub(summary.Record.ClubId);

        // the whole screen is the ceremony: the ground behind, the cup lifted big and the squad jumping under it
        private void Scene()
        {
            SeasonRecord record = summary.Record;
            Club club = ClubOfRecord;
            title.text = record.Champion ? "É campeão!" : record.Promoted ? "Subimos!" : record.Relegated ? "Caímos." : "Fim de temporada";
            string phrase = club.Name + " terminou a " + CareerUi.DivisionName(app.Content, record.Level) + " em " +
                record.Position + "º, com " + record.Points + " pontos.";
            body.AddToClassList("ceremony");
            if (record.Champion)
            {
                Champion(club, phrase);
                return;
            }
            var back = Ui.Element("cover ceremony-back");
            back.pickingMode = PickingMode.Ignore;
            scenery = SeasonArt.Scene(record.Promoted ? "town" : "training", club.Kits[0], Art.Pixel);
            if (scenery != null)
                back.Add(scenery);
            back.Add(Ui.Bands("ceremony-turf", "#46963f", "#3e8a3c", 40 * Art.Pixel));
            body.Add(back);
            body.Add(Ui.Text(phrase, "story-plate bold t24 arrive"));

            var front = Ui.Element("row end-front");
            SeasonStrip sign = record.Promoted ? SeasonArt.Picture("sign/promotion", 6)
                : record.Relegated ? SeasonArt.Picture("sign/relegation", 6) : null;
            if (sign != null)
                front.Add(sign);
            AddCoach(front, record.Promoted ? "arms-up" : record.Relegated ? "head-in-hands" : "clap", club);
            body.Add(front);
            var row = Ui.Element("row end-party");
            body.Add(row);
            string clip = record.Promoted ? "jump" : record.Relegated ? "sit" : "clap";
            IReadOnlyList<SlotChoice> starters = Career.State.Lineup.Starters;
            for (int i = 1; i < starters.Count && row.childCount < Party; i++)
            {
                Player player = app.Data.GetPlayer(starters[i].PlayerId);
                var spot = Ui.Element("end-spot");
                SpriteActor actor = stage.Add(spot, ActorStage.Colors(club.Kits[0], player.Id), 6);
                actor.Offset = i * 0.23f;
                actor.Play(clip);
                spot.Add(Ui.Text(CareerUi.LastName(player.Name), "home-name one-line semi"));
                row.Add(spot);
            }
            if (record.Promoted)
                Confetti(club);
        }

        // the captain lifts the cup on the drawn stage, the squad around and the coach behind
        private void Champion(Club club, string phrase)
        {
            var room = new CoverStage("ceremony/stage-cup", 0.5f, 0.78f);
            body.Add(room);
            ArtStage stage = room.Stage;
            void Stand(string name, int x, int y)
            {
                SeasonStrip strip = stage.Stand(name, new Vector2Int(x, y));
                if (strip != null)
                    strips.Add(strip);
            }
            Stand("coach/coach-" + CoachFace.Of(Career.State) + "-arms-up", 320, 226);
            Stand("ceremony/squad", 100, 240);
            Stand("ceremony/squad", 380, 240);
            Stand("ceremony/lift-cup", 240, 240);
            body.Add(Ui.Text(phrase, "story-plate champion-plate bold t24 arrive"));
            Confetti(club);
        }

        private void Confetti(Club club)
        {
            // the drawing is white: the club's two colours and the gold of the cup
            Color[] paper = { Ui.Color(club.PrimaryColor), Ui.Color(club.SecondaryColor), Ui.Color("#ffd21f") };
            for (int i = 0; i < ConfettiCount; i++)
            {
                var bit = new Strip("confetti", 2 * Art.Pixel);
                bit.tintColor = paper[i % paper.Length];
                bit.AddToClassList("confetti-bit");
                bit.style.left = Length.Percent((i * 37 + 5) % 100);
                confetti.Add(bit);
                body.Add(bit);
            }
        }

        // the division's own cup
        private static VisualElement Trophy(int level)
        {
            SeasonStrip cup = SeasonArt.Picture("trophy/serie-" + (level == 1 ? "a" : level == 2 ? "b" : "c"), 1);
            return cup ?? (VisualElement)Art.Icon("trophy", Ui.Color("#ffd21f"), 1);
        }

        // the coach's own sprite, in the face picked when the career began
        private void AddCoach(VisualElement into, string gesture, Club club)
        {
            string name = "coach/coach-" + CoachFace.Of(Career.State) + "-" + gesture;
            SeasonStrip coach = SeasonArt.Picture(name, 6);
            if (coach == null)
                return;
            strips.Add(coach);
            into.Add(coach);
        }

        private void Tables()
        {
            title.text = "Quem subiu e quem caiu";
            var row = Ui.Element("row cards");
            foreach (DivisionInfo division in app.Content.Divisions)
            {
                var card = Ui.Element("panel end-division arrive");
                card.Add(Ui.Element("panel-bar card-bar", Ui.Text(division.Name, "j t36 on-dark")));
                int level = division.Level;
                if (summary.Champions.Length >= level)
                    Names(card, "Campeão", new[] { summary.Champions[level - 1] });
                // who left each division: promoted and relegated come with all levels together
                var table = Career.Table(level);
                var up = new List<int>();
                var down = new List<int>();
                foreach (TableRow r in table)
                {
                    if (Array.IndexOf(summary.Promoted, r.ClubId) >= 0)
                        up.Add(r.ClubId);
                    if (Array.IndexOf(summary.Relegated, r.ClubId) >= 0)
                        down.Add(r.ClubId);
                }
                if (up.Count > 0)
                    Names(card, "Subiram", up);
                if (down.Count > 0)
                    Names(card, "Caíram", down);
                row.Add(card);
            }
            body.Add(row);
        }

        private void Names(VisualElement card, string heading, IReadOnlyList<int> clubs)
        {
            var head = Ui.Element("row end-heading", Ui.Text(heading, "bold t24"));
            SeasonStrip sign = heading == "Subiram" ? SeasonArt.Picture("sign/promotion", 1)
                : heading == "Caíram" ? SeasonArt.Picture("sign/relegation", 1) : null;
            if (sign != null)
                head.Insert(0, sign);
            card.Add(head);
            foreach (int id in clubs)
            {
                Label line = Ui.Text(app.Data.GetClub(id).Name, "one-line end-club");
                line.EnableInClassList("score-mine", id == summary.Record.ClubId);
                card.Add(line);
            }
        }

        private void Prizes()
        {
            title.text = "Prêmios da temporada";
            var list = Ui.Element("panel end-prizes");
            SeasonRecord record = summary.Record;
            int level = record.Level;
            if (summary.Champions.Length >= level)
                Prize(list, Trophy(level), "Campeão", app.Data.GetClub(summary.Champions[level - 1]).Name);
            IReadOnlyList<ScorerRow> scorers = Career.Scorers(level, 1);
            if (scorers.Count > 0)
                Prize(list, Trophy(level), "Artilheiro", app.Data.GetPlayer(scorers[0].PlayerId).Name + " · " + scorers[0].Goals + " gols");
            if (summary.BestPlayerId > 0)
                Prize(list, Trophy(level), "Craque", app.Data.GetPlayer(summary.BestPlayerId).Name);
            if (summary.CoachOfYearClubId > 0)
            {
                Club club = app.Data.GetClub(summary.CoachOfYearClubId);
                Prize(list, Trophy(level), "Técnico do ano", summary.CoachOfYearClubId == record.ClubId ? "Você!" : club.CoachName + " · " + club.Name);
            }
            body.Add(list);
        }

        private static void Prize(VisualElement list, VisualElement cup, string name, string winner)
        {
            list.Add(Ui.Element("prize-line arrive",
                cup,
                Ui.Text(name, "bold t24 prize-name"),
                Ui.Text(winner, "t24 grow one-line")));
        }

        private void Board()
        {
            title.text = "Conversa com a presidência";
            SeasonRecord record = summary.Record;
            bool met = record.Position <= record.Goal;
            string words = summary.Sacked
                ? "Eu tentei segurar, mas não deu. A partir de hoje o clube segue sem você."
                : record.Champion ? "Taça no armário! Já mandei fazer a minha foto com ela."
                : met ? "Meta cumprida. Fico satisfeito. Comigo mesmo, por ter escolhido bem."
                : "A meta era " + CareerUi.Goal(record.Goal).ToLowerInvariant() + ". Passou perto, ou nem tanto. Você fica.";
            body.AddToClassList("ceremony");
            // the bottom of the drawing is kept, so the president sits above the talk
            body.Add(new CoverStage("farewell/office", 0.5f, 1f));
            body.Add(Ui.Text("Reputação " + (summary.ReputationChange >= 0 ? "subiu +" : "caiu ") +
                Math.Abs(summary.ReputationChange) + " · agora " + Career.State.Reputation, "story-plate bold t24 arrive"));
            var talk = Ui.Element("story-talk arrive",
                SeasonArt.Portrait("presi", "Astolfo", summary.Sacked ? "angry" : met ? "happy" : "worried"),
                Ui.Element("bubble message-bubble story-words",
                    Ui.Text("Astolfo", "bold t24"),
                    Ui.Text(words, "t24 message-text")));
            talk.style.alignSelf = Align.Center;
            talk.style.marginBottom = 16;
            body.Add(talk);
        }

        public override void Update(float dt)
        {
            float time = Motion.Time;
            stage.Tick(time, app.Still);
            scenery?.Tick(time, app.Still);
            for (int i = 0; i < strips.Count; i++)
                strips[i].Loop(app.Still ? 0f : time);
            for (int i = 0; i < confetti.Count; i++)
            {
                confetti[i].style.display = app.Still ? DisplayStyle.None : DisplayStyle.Flex;
                confetti[i].Loop(time + i * 0.13f);
                float fall = (time * (120f + i % 5 * 30f) + i * 97f) % 900f;
                confetti[i].style.top = Motion.Snap(fall);
            }
        }

        public override void Dispose()
        {
            stage.Dispose();
        }
    }
}
