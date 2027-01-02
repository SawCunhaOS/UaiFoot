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
    }
}
