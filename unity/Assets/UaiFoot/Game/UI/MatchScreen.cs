using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    public sealed class MatchScreen : ScreenView
    {
        private const int FeedLimit = 80;

        private readonly MatchSession session;
        private readonly MatchView view;
        private readonly Club[] clubs = new Club[2];
        private readonly int[] shootout = new int[2];
        private readonly int[] score = new int[2];

        private readonly Label clock, phase, scoreHome, scoreAway, bannerText, benchInfo, talkResult;
        private readonly VisualElement pitchArea, banner, modal, bench, stats;
        private readonly ScrollView feed, benchList;
        private readonly Button pause, camera, resume, talkFirst;
        private readonly Button[] speeds = new Button[3];
        private readonly Button[] tabs = new Button[3];
        private readonly List<Button> postures = new List<Button>();

        private readonly Func<int, string> playerName, clubName;
        private Posture posture;
        private MatchPhase shownPhase = (MatchPhase)(-1);
        private float bannerLeft;
        private int selectedOut = -1;
        private int tab;
        private string benchShown;

        public override VisualElement FirstFocus => pause;

        public MatchScreen(App app, FriendlyMatch match) : base(app, "Match")
        {
            MatchChoice choice = app.Choice;
            clubs[0] = app.Data.GetClub(choice.Home);
            clubs[1] = app.Data.GetClub(choice.Away);
            playerName = id => app.Data.GetPlayer(id).Name;
            clubName = id => app.Data.GetClub(id).Name;

            session = new MatchSession(app.Data, choice.Home, choice.Away, match, choice.UserSide, unchecked((int)choice.Seed));
            session.Director.Cue += OnCue;
            session.Stepped += Refresh;
            view = MatchView.Create(app.Data, session, choice.Home, choice.Away);
            if (session.UserSide >= 0)
                posture = clubs[session.UserSide].DefaultLineup.Posture;

            clock = Get<Label>("clock");
            phase = Get<Label>("phase");
            scoreHome = Get<Label>("score-home");
            scoreAway = Get<Label>("score-away");
            Get<Label>("name-home").text = clubs[0].Name;
            Get<Label>("name-away").text = clubs[1].Name;
            Get<VisualElement>("crest-home").Add(Ui.Crest(clubs[0]));
            Get<VisualElement>("crest-away").Add(Ui.Crest(clubs[1]));

            pitchArea = Get<VisualElement>("pitch-area");
            banner = Get<VisualElement>("banner");
            bannerText = Get<Label>("banner-text");
            modal = Get<VisualElement>("modal");
            bench = Get<VisualElement>("bench");
            benchInfo = Get<Label>("bench-info");
            benchList = Get<ScrollView>("bench-list");
            stats = Get<VisualElement>("stats");
            feed = Get<ScrollView>("feed");
            talkResult = Get<Label>("talk-result");

            pause = Bind("pause", TogglePause);
            speeds[0] = Bind("speed-1", () => SetSpeed(1f));
            speeds[1] = Bind("speed-2", () => SetSpeed(2f));
            speeds[2] = Bind("speed-4", () => SetSpeed(4f));
            Bind("skip", Skip);
            camera = Bind("camera", ToggleCamera);
            camera.text = "Campo todo";
            tabs[0] = Bind("tab-feed", () => ShowTab(0));
            tabs[1] = Bind("tab-bench", () => ShowTab(1));
            tabs[2] = Bind("tab-stats", () => ShowTab(2));
            resume = Bind("resume", () =>
            {
                modal.AddToClassList("hidden");
                if (session.Paused)
                    TogglePause();
                session.StartSecondHalf();
                pause.Focus();
            });

            BuildPostures();
            talkFirst = BuildTalks();
            SetSpeed(1f);
            ShowTab(0);
            AddLine("", "Times em campo. Vai começar!", false);
            app.Play("apito");
            Refresh();
        }

        private void BuildPostures()
        {
            VisualElement row = Get<VisualElement>("posture");
            if (session.UserSide < 0)
            {
                row.Add(Ui.Text("Você está só assistindo", "s soft"));
                return;
            }
            foreach (Posture value in (Posture[])Enum.GetValues(typeof(Posture)))
            {
                Button button = Ui.Button(Ui.PostureName(value), () => ChangePosture(value));
                postures.Add(button);
                row.Add(button);
            }
            MarkPosture();
        }

        private Button BuildTalks()
        {
            string[] labels = { "Elogiar", "Cobrar mais", "Pedir calma" };
            VisualElement row = Get<VisualElement>("talks");
            Button first = null;
            var values = (TeamTalk[])Enum.GetValues(typeof(TeamTalk));
            for (int i = 0; i < values.Length; i++)
            {
                TeamTalk talk = values[i];
                Button button = Ui.Button(i < labels.Length ? labels[i] : talk.ToString(), () =>
                {
                    CommandResult result = session.TeamTalk(talk);
                    talkResult.text = result.Ok ? "Recado dado. O time ouviu." : result.Reason;
                });
                first = first ?? button;
                row.Add(button);
            }
            return first;
        }

        private void ChangePosture(Posture value)
        {
            CommandResult result = session.ChangePosture(value);
            if (result.Ok)
            {
                posture = value;
                MarkPosture();
                AddLine(ClockText(), "Postura do time: " + Ui.PostureName(value) + ".", false);
            }
            else
            {
                Banner(result.Reason, false, 2.5f);
                app.Play("erro");
            }
        }

        private void MarkPosture()
        {
            for (int i = 0; i < postures.Count; i++)
                postures[i].EnableInClassList("btn-on", i == (int)posture);
        }

        private void TogglePause()
        {
            session.Paused = !session.Paused;
            pause.text = session.Paused ? "Continuar" : "Pausar";
            pause.EnableInClassList("btn-on", session.Paused);
        }

        private void SetSpeed(float speed)
        {
            session.Speed = speed;
            for (int i = 0; i < speeds.Length; i++)
                speeds[i].EnableInClassList("btn-on", speed == 1 << i);
        }

        private void ToggleCamera()
        {
            view.WholePitch = !view.WholePitch;
            camera.text = view.WholePitch ? "Seguir a bola" : "Campo todo";
        }

        private void Skip()
        {
            session.SkipToEnd();
        }

        private void ShowTab(int index)
        {
            tab = index;
            feed.EnableInClassList("hidden", index != 0);
            bench.EnableInClassList("hidden", index != 1);
            stats.EnableInClassList("hidden", index != 2);
            for (int i = 0; i < tabs.Length; i++)
                tabs[i].EnableInClassList("btn-on", i == index);
            if (index == 1)
                RefreshBench();
            if (index == 2)
                RefreshStats();
        }

        private string ClockText() =>
            session.Stoppage > 0 ? $"{session.Minute}+{session.Stoppage}'" : $"{session.Minute}'";

        private void Refresh()
        {
            clock.text = session.Phase == MatchPhase.PenaltyShootout ? $"{shootout[0]} x {shootout[1]}" : ClockText();
            phase.text = Narration.Phase(session.Phase);
            scoreHome.text = score[0].ToString();
            scoreAway.text = score[1].ToString();

            if (shownPhase != session.Phase)
            {
                if (session.Phase == MatchPhase.HalfTime)
                {
                    app.Play("intervalo");
                    AddLine(ClockText(), "Intervalo.", false);
                }
                else if ((int)shownPhase >= 0)
                {
                    app.Play("apito");
                    AddLine(ClockText(), "Bola rolando: " + Narration.Phase(session.Phase) + ".", false);
                }
                shownPhase = session.Phase;
            }

            if (session.AtHalfTime && modal.ClassListContains("hidden"))
            {
                modal.RemoveFromClassList("hidden");
                talkResult.text = "O que você fala no vestiário?";
                talkFirst?.Focus();
            }
            if (tab == 1)
                RefreshBench();
            if (tab == 2)
                RefreshStats();
        }

        private void OnCue(MatchEvent e)
        {
            score[0] = e.HomeScore;
            score[1] = e.AwayScore;
            scoreHome.text = score[0].ToString();
            scoreAway.text = score[1].ToString();

            string text = Narration.Text(e, playerName, clubName);
            bool goal = e.Kind == MatchEventKind.Goal || e.Kind == MatchEventKind.OwnGoal;
            AddLine(e.Stoppage > 0 ? $"{e.Minute}+{e.Stoppage}'" : $"{e.Minute}'", text, goal);

            switch (e.Kind)
            {
                case MatchEventKind.Goal:
                case MatchEventKind.OwnGoal:
                    int scorer = e.Kind == MatchEventKind.Goal ? session.Director.SideOfClub(e.ClubId) : 1 - session.Director.SideOfClub(e.ClubId);
                    app.Play(session.UserSide >= 0 && scorer != session.UserSide ? "gol-adversario" : "gol");
                    Banner(text, false, 3f);
                    break;
                case MatchEventKind.YellowCard:
                case MatchEventKind.StaffCard:
                    app.Play("cartao");
                    break;
                case MatchEventKind.RedCard:
                    app.Play("cartao-vermelho");
                    Banner(text, false, 2.5f);
                    break;
                case MatchEventKind.Injury:
                    app.Play("lesao");
                    Banner(text, false, 2.5f);
                    break;
                case MatchEventKind.Substitution:
                    app.Play("substituicao");
                    if (tab == 1)
                        RefreshBench();
                    break;
                case MatchEventKind.PenaltyAwarded:
                    app.Play("apito");
                    Banner(text, false, 2.5f);
                    break;
                case MatchEventKind.DecisionReviewed:
                    Banner(text, true, 2.5f);
                    break;
                case MatchEventKind.ShootoutKick:
                    if (e.Detail == (int)ShootoutOutcome.Scored)
                        shootout[session.Director.SideOfClub(e.ClubId)]++;
                    clock.text = $"{shootout[0]} x {shootout[1]}";
                    Banner(text, false, 2f);
                    break;
                case MatchEventKind.Walkover:
                case MatchEventKind.ExtraTimeStarted:
                case MatchEventKind.ShootoutEnded:
                    Banner(text, false, 3f);
                    break;
            }
        }

        private void AddLine(string minute, string text, bool goal)
        {
            var line = Ui.Element(goal ? "feed-line feed-goal" : "feed-line",
                Ui.Text(minute, "feed-min"), Ui.Text(text, "feed-text"));
            feed.Insert(0, line);
            if (feed.childCount > FeedLimit)
                feed.RemoveAt(feed.childCount - 1);
        }

        private void Banner(string text, bool review, float seconds)
        {
            bannerText.text = text;
            banner.EnableInClassList("banner-var", review);
            banner.RemoveFromClassList("hidden");
            bannerLeft = seconds;
        }

        // Rebuilt only when something changed, so keyboard focus survives the running match.
        private void RefreshBench()
        {
            int side = session.UserSide;
            if (side < 0)
            {
                benchList.Clear();
                benchInfo.text = "Só o técnico faz trocas.";
                return;
            }
            FriendlyMatch match = session.Match;
            benchInfo.text = $"Trocas: {match.SubstitutionsUsed(side)} de {match.SubstitutionsLimit}. " +
                (selectedOut < 0 ? "Escolha quem sai." : $"Sai {playerName(selectedOut)}. Escolha quem entra.");

            string shown = selectedOut.ToString();
            foreach (PitchPlayer player in match.OnPitch(side))
                shown += "," + player.PlayerId;
            foreach (int id in match.Bench(side))
                shown += ";" + id;
            if (shown == benchShown)
                return;
            benchShown = shown;
            benchList.Clear();

            benchList.Add(Ui.Text("Em campo", "bold"));
            IReadOnlyList<PitchPlayer> on = match.OnPitch(side);
            for (int i = 0; i < on.Count; i++)
            {
                int id = on[i].PlayerId;
                Button row = Pick(id, Ui.PositionName(on[i].Position), () =>
                {
                    selectedOut = selectedOut == id ? -1 : id;
                    RefreshBench();
                });
                row.EnableInClassList("pick-on", selectedOut == id);
                benchList.Add(row);
            }

            benchList.Add(Ui.Text("Banco", "bold"));
            IReadOnlyList<int> reserves = match.Bench(side);
            for (int i = 0; i < reserves.Count; i++)
            {
                int id = reserves[i];
                benchList.Add(Pick(id, Ui.PositionName(app.Data.GetPlayer(id).NaturalPosition), () => Substitute(id)));
            }
        }

        private Button Pick(int playerId, string position, Action click)
        {
            Player player = app.Data.GetPlayer(playerId);
            Button row = Ui.Button("", click, "pick");
            row.Add(Ui.Text(player.ShirtNumber.ToString(), "num"));
            row.Add(Ui.Text(position, "pos"));
            row.Add(Ui.Text(player.Name, "squad-name one-line"));
            row.Add(Ui.Text(player.Strength.ToString(), "squad-value bold"));
            return row;
        }

        private void Substitute(int playerIn)
        {
            if (selectedOut < 0)
            {
                benchInfo.text = "Escolha primeiro quem sai.";
                return;
            }
            CommandResult result = session.Substitute(selectedOut, playerIn);
            if (!result.Ok)
            {
                benchInfo.text = result.Reason;
                app.Play("erro");
                return;
            }
            selectedOut = -1;
            RefreshBench();
        }

        private void RefreshStats()
        {
            stats.Clear();
            StatRows(stats, session.Match.Stats(0), session.Match.Stats(1));
        }

        public static void StatRows(VisualElement into, TeamStats home, TeamStats away)
        {
            Stat(into, "Posse de bola (%)", home.PossessionPercent, away.PossessionPercent);
            Stat(into, "Finalizações", home.Shots, away.Shots);
            Stat(into, "No gol", home.OnTarget, away.OnTarget);
            Stat(into, "Escanteios", home.Corners, away.Corners);
            Stat(into, "Faltas", home.Fouls, away.Fouls);
            Stat(into, "Impedimentos", home.Offsides, away.Offsides);
            Stat(into, "Amarelos", home.Yellows, away.Yellows);
            Stat(into, "Vermelhos", home.Reds, away.Reds);
        }

        private static void Stat(VisualElement into, string name, int home, int away)
        {
            var left = Ui.Element("stat-home");
            var right = Ui.Element("stat-away");
            left.style.width = Length.Percent(home + away == 0 ? 50f : 100f * home / (home + away));
            right.style.flexGrow = home + away == 0 ? 0f : 1f;
            into.Add(Ui.Element("stat",
                Ui.Element("stat-values", Ui.Text(home.ToString(), "bold"), Ui.Text(name, "s"), Ui.Text(away.ToString(), "bold")),
                Ui.Element("stat-track", left, right)));
        }

        public override void Update(float dt)
        {
            Rect area = pitchArea.worldBound;
            Rect screen = Root.panel != null ? Root.panel.visualTree.worldBound : default;
            if (area.width > 1f && screen.width > 1f)
                view.Viewport = new Rect(area.x / screen.width, 1f - area.yMax / screen.height,
                    area.width / screen.width, area.height / screen.height);

            if (bannerLeft > 0f && !session.Paused)
            {
                bannerLeft -= dt * session.Speed;
                if (bannerLeft <= 0f)
                    banner.AddToClassList("hidden");
            }

            session.Update(dt);
            if (session.Over)
            {
                app.Play("fim");
                app.Show(new FullTimeView(app, session.Match));
            }
        }

        public override bool Key(KeyCode key)
        {
            // the half-time panel owns Space and Esc: the focused button gets them
            if (session.AtHalfTime && (key == KeyCode.Space || key == KeyCode.Escape))
                return false;
            switch (key)
            {
                case KeyCode.Space: TogglePause(); return true;
                case KeyCode.Alpha1:
                case KeyCode.Keypad1: SetSpeed(1f); return true;
                case KeyCode.Alpha2:
                case KeyCode.Keypad2: SetSpeed(2f); return true;
                case KeyCode.Alpha3:
                case KeyCode.Keypad3: SetSpeed(4f); return true;
                case KeyCode.Escape:
                    if (selectedOut >= 0)
                    {
                        selectedOut = -1;
                        RefreshBench();
                    }
                    else if (tab != 0)
                    {
                        ShowTab(0);
                    }
                    else if (session.Paused)
                    {
                        // a second Esc while paused leaves the match; the next one is a new match
                        app.Choice.Seed = MatchChoice.NewSeed();
                        app.Show(new PreMatchView(app));
                    }
                    else
                    {
                        TogglePause();
                        Banner("Jogo pausado. Esc de novo abandona a partida.", false, 4f);
                    }
                    return true;
                default: return false;
            }
        }

        public override void Dispose()
        {
            session.Director.Cue -= OnCue;
            session.Stepped -= Refresh;
            if (view != null)
                UnityEngine.Object.Destroy(view.gameObject);
        }
    }
}
