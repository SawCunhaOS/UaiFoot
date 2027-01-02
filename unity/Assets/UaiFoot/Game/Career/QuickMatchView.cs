using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// The quick game: one engine step every 0.4 s, the plays in words. It stops at half time and when one
    /// of the player's men gets hurt; "Assumir" goes on live from the same minute.
    /// </summary>
    public sealed class QuickMatchView : ScreenView
    {
        private const float StepTime = 0.4f;
        private const int FeedLimit = 60;

        private readonly FriendlyMatch match;
        private readonly int side;
        private readonly Club[] clubs = new Club[2];
        private readonly Label[] score = new Label[2];
        private readonly Label clock, phase;
        private readonly ScrollView feed;
        private readonly VisualElement stop, postures, numbers;
        private readonly StatBlock statBlock;
        private readonly Button takeOver, result;
        private readonly Func<int, string> playerName, clubName;
        private float wait = StepTime;
        // plays of a penalty, told only after its window closes
        private IReadOnlyList<MatchEvent> held;
        private bool stopped, halfTimeSeen, over, left;

        public override VisualElement FirstFocus => takeOver.ClassListContains("hidden") ? result : takeOver;
        public override bool InMatch => true;

        public QuickMatchView(App app, FriendlyMatch match) : base(app, "QuickMatch")
        {
            this.match = match;
            side = app.Choice.UserSide;
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/QuickMatchStyle"));
            Get<VisualElement>("ground").Add(Ui.Stripes());
            clubs[0] = app.Data.GetClub(app.Choice.Home);
            clubs[1] = app.Data.GetClub(app.Choice.Away);
            playerName = id => app.Data.GetPlayer(id).Name;
            clubName = id => app.Data.GetClub(id).Name;

            for (int i = 0; i < 2; i++)
            {
                VisualElement head = Get<VisualElement>(i == 0 ? "head-home" : "head-away");
                Label name = Ui.NamePlate(clubs[i], "j t36");
                VisualElement crest = Ui.Crest(clubs[i], 3);
                head.Add(i == 0 ? name : crest);
                head.Add(i == 0 ? crest : name);
                score[i] = Get<Label>(i == 0 ? "score-home" : "score-away");
                score[i].text = match.Score(i).ToString();
            }
            clock = Get<Label>("clock");
            phase = Get<Label>("phase");
            feed = Get<ScrollView>("feed");
            stop = Get<VisualElement>("stop");
            postures = Get<VisualElement>("postures");
            numbers = Get<VisualElement>("numbers");
            statBlock = new StatBlock(clubs[0], clubs[1]);
            numbers.Add(statBlock);
            takeOver = Bind("take-over", TakeOver);
            result = Bind("result", SeeResult);
            // touch has no Esc
            Button leave = Bind("leave", AskLeave);
            leave.EnableInClassList("hidden", !Ui.Touch);
            DrawPostures();
        }

        public override void Enter()
        {
            app.Play("apito");
            Refresh();
            Fx.Enter(Motion, Get<VisualElement>("result-panel"), 0);
            Fx.Enter(Motion, Get<VisualElement>("feed-panel"), 1);
            Fx.Enter(Motion, Get<VisualElement>("numbers-panel"), 2);
        }

        private void DrawPostures()
        {
            postures.Clear();
            foreach (Posture value in (Posture[])Enum.GetValues(typeof(Posture)))
            {
                Posture posture = value;
                Button button = CareerUi.Button(app, Ui.PostureName(value), () =>
                {
                    CommandResult result = match.ChangePosture(posture);
                    if (result.Ok)
                        Line(Clock(), "Postura do time: " + Ui.PostureName(posture) + ".", false);
                    else
                        app.Play("erro");
                    DrawPostures();
                    Root.schedule.Execute(() => postures.Q<Button>("posture-" + (int)posture)?.Focus());
                }, "plain", "posture-" + (int)value);
                button.EnableInClassList("btn-on", match.Posture(side) == value);
                postures.Add(button);
            }
        }

        private string Clock()
        {
            MatchClock now = match.Clock;
            return now.Stoppage > 0 ? $"{now.Minute}+{now.Stoppage}'" : $"{now.Minute}'";
        }

        private void Refresh()
        {
            clock.text = Clock();
            int[] kicks = match.ShootoutScore;
            phase.text = kicks == null ? Narration.Phase(match.Phase) : $"Pênaltis: {kicks[0]} x {kicks[1]}";
            statBlock.Set(match.Stats(0), match.Stats(1), Motion);
        }

        private void Line(string minute, string text, bool goal)
        {
            var line = Ui.Element(goal ? "feed-line feed-goal" : "feed-line",
                Ui.Text(minute, "feed-min n t36"),
                Ui.Text(text, goal ? "feed-body bold" : "feed-body"));
            feed.Insert(0, line);
            while (feed.childCount > FeedLimit)
                feed.RemoveAt(feed.childCount - 1);
            Fx.Slide(Motion, line, 160f, 0f, 0.2f);
        }

        private void Step()
        {
            int from = match.Events.Count;
            IReadOnlyList<MatchEvent> events = match.Step();
            // the shootout can be taken over until its first kick
            foreach (MatchEvent e in events)
            {
                if (e.Kind == MatchEventKind.ShootoutKick && !takeOver.ClassListContains("hidden"))
                {
                    takeOver.AddToClassList("hidden");
                    result.Focus();
                }
            }
            if (PenaltyCall.Find(match.Events, from, clubs[0].Id, _ => -1) != null)
                held = events;
            else
                Tell(events);
        }

        private void Tell(IReadOnlyList<MatchEvent> events)
        {
            int hurt = -1;
            foreach (MatchEvent e in events)
            {
                bool goal = e.Kind == MatchEventKind.Goal || e.Kind == MatchEventKind.OwnGoal;
                Line(Clock(), Narration.Text(e, playerName, clubName), goal);
                if (goal)
                {
                    int scorer = match.Score(0) > int.Parse(score[0].text) ? 0 : 1;
                    app.Play(scorer == side ? "gol" : "gol-adversario");
                    for (int i = 0; i < 2; i++)
                    {
                        if (score[i].text != match.Score(i).ToString())
                            Fx.Pop(Motion, score[i]);
                        score[i].text = match.Score(i).ToString();
                    }
                }
                if (e.Kind == MatchEventKind.Injury && e.ClubId == clubs[side].Id)
                    hurt = e.PlayerId;
            }
            foreach (MatchEvent e in events)
            {
                if (e.Kind == MatchEventKind.ApproachChanged)
                    Banner(Narration.Assistant((Approach)e.Detail, e.ClubId == clubs[side].Id));
            }
            Refresh();
            if (match.Finished)
            {
                over = true;
                return;
            }
            if (match.Phase == MatchPhase.HalfTime && !halfTimeSeen)
                HalfTime();
            else if (hurt >= 0)
                Injury(hurt);
        }

        private VisualElement Stop(string heading)
        {
            stopped = true;
            stop.Clear();
            stop.RemoveFromClassList("hidden");
            var panel = Ui.Element("panel pause-panel", Ui.Text(heading, "j t48"));
            stop.Add(panel);
            Fx.Slide(Motion, panel, 0f, 40f, 0.2f);
            return panel;
        }

        private void Go()
        {
            stopped = false;
            wait = StepTime;
            stop.AddToClassList("hidden");
            takeOver.Focus();
        }

        private void HalfTime()
        {
            halfTimeSeen = true;
            app.Play("intervalo");
            VisualElement panel = Stop("Intervalo");
            Label answer = Ui.Text("O que você fala no vestiário?", "bold t24");
            panel.Add(answer);
            var row = Ui.Element("row");
            string[] labels = { "Elogiar", "Cobrar mais", "Pedir calma" };
            var talks = (TeamTalk[])Enum.GetValues(typeof(TeamTalk));
            for (int i = 0; i < talks.Length; i++)
            {
                TeamTalk talk = talks[i];
                row.Add(CareerUi.Button(app, i < labels.Length ? labels[i] : talk.ToString(), () =>
                {
                    CommandResult result = match.TeamTalk(talk);
                    answer.text = result.Ok ? "Recado dado. O time ouviu." : result.Reason;
                }, null, "talk-" + i));
            }
            panel.Add(row);
            AddApproach(panel);
            Button resume = CareerUi.Button(app, "Começar o 2º tempo", Go, "btn-primary ordinal", "resume");
            panel.Add(resume);
            AddLeave(panel);
            resume.schedule.Execute(() => resume.Focus());
        }

        // one change for the second half, free in the break
        private void AddApproach(VisualElement panel)
        {
            if (side < 0 || match.KnownApproach(side) == null)
                return;
            ApproachPicker picker = null;
            picker = new ApproachPicker(app.Choice.CareerMatch == null ? (Func<Approach, int>)null : app.Career.Rehearsal, approach =>
            {
                CommandResult result = match.ChangeApproach(approach);
                if (!result.Ok)
                {
                    app.Play("erro");
                    return;
                }
                app.Play("clique");
                picker.Mark(approach);
                Line(Clock(), $"Combinado para a volta: {ApproachUi.Name(approach).ToLowerInvariant()}.", false);
            });
            picker.Mark(match.KnownApproach(side).Value);
            panel.Add(picker);
        }

        // over the top bar: the score stays in sight and the game goes on
        private void Banner(string text)
        {
            var banner = Ui.Element("toast", Ui.Text(text, "j t36"));
            banner.pickingMode = PickingMode.Ignore;
            Root.Add(banner);
            banner.schedule.Execute(banner.RemoveFromHierarchy).StartingIn(2000);
        }

        private void Injury(int playerId)
        {
            VisualElement panel = Stop("Lesão");
            panel.Add(Ui.Text(playerName(playerId) + " se machucou.", "bold t24"));
            int replacement = Replacement(playerId);
            Button focus = null;
            if (replacement >= 0)
            {
                focus = CareerUi.Button(app, "Colocar " + CareerUi.LastName(playerName(replacement)), () =>
                {
                    CommandResult result = match.Substitute(playerId, replacement);
                    Line(Clock(), result.Ok ? "Troca: entra " + playerName(replacement) + "." : result.Reason, false);
                    Go();
                }, "btn-primary", "suggest");
                panel.Add(focus);
            }
            Button on = CareerUi.Button(app, "Seguir o jogo", Go, null, "resume");
            panel.Add(on);
            panel.Add(CareerUi.Button(app, "Assumir", TakeOver, null, "take-over-hurt"));
            AddLeave(panel);
            focus = focus ?? on;
            focus.schedule.Execute(() => focus.Focus());
        }

        // the best on the bench for the hurt man's place; -1 when he has already left or nobody can come on
        private int Replacement(int playerId)
        {
            if (match.SubstitutionsUsed(side) >= match.SubstitutionsLimit)
                return -1;
            foreach (PitchPlayer on in match.OnPitch(side))
            {
                if (on.PlayerId != playerId)
                    continue;
                int best = -1, strength = -1;
                foreach (int id in match.Bench(side))
                {
                    int here = app.Career.StrengthAt(id, on.Position);
                    if (here > strength)
                    {
                        best = id;
                        strength = here;
                    }
                }
                return best;
            }
            return -1;
        }

        private void TakeOver()
        {
            if (left)
                return;
            left = true;
            app.Show(new MatchScreen(app, match));
        }

        private void SeeResult()
        {
            if (left)
                return;
            while (!match.Finished)
                match.Step();
            Finish();
        }

        private void Finish()
        {
            left = true;
            app.Play("fim");
            app.Show(new FullTimeView(app, match));
        }

        public override void Update(float dt)
        {
            if (PenaltyWindow.Holds(app, match, Root, dt))
                return;
            if (held != null && !left)
            {
                IReadOnlyList<MatchEvent> events = held;
                held = null;
                Tell(events);
                wait = StepTime;
                return;
            }
            if (left || stopped)
                return;
            wait -= dt;
            if (wait > 0f)
                return;
            wait = StepTime;
            if (over || match.Finished)
                Finish();
            else
                Step();
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            if (CareerUi.Dismiss(Root))
            {
                wait = StepTime;
                stopped = !stop.ClassListContains("hidden");
                return true;
            }
            AskLeave();
            return true;
        }

        // the stop panels cover the top bar: on touch they carry the way out too
        private void AddLeave(VisualElement panel)
        {
            if (Ui.Touch)
                panel.Add(CareerUi.Button(app, "Abandonar", AskLeave, null, "leave-stop"));
        }

        private void AskLeave()
        {
            stopped = true;
            CareerUi.Confirm(app, Root, "Sair da partida? Ela recomeça do apito.", "Sair", () => CareerMatchFlow.Leave(app), "Continuar jogando");
            Root.Q<Button>("confirm-no").clicked += () => stopped = !stop.ClassListContains("hidden");
        }
    }
}
