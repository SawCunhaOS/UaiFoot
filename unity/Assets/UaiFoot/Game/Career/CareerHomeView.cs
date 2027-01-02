using System;
using System.Collections.Generic;
using System.Diagnostics;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;
using Position = UaiFoot.Core.Position;

namespace UaiFoot.Game
{
    /// <summary>The week: next match, the players who want a word, decisions, table, last round and confidence.</summary>
    public sealed class CareerHomeView : CareerScreen
    {
        private const int Players = 6, Bubbles = 4, Decisions = 3, Answered = 2;
        private const float RowHeight = 36f, ScoreHeight = 36f;
        // those with nothing to say do not all do the same thing
        private static readonly string[] Idle = { "juggle", "breathe", "idle", "breathe", "clap", "breathe" };
        private const int BubbleText = 22, BubbleAction = 20, PlayerScale = Art.Pixel;
        // a day goes by in this time on the strip; a touch makes the rest go at once
        private const float DayTime = 0.45f;
        private const long FrameBudgetMs = 8;

        // what the bars showed last, so a change is seen counting
        private static int shownBoard = -1, shownCrowd = -1;
        private static Career shownCareer;

        private readonly ActorStage stage = new ActorStage();
        private readonly List<(SpriteActor Actor, string Clip)> players = new List<(SpriteActor, string)>();
        private readonly VisualElement scene, decisions, table, round, confidence, next;
        private Button main;
        private VisualElement strip, dayRow;
        private SeasonStrip week, night;
        private Mascot mascot;
        private Label stripDate;
        private Image crowd;
        private Texture2D crowdPaint;
        private bool advancing, toMatch, rush;
        private float wait;
        private string notice;
        // bars whose number still has to count from what it showed last
        private readonly List<(Label Label, int From, int To)> counting = new List<(Label, int, int)>();

        public override VisualElement FirstFocus => main ?? base.FirstFocus;
        /// <summary>The days are going by.</summary>
        public bool Advancing => advancing;

        public CareerHomeView(App app) : base(app, CareerPage.Home, "CareerHome")
        {
            scene = Get<VisualElement>("scene");
            next = Get<VisualElement>("next");
            decisions = Get<VisualElement>("decisions");
            table = Get<VisualElement>("table");
            round = Get<VisualElement>("round");
            confidence = Get<VisualElement>("confidence");
            Build();
        }

        public override void Enter()
        {
            int index = 0;
            foreach (VisualElement panel in new[] { next, decisions, table, round, confidence })
                Fx.Enter(Motion, panel, index++);
            foreach (VisualElement bubble in Root.Query(className: "speech").ToList())
                Fx.Pop(Motion, bubble, 0.3f + Motion.Stagger(index++));
            Count();
        }

        // never from the constructor: the screen change clears what is moving
        private void Count()
        {
            foreach ((Label label, int from, int to) in counting)
                Fx.CountUp(Motion, label, to, "", 0.4f, from);
            counting.Clear();
        }

        private void Build()
        {
            if (!ReferenceEquals(shownCareer, Career))
            {
                shownCareer = Career;
                shownBoard = shownCrowd = -1;
            }
            BuildActions();
            BuildNext();
            BuildScene();
            BuildDecisions();
            BuildTable();
            BuildRound();
            BuildConfidence();
        }

        private Fixture MatchToday
        {
            get
            {
                Fixture fixture = Career.NextFixture;
                return fixture != null && !fixture.Played && fixture.Date == Career.State.Date ? fixture : null;
            }
        }

        private void BuildActions()
        {
            Actions.Clear();
            if (MatchToday == null)
            {
                Actions.Add(CareerUi.Button(app, "+1 dia", () => Advance(false), null, "advance-day"));
                main = CareerUi.Button(app, "Avançar até o jogo", () => Advance(true), "btn-primary", "advance-match");
                Actions.Add(main);
                return;
            }
            if (Career.CheckLineup(Career.State.Lineup).Ok)
            {
                main = CareerUi.Button(app, "Ao vivo", () => CareerMatchFlow.Open(app, true), "btn-primary", "match-live");
                Actions.Add(main);
                Actions.Add(CareerUi.Button(app, "Jogo rápido", () => CareerMatchFlow.Open(app, false), null, "match-quick"));
            }
            else
            {
                main = CareerUi.Button(app, "Arrumar escalação", () => app.Show(new SquadView(app)), "btn-primary", "fix-lineup");
                Actions.Add(main);
            }
        }

