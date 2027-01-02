using System;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The words and drawings of the five approaches, the same on every screen.</summary>
    public static class ApproachUi
    {
        private static readonly string[] Names = { "Toque curto", "Pressão alta", "Contra-ataque", "Bola longa", "Pelas pontas" };
        private static readonly string[] Icons = { "touch", "press", "counter", "long", "wings" };

        public static string Name(Approach a) => Names[(int)a];

        /// <summary>The white 16x16 piece; "-big" after it is the 32x32 one.</summary>
        public static string Icon(Approach a) => "locker/style-" + Icons[(int)a];

        public static string FitText(ApproachFit fit) =>
            fit == ApproachFit.Natural ? "leva jeito" : fit == ApproachFit.Struggles ? "sofre" : "dá conta";

        public static string DuelText(Approach mine, Approach theirs)
        {
            switch (Approaches.Duel(mine, theirs))
            {
                case DuelResult.Won: return Name(mine) + " ganha de " + Name(theirs);
                case DuelResult.Lost: return "Cuidado: eles ganham do seu jeito";
                default: return "Nenhum jeito leva vantagem";
            }
        }

        /// <summary>The icon in one colour, at that many panel px per art pixel; empty while the art is missing.</summary>
        internal static VisualElement Picture(Approach a, int scale, Color tint)
        {
            SeasonStrip icon = SeasonArt.Picture(Icon(a), scale);
            if (icon == null)
                return Ui.Element("missing-art");
            icon.tintColor = tint;
            return icon;
        }

        /// <summary>A piece of the locker room art; an empty element while it is missing.</summary>
        internal static VisualElement Piece(string name, int scale) =>
            (VisualElement)SeasonArt.Picture(name, scale) ?? Ui.Element("missing-art");

        /// <summary>The arrow from "mine" to "theirs"; it points at who loses.</summary>
        internal static VisualElement Arrow(DuelResult duel, bool still)
        {
            SeasonStrip arrow = SeasonArt.Picture(duel == DuelResult.Even ? "locker/duel-arrow-off" : "locker/duel-arrow-on", 3);
            if (arrow == null)
                return Ui.Element("missing-art");
            if (duel == DuelResult.Lost)
                arrow.style.scale = new Scale(new Vector3(-1f, 1f, 1f));
            if (duel != DuelResult.Even && !still)
                arrow.schedule.Execute(() => arrow.Loop(Time.unscaledTime)).Every(60);
            return arrow;
        }
    }

    /// <summary>The five approaches to pick from: before the match, on the bench and in a break.</summary>
    internal sealed class ApproachPicker : VisualElement
    {
        private readonly Button[] buttons = new Button[5];
        private readonly Label caption;
        private readonly Func<Approach, int> rehearsal;
        private Approach current;

        /// <param name="rehearsal">Null where all five are equally rehearsed.</param>
        public ApproachPicker(Func<Approach, int> rehearsal, Action<Approach> pick)
        {
            this.rehearsal = rehearsal;
            AddToClassList("approach-picker");
            var row = Ui.Element("approach-row");
            for (int i = 0; i < buttons.Length; i++)
            {
                var approach = (Approach)i;
                Button button = Ui.Button("", () => pick(approach), "approach-quick plain");
                button.name = "quick-approach-" + i;
                button.RegisterCallback<FocusInEvent>(_ => caption.text = ApproachUi.Name(approach));
                button.RegisterCallback<PointerEnterEvent>(_ => caption.text = ApproachUi.Name(approach));
                button.RegisterCallback<PointerLeaveEvent>(_ => caption.text = ApproachUi.Name(current));
                button.RegisterCallback<FocusOutEvent>(_ => caption.text = ApproachUi.Name(current));
                buttons[i] = button;
                row.Add(button);
            }
            caption = Ui.Text("", "approach-caption bold");
            Add(row);
            Add(caption);
        }

        public Button Current => buttons[(int)current];

        public void Mark(Approach value)
        {
            current = value;
            caption.text = ApproachUi.Name(value);
            for (int i = 0; i < buttons.Length; i++)
            {
                var approach = (Approach)i;
                bool on = approach == value;
                buttons[i].EnableInClassList("btn-on", on);
                buttons[i].Clear();
                buttons[i].Add(ApproachUi.Picture(approach, 3, on ? Ui.Cream : Ui.Ink));
                if (rehearsal != null)
                    buttons[i].Add(Ui.Text(rehearsal(approach).ToString(), "bold"));
            }
        }
    }
}
