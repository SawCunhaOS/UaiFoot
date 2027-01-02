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
        private readonly Kit[] kits = new Kit[2];
        private readonly int[] shootout = new int[2];
        private readonly int[] score = new int[2];
        private readonly Motion play = new Motion();
        private readonly MatchOverlays overlays;
        private readonly StatBlock statBlock;
        private readonly Strip[] covers = new Strip[2];

        private readonly Label clock, phase, scoreHome, scoreAway, toastText, benchInfo, talkResult;
        private readonly VisualElement pitchArea, toast, talkBox, pauseBox, pausePanel, abandonPanel, bench, stats;
        private readonly ScrollView feed, benchList;
        private readonly Button pause, camera, resume, talkFirst, abandonNo;
        private readonly Button[] speeds = new Button[3];
        private readonly Button[] tabs = new Button[4];
        private readonly VisualElement way;
        private readonly Label wayNote;
        private ApproachPicker wayPicker, roomPicker;
        // asked for and not yet on the pitch
        private Approach? asked;
        private readonly List<Button> postures = new List<Button>();

        private readonly Func<int, string> playerName, clubName;
        private Posture posture;
        private MatchPhase shownPhase = (MatchPhase)(-1);
        private int selectedOut = -1;
        private int tab;
        private int toasts;
        private string benchShown;
        // who gets the focus when the list is rebuilt
        private int benchFocus = -1;

        // a penalty or the choice of the kickers covers the match, which waits: nobody updates the session
        private PenaltyScene penalty;
        private ShootoutOrderView order;
        private bool ordered;
        private int eventsSeen;
        // the pitch catching up with what the scene has just shown
        private bool catchingUp;

        public override VisualElement FirstFocus =>
            order != null ? order.FirstFocus : overlays.RoomOpen ? talkFirst : pause;
        public override bool InMatch => true;
        // during the shootout the keys reach Key(): Esc takes the kicks left at once
        // the penalty, the kickers and the locker room are drawn for the whole height
        public override int PhoneHeight => penalty != null || order != null || overlays.RoomOpen ? UiScale.MinHeight : UiScale.PhoneMinHeight;
        public override bool Cutscene => penalty != null && !penalty.InShootout;
        /// <summary>The penalty on screen, or null.</summary>
        public PenaltyScene Penalty => penalty;

        public MatchScreen(App app, FriendlyMatch match) : base(app, "Match")
        {
            MatchChoice choice = app.Choice;
            clubs[0] = app.Data.GetClub(choice.Home);
            clubs[1] = app.Data.GetClub(choice.Away);
            KitChoice.Picked picked = KitChoice.Pick(clubs[0].Kits, clubs[1].Kits);
            kits[0] = clubs[0].Kits[picked.Home];
            kits[1] = clubs[1].Kits[picked.Away];
            playerName = id => app.Data.GetPlayer(id).Name;
            clubName = id => app.Data.GetClub(id).Name;

            session = new MatchSession(app.Data, choice.Home, choice.Away, match, choice.UserSide, unchecked((int)choice.Seed));
            session.Director.Cue += OnCue;
            session.Stepped += Refresh;
            view = MatchView.Create(app.Data, session, choice.Home, choice.Away);
            // a match taken up in the middle does not stage its past again
            eventsSeen = match.Events.Count;
            if (session.UserSide >= 0)
                posture = match.Posture(session.UserSide);

            clock = Get<Label>("clock");
            phase = Get<Label>("phase");
            scoreHome = Get<Label>("score-home");
            scoreAway = Get<Label>("score-away");
            for (int side = 0; side < 2; side++)
            {
                string end = side == 0 ? "-home" : "-away";
                Label name = Get<Label>("name" + end);
                name.text = clubs[side].Name;
                Ui.Plate(name, clubs[side]);
                Get<VisualElement>("crest" + end).Add(Ui.Crest(clubs[side]));
                Get<Label>("role" + end).text =
                    (side == 0 ? "Mandante" : "Visitante") + (session.UserSide == side ? " · você" : "");
            }
            Get<Label>("ground-name").text = clubs[0].StadiumName;

            pitchArea = Get<VisualElement>("pitch-area");
            toast = Get<VisualElement>("toast");
            toastText = Get<Label>("toast-text");
            talkBox = Get<VisualElement>("talk-box");
            talkBox.RemoveFromHierarchy();
            pauseBox = Get<VisualElement>("pause-box");
            pausePanel = Get<VisualElement>("pause-panel");
            abandonPanel = Get<VisualElement>("abandon-panel");
            bench = Get<VisualElement>("bench");
            benchInfo = Get<Label>("bench-info");
            benchList = Get<ScrollView>("bench-list");
            stats = Get<VisualElement>("stats");
            feed = Get<ScrollView>("feed");
            talkResult = talkBox.Q<Label>("talk-result");
            talkBox.Q<VisualElement>("talk-bubble").Add(MatchOverlays.Tail());
            statBlock = new StatBlock(clubs[0], clubs[1]);
            stats.Add(statBlock);
            overlays = new MatchOverlays(pitchArea, play, playerName, kits[0]);
            covers[0] = Cover(scoreHome);
            covers[1] = Cover(scoreAway);
            toast.BringToFront();
            pauseBox.BringToFront();

            pause = Bind("pause", TogglePause);
            speeds[0] = Bind("speed-1", () => SetSpeed(1f));
            speeds[1] = Bind("speed-2", () => SetSpeed(2f));
            speeds[2] = Bind("speed-4", () => SetSpeed(4f));
            foreach (Button speed in speeds)
                Ui.Markable(speed);
            Bind("skip", Skip2End);
            camera = Bind("camera", ToggleCamera);
            camera.text = "Campo todo";
            tabs[0] = Bind("tab-feed", () => ShowTab(0));
            tabs[1] = Bind("tab-bench", () => ShowTab(1));
            tabs[2] = Bind("tab-stats", () => ShowTab(2));
            tabs[3] = Bind("tab-way", () => ShowTab(3));
            way = Get<VisualElement>("way");
            wayNote = Get<Label>("way-note");
            Bind("continue", () =>
            {
                TogglePause();
                pause.Focus();
            });
            Bind("settings", () => app.Push(new SettingsView(app)));
            abandonNo = Bind("abandon-no", CloseAbandon);
            // touch has no Esc
            Bind("give-up", () =>
            {
                ShowAbandon(true);
                abandonNo.Focus();
            });
            if (choice.CareerMatch != null)
                abandonPanel.Q<Label>(className: "bold").text = "A partida recomeça do apito.";
            Bind("abandon-yes", () =>
            {
                if (app.Choice.CareerMatch != null)
                {
                    CareerMatchFlow.Leave(app);
                    return;
                }
                // the next one is a new match
                app.Choice.Seed = MatchChoice.NewSeed();
                app.Show(new PreMatchView(app));
            });
            // it left the tree with the locker room: bound by hand
            resume = talkBox.Q<Button>("resume");
            resume.clicked += () =>
            {
                app.Play("clique");
                overlays.CloseRoom();
                if (session.Paused)
                    TogglePause();
                session.StartSecondHalf();
                pause.Focus();
            };

            // touch has no Esc, and the locker room covers the pause button
            Button walkOut = Ui.Button("Abandonar", () =>
            {
                app.Play("clique");
                pauseBox.RemoveFromClassList("hidden");
                ShowAbandon(true);
                abandonNo.Focus();
            }, "room-leave");
            walkOut.name = "room-leave";
            walkOut.EnableInClassList("hidden", !Ui.Touch);
            talkBox.Add(walkOut);

            BuildPostures();
            talkFirst = BuildTalks();
            BuildApproach();
            SetSpeed(Settings.MatchSpeed);
            ShowTab(0);
            app.PickedSpeed = null;
        }

        private void BuildPostures()
        {
            VisualElement row = Get<VisualElement>("posture");
            if (session.UserSide < 0)
            {
                row.Add(Ui.Text("Você está só assistindo", "semi"));
                return;
            }
            foreach (Posture value in (Posture[])Enum.GetValues(typeof(Posture)))
            {
                Button button = Ui.Button(Ui.PostureName(value), () => ChangePosture(value));
                Ui.Markable(button);
                postures.Add(button);
                row.Add(button);
            }
            MarkPosture();
        }

        // on the bench tab and beside the half-time talk
        private void BuildApproach()
        {
            if (session.UserSide < 0 || session.Match.KnownApproach(session.UserSide) == null)
            {
                tabs[3].AddToClassList("hidden");
                return;
            }
            Func<Approach, int> rehearsal = app.Choice.CareerMatch == null ? (Func<Approach, int>)null : app.Career.Rehearsal;
            wayPicker = new ApproachPicker(rehearsal, ChangeApproach);
            way.Insert(0, wayPicker);
            roomPicker = new ApproachPicker(rehearsal, ChangeApproach);
            roomPicker.AddToClassList("approach-room");
            talkBox.Add(roomPicker);
            MarkApproach();
        }

        private void ChangeApproach(Approach approach)
        {
            CommandResult result = session.Match.ChangeApproach(approach);
            if (!result.Ok)
            {
                Toast(result.Reason, false, 2.5f);
                app.Play("erro");
                return;
            }
            asked = approach;
            string name = ApproachUi.Name(approach).ToLowerInvariant();
            AddLine(ClockText(), session.AtHalfTime ? $"Combinado para a volta: {name}." : $"Combinado: {name}. Entra já já.",
                null, null);
            MarkApproach();
        }

        private void MarkApproach()
        {
            if (wayPicker == null)
                return;
            Approach shown = asked ?? session.Match.KnownApproach(session.UserSide).Value;
            wayPicker.Mark(shown);
            roomPicker.Mark(shown);
            RefreshWayNote();
        }

        private void RefreshWayNote()
        {
            if (wayPicker == null)
                return;
            Approach? theirs = session.Match.KnownApproach(1 - session.UserSide);
            string duel = theirs == null ? ""
                : "\n" + ApproachUi.DuelText(asked ?? session.Match.KnownApproach(session.UserSide).Value, theirs.Value);
            wayNote.text = (session.AtHalfTime ? "No intervalo a troca é livre."
                : session.Match.ApproachChangesLeft > 0 ? "Uma troca por tempo." : "A troca deste tempo já foi.") + duel;
        }

        private Button BuildTalks()
        {
            string[] labels = { "Elogiar", "Cobrar mais", "Pedir calma" };
            VisualElement row = talkBox.Q<VisualElement>("talks");
            Button first = null;
            var values = (TeamTalk[])Enum.GetValues(typeof(TeamTalk));
            for (int i = 0; i < values.Length; i++)
            {
                TeamTalk talk = values[i];
                Button button = Ui.Button(i < labels.Length ? labels[i] : talk.ToString(), () =>
                {
                    CommandResult result = session.TeamTalk(talk);
                    talkResult.text = result.Ok ? "Recado dado. O time ouviu." : result.Reason;
                    app.Play(result.Ok ? "clique" : "erro");
                    if (result.Ok)
                        overlays.Answer();
                    Fx.Pop(Motion, talkResult.parent);
                }, "talk");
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
                AddLine(ClockText(), "Postura do time: " + Ui.PostureName(value) + ".", null, null);
            }
            else
            {
                Toast(result.Reason, false, 2.5f);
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
            ShowAbandon(false);
            session.Paused = !session.Paused;
            pause.text = session.Paused ? "Continuar" : "Pausar";
            pause.EnableInClassList("btn-on", session.Paused);
            // the locker room already has the screen at half time
            bool box = session.Paused && !session.AtHalfTime;
            pauseBox.EnableInClassList("hidden", !box);
            if (box)
                Fx.Slide(Motion, pauseBox.ElementAt(0), 0f, 40f, 0.2f);
        }

        private bool Abandoning => !abandonPanel.ClassListContains("hidden");

        private void ShowAbandon(bool shown)
        {
            abandonPanel.EnableInClassList("hidden", !shown);
            pausePanel.EnableInClassList("hidden", shown);
        }

        private void CloseAbandon()
        {
            ShowAbandon(false);
            if (session.AtHalfTime)
            {
                pauseBox.AddToClassList("hidden");
                resume.Focus();
                return;
            }
            Get<Button>("continue").Focus();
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

        private void Skip2End()
        {
            ClosePenalty();
            CloseOrder();
            session.SkipToEnd();
            eventsSeen = session.Match.Events.Count;
        }

        // ---- penalties ----

        /// <summary>Opens the scene for a kick the last step brought; false when it brought none.</summary>
        private bool ShowPenalty()
        {
            IReadOnlyList<MatchEvent> all = session.Match.Events;
            if (all.Count == eventsSeen)
                return false;
            PenaltyCall call = PenaltyCall.Find(all, eventsSeen, clubs[0].Id, KeeperOf);
            eventsSeen = all.Count;
            if (call == null)
                return false;
            ulong seed = PenaltyScene.MatchSeed(app, clubs);
            OpenPenalty().Play(call, PenaltyChoreography.Seed(seed, call.TakerId, call.Kick), all,
                FullStaging(call.Side), app.Still, PenaltyChoreography.Night(seed, call.Shootout));
            // a long series: nothing under the scene takes the focus
            if (call.Shootout)
                Root[0].SetEnabled(false);
            return true;
        }

        private PenaltyScene OpenPenalty()
        {
            if (penalty == null)
            {
                penalty = new PenaltyScene(app, clubs, kits, playerName, session.UserSide) { SkipAll = SkipShootout };
                (Root.panel?.focusController?.focusedElement as VisualElement)?.Blur();
                Root.Add(penalty.Root);
            }
            return penalty;
        }

        private void AfterPenalty()
        {
            PenaltyCall done = penalty.Call;
            if (done != null && done.Winner >= 0)
            {
                ShowWinner(done.Winner);
                return;
            }
            CatchUp();
            // the next kick of the series takes the same scene, with no pitch in between
            if (done != null && done.Shootout && !session.Match.Finished)
            {
                session.Update(0f);
                if (ShowPenalty())
                    return;
            }
            ClosePenalty();
        }

        private void ShowWinner(int side, int marksShown = -1) => penalty.PlayWinner(side, session.Match.Events,
            session.Match.OnPitch(side), session.Match.OnPitch(1 - side), session.Match.ShootoutScore,
            FullStaging(side) || FullStaging(1 - side), app.Still, marksShown);

        // the engine takes the kicks left at once; the board then fills and the winners run
        private void SkipShootout()
        {
            if (penalty == null || !penalty.InShootout)
                return;
            int shown = penalty.KicksShown;
            CatchUp();
            for (int i = 0; i < 200 && !session.Match.Finished; i++)
            {
                session.Update(0f);
                CatchUp();
            }
            eventsSeen = session.Match.Events.Count;
            int winner = PenaltyCall.WinnerOf(session.Match.Events, clubs[0].Id);
            if (winner >= 0)
                ShowWinner(winner, shown);
            else
                ClosePenalty();
        }

        // the staging of that step runs at once: feed and score change, nothing sounds again
        private void CatchUp()
        {
            catchingUp = true;
            for (int i = 0; i < 600 && session.Director.Busy; i++)
                session.Director.Update(0.25f);
            catchingUp = false;
        }

        private void ClosePenalty()
        {
            if (penalty == null)
                return;
            penalty.Dispose();
            penalty = null;
            Root[0].SetEnabled(true);
            pause.Focus();
        }

        // the user's own kicks take their time at 1x; the rest goes by quickly
        private bool FullStaging(int side) => session.UserSide == side && session.Speed <= 1f;

        private int KeeperOf(int side)
        {
            IReadOnlyList<PitchPlayer> on = session.Match.OnPitch(side);
            for (int i = 0; i < on.Count; i++)
                if (on[i].Position == UaiFoot.Core.Position.Gol)
                    return on[i].PlayerId;
            return on[0].PlayerId;
        }

        private void OpenOrder()
        {
            order = new ShootoutOrderView(app, session.Match, session.UserSide, takers =>
            {
                CommandResult result = session.Match.OrderShootout(takers);
                if (!result.Ok)
                {
                    order.Refuse(result.Reason);
                    return;
                }
                ordered = true;
                CloseOrder();
                pause.Focus();
            });
            // the buttons under it must not take the focus
            Root[0].SetEnabled(false);
            Root.Add(order.Root);
            order.FirstFocus.schedule.Execute(() => order?.FirstFocus.Focus());
        }

        private void CloseOrder()
        {
            if (order == null)
                return;
            order.Root.RemoveFromHierarchy();
            order = null;
            Root[0].SetEnabled(true);
        }

        /// <summary>A kick that the match did not have, ending that way, for the screen tour.</summary>
        public PenaltyScene PreviewPenalty(PenaltyResult wanted)
        {
            int side = Mathf.Max(0, session.UserSide);
            IReadOnlyList<PitchPlayer> on = session.Match.OnPitch(side);
            var call = new PenaltyCall
            {
                Side = side, TakerId = on[on.Count - 1].PlayerId, KeeperId = KeeperOf(1 - side),
                Outcome = wanted == PenaltyResult.Goal ? PenaltyOutcome.Scored
                    : wanted == PenaltyResult.Saved ? PenaltyOutcome.Saved : PenaltyOutcome.Missed,
            };
            uint seed = 0;
            for (uint s = 0; s < 1000; s++)
            {
                PenaltyChoreography plan = PenaltyChoreography.For(call.Outcome, s);
                // a dive says more in a picture than a catch in the middle
                if (plan.Result == wanted && plan.Side != 0)
                {
                    seed = s;
                    break;
                }
            }
            OpenPenalty().Play(call, seed, session.Match.Events, true, app.Still, false);
            return penalty;
        }

        public void ClosePreview() => ClosePenalty();

        private void ShowTab(int index)
        {
            tab = index;
            feed.EnableInClassList("hidden", index != 0);
            bench.EnableInClassList("hidden", index != 1);
            stats.EnableInClassList("hidden", index != 2);
            way.EnableInClassList("hidden", index != 3);
            for (int i = 0; i < tabs.Length; i++)
                tabs[i].EnableInClassList("tab-on", i == index);
            if (index == 1)
                RefreshBench();
            if (index == 2)
                RefreshStats();
            if (index == 3)
                RefreshWayNote();
        }

        private string ClockText() =>
            session.Stoppage > 0 ? $"{session.Minute}+{session.Stoppage}'" : $"{session.Minute}'";

        private void Refresh()
        {
            clock.text = session.Phase == MatchPhase.PenaltyShootout ? $"{shootout[0]} x {shootout[1]}" : ClockText();
            phase.text = Narration.Phase(session.Phase);

            if (shownPhase != session.Phase)
            {
                if (session.Phase == MatchPhase.HalfTime)
                {
                    app.Play("intervalo");
                    AddLine(ClockText(), "Intervalo.", null, null);
                }
                else if ((int)shownPhase >= 0)
                {
                    app.Play("apito");
                    AddLine(ClockText(), "Bola rolando: " + Narration.Phase(session.Phase) + ".", null, null);
                }
                shownPhase = session.Phase;
            }

            if (session.AtHalfTime && !overlays.RoomOpen)
                OpenRoom();
            if (tab == 1)
                RefreshBench();
            if (tab == 2)
                RefreshStats();
            if (tab == 3)
                RefreshWayNote();
        }

        private void OpenRoom()
        {
            var eleven = new List<int>();
            foreach (PitchPlayer player in session.Match.OnPitch(session.UserSide))
                eleven.Add(player.PlayerId);
            talkResult.text = "O que você fala no vestiário?";
            overlays.OpenRoom(talkBox, kits[session.UserSide], eleven, Motion);
            MarkApproach();
            talkFirst?.Focus();
        }

        private void OnCue(MatchEvent e)
        {
            string text = Narration.Text(e, playerName, clubName);
            string minute = e.Stoppage > 0 ? $"{e.Minute}+{e.Stoppage}'" : $"{e.Minute}'";
            int side = e.ClubId == clubs[0].Id ? 0 : e.ClubId == clubs[1].Id ? 1 : -1;
            // an own goal carries the club of whoever put it in, but it counts for the other one
            int tagged = e.Kind == MatchEventKind.OwnGoal && side >= 0 ? 1 - side : side;
            AddLine(minute, text, Tag(e.Kind), tagged < 0 ? null : clubs[tagged]);

            if (e.HomeScore != score[0])
                Flip(scoreHome, 0, e.HomeScore);
            if (e.AwayScore != score[1])
                Flip(scoreAway, 1, e.AwayScore);

            bool ours = side == session.UserSide;
            if (e.Kind == MatchEventKind.ApproachChanged && ours)
            {
                asked = null;
                MarkApproach();
            }

            if (catchingUp)
            {
                if (e.Kind == MatchEventKind.ShootoutKick)
                    CountKick(e);
                return;
            }

            switch (e.Kind)
            {
                case MatchEventKind.Shot:
                    app.CrowdSwell(0.5f);
                    break;
                case MatchEventKind.DifficultSave:
                    app.CrowdSwell(0.65f);
                    break;
                case MatchEventKind.Goal:
                case MatchEventKind.OwnGoal:
                    app.CrowdSwell(1f);
                    int scorer = e.Kind == MatchEventKind.Goal ? session.Director.SideOfClub(e.ClubId) : 1 - session.Director.SideOfClub(e.ClubId);
                    app.Play(session.UserSide >= 0 && scorer != session.UserSide ? "gol-adversario" : "gol");
                    ShowGoal(scorer, e.PlayerId, minute, e.Kind == MatchEventKind.OwnGoal, e.HomeScore, e.AwayScore);
                    break;
                case MatchEventKind.YellowCard:
                    app.Play("cartao");
                    overlays.Card(false, playerName(e.PlayerId), session.Speed);
                    break;
                case MatchEventKind.StaffCard:
                    app.Play("cartao");
                    break;
                case MatchEventKind.RedCard:
                    app.Play("cartao-vermelho");
                    overlays.Card(true, playerName(e.PlayerId), session.Speed);
                    break;
                case MatchEventKind.Injury:
                    app.Play("lesao");
                    Toast(text, false, 2.5f);
                    break;
                case MatchEventKind.Substitution:
                    app.Play("substituicao");
                    if (side >= 0 && e.OtherPlayerId >= 0)
                        overlays.Substitution(kits[side], e.PlayerId, e.OtherPlayerId, session.Speed);
                    if (tab == 1)
                        RefreshBench();
                    break;
                case MatchEventKind.PenaltyAwarded:
                    app.Play("apito");
                    Toast(text, false, 2.5f);
                    break;
                case MatchEventKind.ApproachChanged:
                    Toast(Narration.Assistant((Approach)e.Detail, ours), false, 2f);
                    break;
                case MatchEventKind.DecisionReviewed:
                    Toast(text, true, 2.5f);
                    break;
                case MatchEventKind.ShootoutKick:
                    CountKick(e);
                    Toast(text, false, 2f);
                    break;
                case MatchEventKind.Walkover:
                case MatchEventKind.ExtraTimeStarted:
                case MatchEventKind.ShootoutEnded:
                    Toast(text, false, 3f);
                    break;
            }
        }

        private void CountKick(MatchEvent e)
        {
            if (e.Detail == (int)ShootoutOutcome.Scored)
                shootout[session.Director.SideOfClub(e.ClubId)]++;
            clock.text = $"{shootout[0]} x {shootout[1]}";
        }

        // the blank tile that turns over the number while it changes
        private static Strip Cover(Label plate)
        {
            var cover = new Strip("score-flip");
            cover.AddToClassList("score-cover");
            cover.style.visibility = Visibility.Hidden;
            plate.Add(cover);
            return cover;
        }

        private void Flip(Label plate, int side, int value)
        {
            score[side] = value;
            Fx.Flip(play, covers[side], () => plate.text = value.ToString());
        }

        private static string Tag(MatchEventKind kind)
        {
            switch (kind)
            {
                case MatchEventKind.Goal:
                case MatchEventKind.OwnGoal: return "Gol";
                case MatchEventKind.YellowCard: return "Amarelo";
                case MatchEventKind.RedCard: return "Vermelho";
                case MatchEventKind.Injury: return "Lesão";
                case MatchEventKind.Substitution: return "Troca";
                case MatchEventKind.ApproachChanged: return "Jeito";
                case MatchEventKind.DifficultSave: return "Defesa";
                default: return null;
            }
        }

        private static string TagClass(string tag)
        {
            switch (tag)
            {
                case "Gol": return "tag-goal";
                case "Amarelo": return "tag-yellow";
                case "Vermelho":
                case "Lesão": return "tag-red";
                default: return "tag-plain";
            }
        }

        private void ShowGoal(int side, int playerId, string minute, bool own, int home, int away)
        {
            var mates = new List<int>();
            if (!own)
                mates.Add(playerId);
            IReadOnlyList<PitchPlayer> on = session.Match.OnPitch(side);
            // the forwards are at the end of the eleven
            for (int i = on.Count - 1; i >= 0 && mates.Count < 3; i--)
            {
                if (on[i].PlayerId != playerId && on[i].Row >= 0)
                    mates.Add(on[i].PlayerId);
            }
            if (mates.Count == 0)
                mates.Add(playerId);
            string cheer = session.UserSide < 0 ? ""
                : session.UserSide == side ? $"É nosso, chefe!\n{(side == 0 ? home : away)} a {(side == 0 ? away : home)}!"
                : "Levanta a cabeça,\ntime!";
            string line = app.Data.GetPlayer(playerId).ShirtNumber + " " + playerName(playerId)
                + (own ? " (contra) · " : " · ") + minute;
            Kit ourKit = null;
            int ourId = -1;
            if (session.UserSide >= 0 && session.UserSide != side)
            {
                IReadOnlyList<PitchPlayer> mine = session.Match.OnPitch(session.UserSide);
                ourKit = kits[session.UserSide];
                ourId = mine[mine.Count - 1].PlayerId;
            }
            overlays.Goal(kits[side], clubs[side], mates, line, $"{clubs[0].Name} {home} × {away} {clubs[1].Name}",
                cheer, session.Speed, ourKit, ourId);
        }

        /// <summary>The banner without a goal, so the screen tour always has it to photograph.</summary>
        public void PreviewGoal(bool conceded = false)
        {
            int ours = Mathf.Max(0, session.UserSide);
            int side = conceded ? 1 - ours : ours;
            IReadOnlyList<PitchPlayer> on = session.Match.OnPitch(side);
            ShowGoal(side, on[on.Count - 1].PlayerId, ClockText(), false,
                score[0] + (side == 0 ? 1 : 0), score[1] + (side == 1 ? 1 : 0));
        }

        /// <summary>The boxes over the pitch without the event, for the screen tour.</summary>
        public void PreviewRedCard() =>
            overlays.Card(true, playerName(session.Match.OnPitch(0)[1].PlayerId), 1f);

        public void PreviewSubstitution() =>
            overlays.Substitution(kits[0], session.Match.OnPitch(0)[10].PlayerId, session.Match.Bench(0)[0], 1f);

        private void AddLine(string minute, string text, string tag, Club club)
        {
            var body = Ui.Element("feed-body");
            if (tag != null)
            {
                var tags = Ui.Element("feed-tags", Ui.Text(tag, "feed-tag bold " + TagClass(tag)));
                if (club != null)
                {
                    Label initials = Ui.Text(Ui.Initials(club.Name), "feed-tag bold");
                    Ui.Paint(initials, club);
                    tags.Add(initials);
                }
                body.Add(tags);
            }
            body.Add(Ui.Text(text, "feed-text"));
            var line = Ui.Element(tag == "Gol" ? "feed-line feed-goal" : "feed-line", Ui.Text(minute, "feed-min n t36"), body);
            feed.Insert(0, line);
            if (feed.childCount > FeedLimit)
                feed.RemoveAt(feed.childCount - 1);
            Fx.Slide(Motion, line, 48f, 0f, 0.2f);
        }

        private void Toast(string text, bool review, float seconds)
        {
            int number = ++toasts;
            toastText.text = text;
            toast.EnableInClassList("toast-var", review);
            toast.RemoveFromClassList("hidden");
            // stands while the match is paused
            play.After(seconds, () =>
            {
                if (number == toasts)
                    toast.AddToClassList("hidden");
            });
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

            var shown = new System.Text.StringBuilder();
            foreach (PitchPlayer player in match.OnPitch(side))
                shown.Append(',').Append(player.PlayerId);
            foreach (int id in match.Bench(side))
                shown.Append(';').Append(id);
            if (shown.ToString() != benchShown)
            {
                benchShown = shown.ToString();
                FillBench(match, side);
            }
            // choosing only repaints the row: a rebuild would lose the keyboard focus
            benchList.Query<Button>(null, "pick").ForEach(row =>
                row.EnableInClassList("pick-on", row.userData is int id && id == selectedOut));
        }

        private void FillBench(FriendlyMatch match, int side)
        {
            var focused = benchList.panel?.focusController?.focusedElement as Button;
            if (focused != null && benchList.Contains(focused) && benchFocus < 0)
                benchFocus = (int)focused.userData;
            benchList.Clear();

            benchList.Add(Ui.Text("Em campo", "list-head bold"));
            IReadOnlyList<PitchPlayer> on = match.OnPitch(side);
            for (int i = 0; i < on.Count; i++)
            {
                int id = on[i].PlayerId;
                benchList.Add(Pick(id, Ui.PositionName(on[i].Position), () =>
                {
                    selectedOut = selectedOut == id ? -1 : id;
                    RefreshBench();
                }));
            }

            benchList.Add(Ui.Text("Banco", "list-head bold"));
            IReadOnlyList<int> reserves = match.Bench(side);
            for (int i = 0; i < reserves.Count; i++)
            {
                int id = reserves[i];
                benchList.Add(Pick(id, Ui.PositionName(app.Data.GetPlayer(id).NaturalPosition), () => Substitute(id)));
            }

            if (benchFocus >= 0)
            {
                Button back = null;
                benchList.Query<Button>(null, "pick").ForEach(row =>
                {
                    if ((int)row.userData == benchFocus)
                        back = row;
                });
                back = back ?? benchList.Q<Button>(null, "pick");
                back?.schedule.Execute(() => back.Focus());
                benchFocus = -1;
            }
        }

        private Button Pick(int playerId, string position, Action click)
        {
            Player player = app.Data.GetPlayer(playerId);
            Button row = Ui.Button("", click, "pick plain");
            row.userData = playerId;
            row.Add(Ui.Text(player.ShirtNumber.ToString(), "num bold"));
            row.Add(Ui.Text(position, "pos bold"));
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
            // the focus follows whoever came on
            benchFocus = playerIn;
            RefreshBench();
        }

        private void RefreshStats() => statBlock.Set(session.Match.Stats(0), session.Match.Stats(1), Motion);

        public override void Enter()
        {
            play.Reduced = app.Still;
            // here and not in the constructor: Mount clears the screen's tweens in between
            AddLine("", "Times em campo. Vai começar!", null, null);
            app.Play("apito");
            ShowScore();
            Refresh();
            Fx.Slide(Motion, Get<VisualElement>("board"), 0f, -120f, 0.25f);
            Fx.Slide(Motion, Get<VisualElement>("side"), 480f, 0f, 0.25f, 0.04f);
            Fx.Slide(Motion, Get<VisualElement>("controls"), 0f, 112f, 0.25f, 0.08f);
        }

        // a match may be taken up with goals already in it
        private void ShowScore()
        {
            for (int side = 0; side < 2; side++)
                score[side] = session.Match.Score(side);
            scoreHome.text = score[0].ToString();
            scoreAway.text = score[1].ToString();
            int[] kicks = session.Match.ShootoutScore;
            if (kicks != null)
                kicks.CopyTo(shootout, 0);
        }

        public override void Resume()
        {
            play.Reduced = app.Still;
            if (app.PickedSpeed is int speed)
            {
                SetSpeed(speed);
                app.PickedSpeed = null;
            }
        }

        public override void Skip()
        {
            base.Skip();
            play.Finish();
            penalty?.Complete();
        }

        public override void Update(float dt)
        {
            Rect area = pitchArea.worldBound;
            Rect screen = Root.panel != null ? Root.panel.visualTree.worldBound : default;
            if (area.width > 1f && screen.width > 1f)
                view.Viewport = new Rect(area.x / screen.width, 1f - area.yMax / screen.height,
                    area.width / screen.width, area.height / screen.height);

            if (!session.Paused)
                play.Tick(Mathf.Min(dt, 0.1f));
            overlays.Update(Motion.Time, app.Still);
            view.Still = app.Still;

            if (penalty != null)
            {
                penalty.Tick(Mathf.Min(dt, 0.1f));
                if (penalty.Done)
                    AfterPenalty();
                return;
            }
            if (order != null)
                return;
            if (!ordered && session.Match.CanOrderShootout)
            {
                OpenOrder();
                return;
            }

            session.Update(dt);
            if (ShowPenalty())
                return;
            if (session.Over)
            {
                app.Play("fim");
                app.Show(new FullTimeView(app, session.Match));
            }
        }

        public override bool Key(KeyCode key)
        {
            // only during the shootout: the key has already moved the kick on
            if (penalty != null)
            {
                if (key == KeyCode.Escape)
                    SkipShootout();
                return true;
            }
            // the choice of the kickers keeps the keyboard to its own buttons
            if (order != null)
            {
                if (key != KeyCode.Escape)
                    return false;
                order.Cancel();
                return true;
            }
            // the half-time panel owns Space and Esc: the focused button gets them
            if (session.AtHalfTime && (key == KeyCode.Space || key == KeyCode.Escape))
                return false;
            // the question is answered with its own buttons; Esc is "no"
            if (Abandoning)
            {
                if (key != KeyCode.Escape)
                    return false;
                CloseAbandon();
                return true;
            }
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
                        // a second Esc while paused asks before leaving the match
                        ShowAbandon(true);
                        abandonNo.Focus();
                    }
                    else
                    {
                        TogglePause();
                    }
                    return true;
                default: return false;
            }
        }

        public override void Dispose()
        {
            session.Director.Cue -= OnCue;
            session.Stepped -= Refresh;
            penalty?.Dispose();
            overlays.Dispose();
            if (view != null)
                UnityEngine.Object.Destroy(view.gameObject);
        }
    }
}