        private void BuildNext()
        {
            next.Clear();
            Fixture fixture = Career.NextFixture;
            VisualElement body = CareerUi.Card(next, "Próximo jogo", fixture == null ? "" : CareerUi.Weekday(fixture.Date) + ", " + CareerUi.ShortDate(fixture.Date), "fill-card");
            if (fixture == null)
            {
                body.Add(Ui.Text("A temporada não tem mais jogos.", "bold t24"));
                return;
            }
            bool home = fixture.Home == Career.State.ClubId;
            body.Add(Ui.Element("row versus-pair",
                Side(app.Data.GetClub(fixture.Home), home ? "Em casa · você" : "Em casa"),
                Ui.Text("×", "n t72 versus-mark"),
                Side(app.Data.GetClub(fixture.Away), home ? "Visitante" : "Visitante · você")));
            LineupCheck check = Career.CheckLineup(Career.State.Lineup);
            body.Add(Ui.Element("row",
                Art.Icon(check.Ok ? "check" : "warning", Ui.Ink),
                Ui.Text(NextLine(fixture, check.Ok), "semi check-line")));
            var tools = Ui.Element("row",
                CareerUi.Button(app, "Ajustar tática", () => app.Show(new SquadView(app)), null, "adjust"));
            // beside the button: the card has no room for one more line at 1280x720
            if (MarketUi.LastDayClock(app) is VisualElement clock)
                tools.Add(clock);
            body.Add(tools);
            body.Add(LockerRoomView.FocusLine(app));
        }

        // the card has one line: in a cup the gap in divisions takes the place of "valid", which the icon already says
        private string NextLine(Fixture fixture, bool valid)
        {
            string problem = valid ? "" : " · Escalação com problema";
            if (fixture.Cup == Cup.None)
                return fixture.Round + "ª rodada" + (valid ? " · Escalação válida" : problem);
            string steps = CupUi.Steps(Career, fixture.Home == Career.State.ClubId ? fixture.Away : fixture.Home);
            string gap = !valid || steps == null ? "" : " · " + steps;
            return CupUi.Title(app, fixture) + gap + problem;
        }

        private static VisualElement Side(Club club, string where) =>
            Ui.Element("versus-side",
                Ui.Crest(club, 3),
                Ui.Text(club.Name, "bold t24 versus-name"),
                Ui.Text(where, "semi"));

        // the players who have something to say, then the rest of the eleven
        private void BuildScene()
        {
            scene.Clear();
            stage.Dispose();
            players.Clear();
            VisualElement sky = Art.Tiled("sky");
            sky.AddToClassList("scene-sky");
            scene.Add(sky);
            AddStands();
            scene.Add(Ui.Bands("scene-turf", "#46963f", "#3e8a3c", 40 * Art.Pixel));
            var ground = Ui.Element("scene-ground");
            ground.pickingMode = PickingMode.Ignore;
            scene.Add(ground);
            var row = Ui.Element("scene-players");
            row.pickingMode = PickingMode.Ignore;
            ground.Add(row);

            IReadOnlyList<HomeLine> lines = Career.HomeLines();
            var shown = new List<(int Id, HomeLine Line)>();
            foreach (HomeLine line in lines)
            {
                if (shown.Count < Players)
                    shown.Add((line.PlayerId, line));
            }
            foreach (SlotChoice slot in Career.State.Lineup.Starters)
            {
                if (shown.Count >= Players)
                    break;
                if (slot.PlayerId >= 0 && !shown.Exists(s => s.Id == slot.PlayerId))
                    shown.Add((slot.PlayerId, null));
            }

            Club club = MyClub;
            Kit kit = club.Kits[0];
            int bubbles = 0;
            for (int i = 0; i < shown.Count; i++)
            {
                Player player = app.Data.GetPlayer(shown[i].Id);
                HomeLine line = shown[i].Line;
                var spot = Ui.Element("scene-spot");
                spot.pickingMode = PickingMode.Ignore;
                bool speaks = line != null && !string.IsNullOrEmpty(line.Text) && bubbles < Bubbles;
                if (speaks)
                {
                    // one high, one low: neighbours' balloons never overlap
                    spot.Add(Bubble(line, bubbles % 2 == 1));
                    bubbles++;
                }
                var stand = Ui.Element("scene-stand");
                stand.pickingMode = PickingMode.Ignore;
                KitColors colors = player.NaturalPosition == Position.Gol
                    ? ActorStage.KeeperColors(0, kit, club.Kits[club.Kits.Count - 1], player.Id)
                    : ActorStage.Colors(kit, player.Id);
                SpriteActor actor = stage.Add(stand, colors, PlayerScale);
                string clip = string.IsNullOrEmpty(line?.Text) ? Idle[(i + player.Id) % Idle.Length] : line.Clip;
                // each one a little behind the one before
                actor.Offset = i * 0.37f;
                actor.Play(clip);
                players.Add((actor, clip));
                if (line != null && line.MedBag)
                {
                    Image bag = Art.Picture("medbag");
                    bag.AddToClassList("scene-bag");
                    stand.Add(bag);
                }
                spot.Add(stand);
                spot.Add(PlayerCard.NameButton(app, Root, player.Id));
                row.Add(spot);
            }
            mascot = Mascot.Create();
            // first, so it walks behind the players and their names
            if (mascot != null)
                ground.Insert(0, mascot);
        }

