using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// A front page of O Coador: it spins in, the headline is typed, and any key or click passes it. Used after a round,
    /// at the big moments and to read a cutting again in the gallery.
    /// </summary>
    public sealed class NewspaperView : ScreenView
    {
        private const float SpinTime = 0.7f, LetterTime = 0.03f;
        private const int Scale = 4;

        private readonly Clipping page;
        private readonly Career career;
        private readonly Action done;
        private readonly VisualElement body;
        private readonly Button go;
        private ArtStage sheet;
        private SeasonStrip spin, boy;
        private Label headline;
        private string full = "";
        private bool left;

        public override VisualElement FirstFocus => go;

        public NewspaperView(App app, Career career, Clipping page, Action done) : base(app, "Stage")
        {
            this.page = page;
            this.career = career;
            this.done = done;
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Career"));
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Story"));
            Get<VisualElement>("ground").Add(Ui.Stripes());
            body = Get<VisualElement>("body");
            Print();
            go = CareerUi.Button(app, Ui.Words("Qualquer tecla continua", "Toque para continuar"), Leave, "btn-primary paper-go", "paper-next");
            body.Add(go);
            Root.RegisterCallback<ClickEvent>(e => Leave());
        }

        public override void Enter()
        {
            spin = SeasonArt.Picture("paper/spin", Scale);
            if (spin == null || app.Still)
            {
                Type();
                return;
            }
            sheet.style.display = DisplayStyle.None;
            body.Insert(0, spin);
            app.Play("clique");
            Motion.Tween(SpinTime, t => spin.Play(t), 0f, () =>
            {
                spin.RemoveFromHierarchy();
                sheet.style.display = DisplayStyle.Flex;
                Type();
            });
        }

        // the headline comes out of the typewriter letter by letter
        private void Type()
        {
            if (app.Still)
            {
                headline.text = full;
                return;
            }
            Motion.Tween(full.Length * LetterTime, t => headline.text = full.Substring(0, (int)(t * full.Length)));
        }

        public override void Update(float dt) => boy?.Loop(app.Still ? 0f : Motion.Time);

        public override bool Key(KeyCode key)
        {
            Leave();
            return true;
        }

        private void Leave()
        {
            // a key and the click it makes on the focused button must not pass two pages
            if (left)
                return;
            left = true;
            app.Play("clique");
            done();
        }

        private Label Words(RectInt box, string text, int size, string classes = null)
        {
            Label label = Ui.Text(text, "paper-words " + classes);
            label.style.fontSize = Ui.Touch ? Mathf.Max(24, size) : size;
            return sheet.Fit(label, box);
        }

        private void Print()
        {
            sheet = new ArtStage("paper/sheet", Scale);
            sheet.AddToClassList("paper-sheet");
            body.Add(sheet);
            string coach = career.State.CoachName;
            (string title, string subtitle) = Paper.Story(career.Content, page, coach);

            RectInt mast = sheet.Box("masthead", 14, 10, 272, 34);
            Words(mast, Paper.Name, 72, "j paper-centre");
            // the ears sit beside the name, on two lines, inside the ball ornaments
            Words(new RectInt(mast.x + 16, mast.y + 5, 76, 24), Paper.Ear(page), 18, "semi");
            Words(new RectInt(mast.xMax - 92, mast.y + 5, 76, 24), Paper.Motto, 18, "semi paper-right");
            Words(sheet.Box("dateline", 14, 47, 272, 9),
                CareerUi.Date(page.Date) + "  ·  " + Paper.Price(page), 20, "semi paper-centre");
            full = title;
            // a long headline takes two lines: smaller, so both fit
            headline = Words(sheet.Box("headline", 14, 60, 272, 26), "", title.Length > 30 ? 48 : title.Contains("º") ? 64 : 72,
                // Jersey draws º like o
                title.Contains("º") ? "bold paper-centre paper-headline" : "j paper-centre paper-headline");
            headline.name = "paper-headline";

            RectInt photo = sheet.Box("photo", 17, 92, 120, 80);
            // a photo of the long career that is not there leaves the place to the usual one
            SeasonStrip picture = LongPhoto() ?? SeasonArt.Picture("paper/" + Photo(), Scale);
            if (picture != null)
                sheet.Put(picture, photo.x, photo.y);
            Words(sheet.Box("caption", 14, 176, 126, 10), Score(), 24, "bold paper-centre one-line");
            Words(sheet.Box("below", 14, 190, 126, 24), subtitle, 24, "semi paper-centre");

            List<string> notes = Paper.CityNotes(page, career.State.Inbox);
            VisualElement first = Column("column1", 148), second = Column("column2", 220);
            Results(first);
            Table(second);
            if (notes.Count > 0)
                Note(first, notes[0]);
            if (notes.Count > 1)
                Note(second, notes[1]);
            if (page.Kind == PageKind.Round && notes.Count < 2)
            {
                List<string> deals = MarketUi.NewsLines(career);
                if (deals.Count > 0)
                    Note(second, string.Join("\n", deals));
            }

            if (!app.Still)
            {
                boy = SeasonArt.Picture("paper/boy", Scale);
                if (boy != null)
                {
                    boy.AddToClassList("paper-boy");
                    Root.Add(boy);
                }
            }
        }

        private VisualElement Column(string key, int x)
        {
            var column = Ui.Element("paper-column");
            return sheet.Fit(column, sheet.Box(key, x, 92, 66, 120));
        }

        private static void Note(VisualElement column, string text) =>
            column.Add(Ui.Text(text, "paper-words paper-note"));

        private void Results(VisualElement column)
        {
            if (page.Scores.Length == 0)
                return;
            column.Add(Ui.Text("Outros jogos", "paper-words bold paper-heading"));
            for (int i = 0; i + 3 < page.Scores.Length; i += 4)
            {
                column.Add(Ui.Element("paper-line",
                    Ui.Text(Ui.Initials(Club(page.Scores[i]).Name), "paper-words paper-team"),
                    Ui.Text(page.Scores[i + 2] + " x " + page.Scores[i + 3], "paper-words bold"),
                    Ui.Text(Ui.Initials(Club(page.Scores[i + 1]).Name), "paper-words paper-team paper-right")));
            }
        }

        private void Table(VisualElement column)
        {
            if (page.Table.Length == 0)
                return;
            column.Add(Ui.Text("Tabela", "paper-words bold paper-heading"));
            for (int i = 0; i + 1 < page.Table.Length; i += 2)
            {
                string weight = page.Table[i] == page.ClubId ? "paper-words bold " : "paper-words ";
                column.Add(Ui.Element("paper-line",
                    Ui.Text(page.TableFrom + i / 2 + "º", weight + "paper-place"),
                    Ui.Text(Club(page.Table[i]).Name, weight + "grow one-line"),
                    Ui.Text(page.Table[i + 1].ToString(), weight + "paper-place paper-right")));
            }
        }

        private Club Club(int id) => career.Content.Base.GetClub(id);

        private string Score()
        {
            if (page.Kind != PageKind.Round && page.Kind != PageKind.Cup)
                return Club(page.ClubId).Name;
            int home = page.Home ? page.ClubId : page.OpponentId, away = page.Home ? page.OpponentId : page.ClubId;
            int first = page.Home ? page.GoalsFor : page.GoalsAgainst, second = page.Home ? page.GoalsAgainst : page.GoalsFor;
            return Club(home).Name + " " + first + " x " + second + " " + Club(away).Name;
        }

        private SeasonStrip LongPhoto()
        {
            switch (page.Front)
            {
                case Front.ContinentTitle:
                    return SeasonArt.Picture("paper/photo-continent", Scale);
                case Front.ExPlayerCoach:
                    return SeasonArt.Picture("career/photo-excoach", Scale);
                case Front.Retirement:
                    return SeasonArt.Picture("paper/photo-farewell-coach-" + CoachFace.Of(career.State), Scale);
                default:
                    return null;
            }
        }

        private string Photo()
        {
            switch (page.Front)
            {
                case Front.Title:
                case Front.Promotion:
                case Front.ContinentTitle:
                    return "photo-trophy";
                case Front.Relegation:
                case Front.LossStreak5:
                    return "photo-rain";
                case Front.Sacking:
                case Front.Retirement:
                    return "photo-farewell";
                case Front.Presentation:
                    return "photo-signing";
                case Front.SeasonEnd:
                case Front.SeasonOpening:
                    return "photo-ventania";
                case Front.RedCard:
                    return "photo-red-card";
                case Front.KeeperHero:
                    return "photo-save";
                case Front.OwnGoalLost:
                case Front.OwnGoalWon:
                    return "photo-own-goal";
                case Front.Ultimatum:
                case Front.UltimatumMet:
                    return "photo-bench";
                case Front.Goalless:
                    return "photo-mimosa";
                default:
                    int diff = page.GoalsFor - page.GoalsAgainst;
                    return diff > 0 ? page.Derby ? "photo-crowd" : "photo-goal" : diff == 0 ? "photo-bench" : "photo-empty-stadium";
            }
        }
    }
}
