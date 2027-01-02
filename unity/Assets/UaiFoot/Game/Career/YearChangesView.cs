using System;
using System.Collections.Generic;
using System.Linq;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>Who changed over the break (E04-07): grew, fell, stopped and arrived, before the new year's home.</summary>
    public sealed class YearChangesView : ScreenView
    {
        private const int Stars = 3;

        private readonly Action then;
        private readonly ActorStage stage = new ActorStage();
        private readonly Button done;
        private float time;

        public override VisualElement FirstFocus => done;

        /// <param name="then">What comes next; see <see cref="Career.YearChanges"/> for whether to open it at all.</param>
        public YearChangesView(App app, Action then) : base(app, "Stage")
        {
            this.then = then;
            MarketUi.Style(Root);
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/ExtrasStyle"));
            Get<VisualElement>("ground").Add(new CoverStage("market/entrance", 0.5f, 1f));
            VisualElement body = Get<VisualElement>("body");

            IReadOnlyList<YearChange> changes = app.Career.YearChanges;
            var best = changes.Where(c => c.Kind == YearChangeKind.Grew)
                .OrderByDescending(c => c.After - c.Before).Take(Stars).ToList();
            var men = Ui.Element("year-stars");
            Club club = app.Data.GetClub(app.Career.State.ClubId);
            foreach (YearChange change in best)
            {
                SpriteActor man = stage.Add(men, ActorStage.Colors(club.Kits[0], app.Career.LookOf(change.PlayerId)), 4);
                man.Play("celebrate");
            }

            var columns = Ui.Element("year-columns",
                Column("Cresceu", changes, "market/icon-up", YearChangeKind.Grew),
                Column("Caiu", changes, "market/icon-down", YearChangeKind.Fell),
                Column("Parou ou saiu", changes, "market/icon-retired", YearChangeKind.Retired, YearChangeKind.Left),
                Column("Chegou", changes, "market/icon-free", YearChangeKind.Arrived));
            done = CareerUi.Button(app, "Começar o ano", then, "btn-primary t36", "year-done");
            var panel = Ui.Element("panel year-panel", Ui.Text("Quem mudou", "j t48 year-title"));
            if (changes.Count == 0)
            {
                panel.Add(Ui.Element("year-nobody",
                    SeasonArt.Portrait("tiao", "Tião", "happy", 6),
                    Ui.Text("Tião: o grupo voltou igualzinho, chefe. Nem um corte de cabelo novo.", "semi t36 year-said")));
            }
            else
            {
                panel.Add(men);
                panel.Add(columns);
            }
            panel.Add(done);
            body.Add(panel);
        }

        private static VisualElement Column(string title, IReadOnlyList<YearChange> changes, string icon,
            params YearChangeKind[] kinds)
        {
            var list = new ScrollView();
            list.AddToClassList("grow");
            foreach (YearChange change in changes.Where(c => kinds.Contains(c.Kind)))
            {
                bool both = change.Kind == YearChangeKind.Grew || change.Kind == YearChangeKind.Fell;
                int strength = change.Kind == YearChangeKind.Arrived ? change.After : change.Before;
                list.Add(Ui.Element("year-line",
                    Ui.Text(change.Name, "year-name one-line"),
                    Ui.Text(both ? change.Before + " → " + change.After : strength.ToString(), "bold")));
            }
            if (list.childCount == 0)
                list.Add(Ui.Text("Ninguém.", "year-name"));
            return Ui.Element("year-column",
                Ui.Element("year-head", ApproachUi.Piece(icon, 2), Ui.Text(title, "j t36")), list);
        }

        public override void Update(float dt)
        {
            time += Mathf.Min(dt, 0.1f);
            stage.Tick(time, app.Still);
        }

        public override bool Key(KeyCode key)
        {
            if (key != KeyCode.Escape)
                return false;
            then();
            return true;
        }

        public override void Dispose() => stage.Dispose();
    }
}