        // the home stand behind the training pitch, its crowd in the club's colour
        private void AddStands()
        {
            var stands = Resources.Load<Texture2D>("Sprites/stands");
            if (stands == null || !stands.isReadable)
                return;
            if (crowdPaint == null)
            {
                Color32 colour = KitPainter.Hex(MyClub.PrimaryColor), black = new Color32(8, 34, 47, 255);
                crowdPaint = KitPainter.Ramp(stands, colour, Color32.Lerp(colour, black, 0.25f), Color32.Lerp(colour, black, 0.5f));
            }
            crowd = new Image { image = crowdPaint, scaleMode = ScaleMode.StretchToFill, pickingMode = PickingMode.Ignore };
            crowd.AddToClassList("scene-stands");
            Art.Crop(crowd, new Rect(0, 0, crowdPaint.width, crowdPaint.height / 2));
            scene.Add(crowd);
        }

        private VisualElement Bubble(HomeLine line, bool low)
        {
            Button bubble = CareerUi.Holder(app, () =>
            {
                if (line.Target == HomeTarget.Inbox)
                    app.Show(new InboxView(app, line.ItemId));
                else if (line.Target == HomeTarget.Squad)
                    app.Show(new SquadView(app, line.PlayerId));
            }, low ? "bubble speech speech-low" : "bubble speech",
                Ui.Text(CareerUi.Cut(line.Text, BubbleText), "bold speech-text one-line"),
                Ui.Text(CareerUi.Cut(line.Action, BubbleAction), "semi speech-action one-line"));
            bubble.name = "bubble-" + line.PlayerId;
            Image tail = Art.Picture("bubble-tail");
            tail.AddToClassList("bubble-tail");
            bubble.Add(tail);
            return bubble;
        }

