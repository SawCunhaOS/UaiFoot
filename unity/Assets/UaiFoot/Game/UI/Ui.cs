using System;
using System.Text;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;
using Position = UaiFoot.Core.Position;

namespace UaiFoot.Game
{
    public static class Ui
    {
        public static VisualElement Element(string classes, params VisualElement[] children)
        {
            var element = new VisualElement();
            AddClasses(element, classes);
            foreach (VisualElement child in children)
                element.Add(child);
            return element;
        }

        public static Label Text(string text, string classes = null)
        {
            var label = new Label(text);
            AddClasses(label, classes);
            return label;
        }

        public static Button Button(string text, Action click, string classes = null)
        {
            var button = new Button(click) { text = text };
            button.AddToClassList("btn");
            AddClasses(button, classes);
            return button;
        }

        private static void AddClasses(VisualElement element, string classes)
        {
            if (string.IsNullOrEmpty(classes))
                return;
            foreach (string name in classes.Split(' '))
                element.AddToClassList(name);
        }

        public static Color Color(string hex) => (Color)KitPainter.Hex(hex);

        /// <summary>Black or white, whichever reads better on the colour.</summary>
        public static Color On(Color background) =>
            background.r * 0.299f + background.g * 0.587f + background.b * 0.114f > 0.55f
                ? (Color)new Color32(42, 30, 24, 255)
                : (Color)new Color32(253, 247, 232, 255);

        public static void Border(VisualElement element, Color color)
        {
            element.style.borderTopColor = color;
            element.style.borderBottomColor = color;
            element.style.borderLeftColor = color;
            element.style.borderRightColor = color;
        }

        public static VisualElement Crest(Club club)
        {
            Color primary = Color(club.PrimaryColor);
            var crest = Element("crest");
            crest.style.backgroundColor = primary;
            Border(crest, Color(club.SecondaryColor));
            var initials = Text(Initials(club.Name));
            initials.style.color = On(primary);
            crest.Add(initials);
            return crest;
        }

        public static string Initials(string name)
        {
            var result = new StringBuilder();
            foreach (string word in name.Split(new[] { ' ', '-' }, StringSplitOptions.RemoveEmptyEntries))
            {
                // skips "de", "do", "da"
                if (word.Length > 2 && result.Length < 3)
                    result.Append(char.ToUpperInvariant(word[0]));
            }
            if (result.Length < 2)
                return name.Substring(0, Math.Min(3, name.Length)).ToUpperInvariant();
            return result.ToString();
        }

        private static readonly string[] Postures = { "Retranca", "Defensiva", "Equilibrada", "Ofensiva", "Tudo ao ataque" };

        public static string PostureName(Posture posture) => Postures[(int)posture];

        public static string PositionName(Position position) => position.ToString().ToUpperInvariant();

        public static string Rating(int halfStars) =>
            halfStars <= 0 ? "s/n" : (halfStars / 2) + "," + (halfStars % 2 * 5);

        private static readonly string[] Codes =
        {
            "AC", "AL", "AM", "AP", "BA", "CE", "DF", "ES", "GO", "MA", "MG", "MS", "MT", "PA",
            "PB", "PE", "PI", "PR", "RJ", "RN", "RO", "RR", "RS", "SC", "SE", "SP", "TO",
        };

        private static readonly string[] StateNames =
        {
            "Acre", "Alagoas", "Amazonas", "Amapá", "Bahia", "Ceará", "Distrito Federal", "Espírito Santo", "Goiás",
            "Maranhão", "Minas Gerais", "Mato Grosso do Sul", "Mato Grosso", "Pará", "Paraíba", "Pernambuco", "Piauí",
            "Paraná", "Rio de Janeiro", "Rio Grande do Norte", "Rondônia", "Roraima", "Rio Grande do Sul",
            "Santa Catarina", "Sergipe", "São Paulo", "Tocantins",
        };

        public static string StateName(string state)
        {
            if (string.IsNullOrEmpty(state))
                return "Exterior";
            int index = Array.IndexOf(Codes, state);
            return index >= 0 ? StateNames[index] : state;
        }
    }
}
