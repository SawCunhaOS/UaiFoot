using System;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// A work is opened (E06-02): before and after side by side, the cloth goes up, the mayor cuts the ribbon and the
    /// number of what it gives counts up. Four seconds; any key or touch ends them.
    /// </summary>
    public sealed class OpeningScene : ScreenView
    {
        private const float End = 4f, LiftAt = 1f, LiftTime = 1f, CutAt = 2.2f, CountAt = 2.8f, CountTime = 0.8f;
        private const int Scale = 2, PictureHeight = 117 * Scale;

        private readonly Action then;
        private readonly Button next;
        private readonly VisualElement cloth;
        private readonly SeasonStrip ribbon, mayor;
        private readonly Label number;
        private readonly int from, to;
        private readonly string unit;
        private float time;
        private bool done, armed, left, cut;
        private int skipFrame = -1;

        public override VisualElement FirstFocus => next;
        public override bool Cutscene => !done;

        public OpeningScene(App app, Work work, Action then) : base(app, "Stage")
        {
            this.then = then;
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/Career"));
            Root.styleSheets.Add(Resources.Load<StyleSheet>("UI/SponsorStyle"));
            Career career = app.Career;
            int clubId = career.State.ClubId, level = career.WorkLevel(clubId, work);
            ClubRules rules = app.Content.ClubRules;
            string what;
            switch (work)
            {
                case Work.Stands:
                    what = "Renda +";
                    unit = "%";
                    to = rules.GatePerStands * level;
                    from = to - rules.GatePerStands;
                    break;
                case Work.Pitch:
                    what = "Lesão em casa -";
                    unit = "%";
                    to = -rules.InjuryPerPitch * level;
                    from = to + rules.InjuryPerPitch;
                    break;
                case Work.Lockers:
                    what = "Moral de base +";
                    unit = "";
                    to = rules.MoralePerLockers * level;
                    from = to - rules.MoralePerLockers;
                    break;
                default:
                    what = "Nível ";
                    unit = "";
                    to = level;
                    from = level - 1;
                    break;
            }

            VisualElement Framed(int at, string label) => Ui.Element("opening-side",
                Ui.Element("opening-picture", StadiumScene.Picture(app, clubId, work, at, Scale)),
                Ui.Text(label, "story-plate bold t24"));
            VisualElement before = Framed(Mathf.Max(0, level - 1), "Antes"), after = Framed(level, "Depois");
            cloth = Ui.Element("opening-cloth");
            cloth.style.backgroundColor = Ui.Color(app.Data.GetClub(clubId).PrimaryColor);
            after[0].Add(cloth);

            ribbon = SeasonArt.Picture("club/ribbon", Art.Pixel);
            mayor = SeasonArt.Picture("club/mayor", Art.Pixel);
            var party = Ui.Element("opening-party");
            if (mayor != null)
                party.Add(mayor);
            if (ribbon != null)
                party.Add(ribbon);
            number = Ui.Text(from + unit, "j t72");
            next = CareerUi.Button(app, Ui.Words("Continuar", "Toque para continuar"), Leave, "btn-primary opening-go", "opening-next");

            var body = Get<VisualElement>("body");
            body.AddToClassList("opening");
            Get<VisualElement>("ground").Add(Ui.Stripes());
            body.Add(Ui.Text("Inauguração: " + ClubView.WorkName(work), "story-plate j t48"));
            body.Add(Ui.Element("opening-pair", before, after));
            body.Add(party);
            body.Add(Ui.Element("panel opening-count", Ui.Text(what, "j t48"), number));
            body.Add(next);
            Root.RegisterCallback<PointerDownEvent>(_ => armed = done && skipFrame != Time.frameCount, TrickleDown.TrickleDown);
            Root.RegisterCallback<ClickEvent>(_ =>
            {
                if (armed)
                    Leave();
            });
            if (app.Still)
            {
                time = End;
                cut = true;
            }
            Apply();
        }

        public override void Enter() => app.Play("apito");

        public override void Update(float dt)
        {
            mayor?.Loop(app.Still ? 0f : Motion.Time);
            if (done)
                return;
            time += Mathf.Min(dt, 0.1f);
            if (!cut && time >= CutAt)
            {
                cut = true;
                app.Play("torcida");
            }
            Apply();
        }

        public override void Skip()
        {
            base.Skip();
            if (done)
                return;
            skipFrame = Time.frameCount;
            time = End;
            cut = true;
            Apply();
        }

        private void Apply()
        {
            done = time >= End;
            float lift = Mathf.Clamp01((time - LiftAt) / LiftTime);
            cloth.style.height = Motion.Snap(PictureHeight * (1f - lift));
            ribbon?.Frame((int)(Mathf.Clamp01((time - CutAt) / 0.6f) * (ribbon.Count - 0.01f)));
            number.text = Motion.CountUp(from, to, Mathf.Clamp01((time - CountAt) / CountTime)) + unit;
            next.style.display = done ? DisplayStyle.Flex : DisplayStyle.None;
            if (done)
                next.schedule.Execute(() => next.Focus());
        }

        public override bool Key(KeyCode key)
        {
            if (key == KeyCode.Return || key == KeyCode.KeypadEnter || key == KeyCode.Space)
                return false;
            Leave();
            return true;
        }

        private void Leave()
        {
            if (left || !done)
                return;
            left = true;
            app.Play("clique");
            then();
        }
    }
}