        private void BuildDecisions()
        {
            decisions.Clear();
            IReadOnlyList<InboxItem> open = Career.OpenDecisions;
            VisualElement body = CareerUi.Card(decisions, "Decisões pendentes", open.Count > 0 ? open.Count.ToString() : "", "fill-card");
            foreach (Bid bid in Career.OpenBids)
            {
                Bid offer = bid;
                body.Add(CareerUi.Button(app,
                    $"Proposta por {CareerUi.LastName(Career.NameOf(offer.PlayerId))}: {MarketUi.Money(offer.Price)}",
                    () => BidWindow.Open(app, Root, offer, () =>
                    {
                        RefreshFrame();
                        KeepFocus(Build);
                    }), "decision", "bid-" + offer.Id));
            }
            // what was answered last, in the room the open ones leave
            var answered = new List<InboxItem>();
            for (int i = Career.State.Inbox.Count - 1; i >= 0 && answered.Count < Mathf.Min(Answered, Decisions - open.Count); i--)
            {
                if (Career.State.Inbox[i].Chosen >= 0)
                    answered.Add(Career.State.Inbox[i]);
            }
            if (open.Count == 0 && Career.OpenBids.Count == 0)
            {
                var talk = Ui.Element("home-talk");
                SeasonStrip tiao = SeasonArt.Picture("portrait/tiao-happy", answered.Count > 0 ? 2 : 3);
                if (tiao != null)
                    talk.Add(tiao);
                talk.Add(Ui.Element("bubble",
                    Ui.Text("Tião", "bold t24"),
                    Ui.Text("Ninguém esperando resposta, chefe. Vou passar um café.", "t24")));
                body.Add(talk);
            }
            for (int i = 0; i < Mathf.Min(Decisions, open.Count); i++)
            {
                InboxItem item = open[i];
                InboxText text = Career.Describe(item);
                int id = item.Id;
                Button line = CareerUi.Holder(app, () => app.Show(new InboxView(app, id)), "btn decision",
                    Art.Icon("inbox", Ui.Ink),
                    Ui.Element("decision-words",
                        Ui.Text(text.Title, "bold one-line"),
                        Ui.Text(text.Sender + " · até " + CareerUi.ShortDate(item.Deadline), "one-line")));
                line.name = "decision-" + id;
                body.Add(line);
            }
            foreach (InboxItem item in answered)
            {
                InboxText text = Career.Describe(item);
                int id = item.Id;
                Button line = CareerUi.Holder(app, () => app.Show(new InboxView(app, id)), "btn decision",
                    Art.Icon("check", Ui.Ink),
                    Ui.Element("decision-words",
                        Ui.Text(string.IsNullOrEmpty(text.Title) ? text.Sender : text.Title, "bold one-line"),
                        Ui.Text(text.Reply ?? text.Sender, "one-line")));
                line.name = "answered-" + id;
                body.Add(line);
            }
        }

        private void BuildTable()
        {
            table.Clear();
            int level = Career.LevelOf(Career.State.ClubId);
            IReadOnlyList<TableRow> rows = Career.Table(level);
            int played = rows.Count > 0 ? rows[0].Played : 0;
            VisualElement body = CareerUi.Card(table, CareerUi.DivisionName(app.Content, level),
                played == 0 ? "antes da estreia" : "após " + played + (played == 1 ? " rodada" : " rodadas"), "fill-card");
            int mine = 0;
            for (int i = 0; i < rows.Count; i++)
            {
                if (rows[i].ClubId == Career.State.ClubId)
                    mine = i;
            }
            // as many rows as the panel holds, around the player's club when not all fit
            Fill(body, RowHeight, rows.Count, fit =>
            {
                int first = Mathf.Clamp(mine - fit / 2, 0, rows.Count - fit);
                for (int i = first; i < first + fit; i++)
                    body.Add(TableLine(rows[i], i % 2 != 0));
            });
        }

        private VisualElement TableLine(TableRow row, bool zebra)
        {
            Club club = app.Data.GetClub(row.ClubId);
            var line = Ui.Element(zebra ? "mini-row zebra" : "mini-row",
                Ui.Text(row.Position.ToString(), "num"),
                Ui.Text(club.Name, "grow one-line semi"),
                Ui.Text(row.Points.ToString(), "bold mini-points"));
            if (row.ClubId == Career.State.ClubId)
            {
                line.AddToClassList("mine");
                Ui.Paint(line, club);
                line.Query<Label>().ForEach(label => label.style.color = Ui.On(Ui.Color(club.PrimaryColor)));
            }
            return line;
        }

        // the height of a panel is known only after its first layout
        private static void Fill(VisualElement body, float line, int count, Action<int> build)
        {
            body.style.flexBasis = 0f;
            int shown = -1;
            body.RegisterCallback<GeometryChangedEvent>(_ =>
            {
                float height = body.contentRect.height;
                if (float.IsNaN(height) || height <= 0f)
                    return;
                int fit = Mathf.Clamp(Mathf.FloorToInt(height / line), 1, count);
                if (fit == shown)
                    return;
                shown = fit;
                body.Clear();
                build(fit);
                PixelType.ApplyAll(body);
            });
        }

        private void BuildRound()
        {
            round.Clear();
            int level = Career.LevelOf(Career.State.ClubId);
            List<Fixture> last = null;
            for (int number = 19; number >= 1 && last == null; number--)
            {
                IReadOnlyList<Fixture> fixtures = Career.Round(level, number);
                if (fixtures.Count > 0 && fixtures[0].Played)
                    last = new List<Fixture>(fixtures);
            }
            // before the first round: the fixtures to come
            bool coming = last == null;
            if (coming)
                last = new List<Fixture>(Career.Round(level, 1));
            if (last.Count == 0)
                return;
            VisualElement body = CareerUi.Card(round, coming ? "Primeira rodada" : "Última rodada",
                CareerUi.ShortDate(last[0].Date), "fill-card");
            int club = Career.State.ClubId;
            // the player's own game first
            int own = last.FindIndex(f => f.Home == club || f.Away == club);
            if (own > 0)
            {
                Fixture mine = last[own];
                last.RemoveAt(own);
                last.Insert(0, mine);
            }
            Fill(body, ScoreHeight, last.Count, fit =>
            {
                for (int i = 0; i < fit; i++)
                    body.Add(ScoreLine(app, last[i], club));
            });
        }

        /// <summary>Home, score, away; the league page and the end of a match use it too.</summary>
        public static VisualElement ScoreLine(App app, Fixture fixture, int myClub)
        {
            string score = fixture.Played ? fixture.HomeGoals + "×" + fixture.AwayGoals : "×";
            if (fixture.HomePens >= 0)
                score += $" ({fixture.HomePens}×{fixture.AwayPens} p)";
            var line = Ui.Element("score-line",
                Ui.Text(app.Data.GetClub(fixture.Home).Name, "score-home one-line"),
                Ui.Text(score, "badge bold score-mid"),
                Ui.Text(app.Data.GetClub(fixture.Away).Name, "score-away one-line"));
            line.EnableInClassList("score-mine", fixture.Home == myClub || fixture.Away == myClub);
            return line;
        }

        private void BuildConfidence()
        {
            confidence.Clear();
            CareerState state = Career.State;
            VisualElement body = CareerUi.Card(confidence, "Confiança", "", "fill-card");
            Bar(body, "Diretoria", state.Board, shownBoard);
            Bar(body, "Torcida", state.Crowd, shownCrowd);
            shownBoard = state.Board;
            shownCrowd = state.Crowd;
            if (state.Pressure == BoardPressure.Ultimatum)
                body.Add(Ui.Text("Ultimato: " + state.PressurePoints + " pontos em " + state.PressureGames + " jogos", "badge bold warn-line"));
            else if (state.Pressure == BoardPressure.Alert)
                body.Add(Ui.Text("A diretoria está de olho", "badge bold warn-line"));
        }

        private void Bar(VisualElement body, string name, int value, int before)
        {
            Label number = Ui.Text((before < 0 ? value : before).ToString(), "n t36");
            VisualElement meter = Ui.Meter(Mathf.RoundToInt(value / 10f));
            meter.AddToClassList(value >= 40 ? "meter-good" : "meter-warn");
            var head = Ui.Element("bar-head", Ui.Text(name, "bold grow"), number);
            SeasonStrip face = SeasonArt.Face(name == "Torcida" ? "crowd" : "board", value);
            if (face != null)
                head.Insert(0, face);
            body.Add(head);
            body.Add(meter);
            if (before >= 0 && before != value)
                counting.Add((number, before, value));
        }

        private void Advance(bool untilMatch)
        {
            if (advancing)
                return;
            advancing = true;
            toMatch = untilMatch;
            rush = Motion.Reduced;
            wait = 0f;
            notice = null;
            Content.SetEnabled(false);
            Actions.SetEnabled(false);

            strip = Ui.Element("day-strip panel");
            stripDate = Ui.Text("", "j t36");
            dayRow = Ui.Element("day-picture");
            week = SeasonArt.Picture("days/week");
            night = SeasonArt.Picture("days/day-pass");
            if (week != null)
                dayRow.Add(week);
            if (night != null)
            {
                night.AddToClassList("day-night");
                night.style.visibility = Visibility.Hidden;
                dayRow.Add(night);
            }
            strip.Add(stripDate);
            strip.Add(dayRow);
            Root.Add(strip);
            DrawStrip();
            Fx.Slide(Motion, strip, 0f, -200f, 0.2f);
        }

        // the week over the town: one picture per weekday, the match day's has the flags out
        private void DrawStrip()
        {
            int today = Career.State.Date;
            Fixture fixture = Career.NextFixture;
            int days = fixture == null ? -1 : fixture.Date - today;
            stripDate.text = CareerUi.Date(today) + (days == 0 ? " · dia de jogo" : days > 0 ? " · jogo em " + days + (days == 1 ? " dia" : " dias") : "");
            // Monday is the first frame
            week?.Frame(days == 0 ? 6 : ((int)CareerUi.ToDate(today).DayOfWeek + 6) % 7);
        }

        // a night falls and breaks between two days
        private void Night()
        {
            if (night == null)
                return;
            bool passing = advancing && !rush && wait > 0f;
            night.style.visibility = passing ? Visibility.Visible : Visibility.Hidden;
            if (passing)
                night.Play(1f - wait / DayTime);
        }

        private void StepDays(float dt)
        {
            var clock = Stopwatch.StartNew();
            wait -= dt;
            while (advancing && (rush || wait <= 0f))
            {
                wait = DayTime;
                AdvanceStop stop = Career.AdvanceDay();
                app.Play("clique");
                DrawStrip();
                if (stop != AdvanceStop.None || !toMatch)
                    Stop(stop);
                else if (!rush || clock.ElapsedMilliseconds >= FrameBudgetMs)
                    break;
            }
        }

        private void Stop(AdvanceStop stop)
        {
            advancing = false;
            Motion.Finish();
            strip.RemoveFromHierarchy();
            Content.SetEnabled(true);
            Actions.SetEnabled(true);
            app.SaveCareer();
            if (stop == AdvanceStop.Sacked || stop == AdvanceStop.SeasonOver)
            {
                app.ShowCareer();
                return;
            }
            if (stop == AdvanceStop.Decision)
                notice = Career.OpenBids.Count > 0 ? "Chegou proposta por um jogador seu." : "Chegou um recado que pede resposta.";
            else if (stop == AdvanceStop.Notice)
                notice = "A diretoria tem um aviso na caixa de entrada.";
            else if (stop == AdvanceStop.MatchDay)
                notice = "É dia de jogo!";
            RefreshFrame();
            Build();
            Count();
            if (notice != null)
                Toast(notice);
            foreach (VisualElement bubble in Root.Query(className: "speech").ToList())
                Fx.Pop(Motion, bubble);
            Root.schedule.Execute(() => main?.Focus());
        }

        private void Toast(string text)
        {
            var toast = Ui.Element("toast career-toast", Ui.Text(text, "bold t24"));
            toast.pickingMode = PickingMode.Ignore;
            Root.Add(toast);
            Fx.Slide(Motion, toast, 0f, -160f, 0.25f);
            toast.schedule.Execute(toast.RemoveFromHierarchy).ExecuteLater(2600);
        }

        /// <summary>A key or a click while the days run: they finish at once.</summary>
        public override void Skip()
        {
            rush = advancing;
            base.Skip();
        }

        public override void Update(float dt)
        {
            base.Update(dt);
            if (advancing)
            {
                StepDays(dt);
                Night();
            }
            mascot?.Tick(Mathf.Min(dt, 0.1f), app.Still);
            float time = Motion.Time;
            for (int i = 0; i < players.Count; i++)
                players[i].Actor.Play(app.Still ? "breathe" : players[i].Clip);
            stage.Tick(time, app.Still);
            if (crowd != null)
            {
                int frame = app.Still ? 0 : (int)(time * 2f) % 2;
                Art.Crop(crowd, new Rect(0, frame * crowdPaint.height / 2, crowdPaint.width, crowdPaint.height / 2));
            }
        }

        public override void Dispose()
        {
            stage.Dispose();
            if (crowdPaint != null)
                UnityEngine.Object.Destroy(crowdPaint);
        }
    }
}
