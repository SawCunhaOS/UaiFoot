using System;
using System.Collections.Generic;
using System.Text;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;
using Position = UaiFoot.Core.Position;

namespace UaiFoot.Game
{
    public static class Ui
    {
        public static readonly Color Ink = (Color)new Color32(8, 34, 47, 255);
        public static readonly Color Ivory = (Color)new Color32(235, 217, 153, 255);
        public static readonly Color Cream = (Color)new Color32(247, 238, 200, 255);

        public static VisualElement Element(string classes, params VisualElement[] children)
        {
            var element = new VisualElement();
            AddClasses(element, classes);
            foreach (VisualElement child in children)
                element.Add(child);
            return element;
        }

        /// <summary>A phone or a tablet, their browsers included: there are no keys to name.</summary>
        public static bool Touch => Forced || Device;

        /// <summary>The screen tour on a desktop, showing what a phone shows (-tour-touch).</summary>
        public static bool Forced { get; set; }

#if UNITY_WEBGL && !UNITY_EDITOR
        [System.Runtime.InteropServices.DllImport("__Internal")] private static extern int UaiFootTouch();
        private static bool? finger;
        // the browser knows a coarse pointer better than the player's user agent does
        private static bool Device => finger ?? (finger = UaiFootTouch() != 0).Value;
#else
        private static bool Device => Application.isMobilePlatform;
#endif

        public static string Words(string keys, string touch) => Touch ? touch : keys;

        private static readonly Dictionary<string, string> touchWords = new Dictionary<string, string>
        {
            { "Voltar (Esc)", "Voltar" },
            { "Pular cobranças (Esc)", "Pular cobranças" },
            { "Qualquer tecla avança", "Toque para avançar" },
            { "Pular: qualquer tecla", "Pular: toque na tela" },
            { "Esc volta", "" },
            { "Esc de novo pergunta se você quer abandonar.", "A partida espera por você." },
        };

        /// <summary>Rewrites what a layout says about keys.</summary>
        public static void AdaptToTouch(VisualElement root)
        {
            if (!Touch)
                return;
            root.Query<TextElement>().ForEach(element =>
            {
                if (touchWords.TryGetValue(element.text ?? "", out string touch))
                    element.text = touch;
            });
        }

        public static Label Text(string text, string classes = null)
        {
            var label = new Label(text) { enableRichText = false };
            AddClasses(label, classes);
            if (label.ClassListContains("n") || label.ClassListContains("j"))
                PixelType.Watch(label);
            return label;
        }

        public static Button Button(string text, Action click, string classes = null)
        {
            var button = new Button(click) { text = text };
            button.AddToClassList("btn");
            AddClasses(button, classes);
            PixelType.Watch(button);
            return button;
        }

        // a check drawn in 4 px blocks: x, y pairs
        private static readonly int[] CheckBlocks = { 0, 2, 1, 3, 2, 4, 3, 3, 4, 2, 5, 1, 6, 0 };

        private static void Check(Painter2D painter, float x, float y, Color colour)
        {
            painter.fillColor = colour;
            for (int i = 0; i < CheckBlocks.Length; i += 2)
                Block(painter, x + CheckBlocks[i] * 4f, y + CheckBlocks[i + 1] * 4f, 4f, 8f);
        }

        /// <summary>
        /// A chosen button (class "btn-on") carries a check besides its colour, on a badge over its top
        /// right corner, clear of the centred text. Drawn, not added: a text element with a child stops
        /// measuring its own text.
        /// </summary>
        public static void Markable(Button button)
        {
            button.AddToClassList("markable");
            button.generateVisualContent += context =>
            {
                if (!button.ClassListContains("btn-on"))
                    return;
                Painter2D painter = context.painter2D;
                float left = Motion.Snap(button.layout.width - 32f);
                painter.fillColor = Ink;
                Block(painter, left, -16f, 36f, 32f);
                painter.fillColor = Cream;
                Block(painter, left + 4f, -12f, 28f, 24f);
                Check(painter, left + 4f, -12f, Ink);
            };
        }

        /// <summary>
        /// A yes/no option: a button with a box that is empty or ticked. The default theme's toggle
        /// showed neither in the built game, so it is not used.
        /// </summary>
        public static Button Checkbox(string text, bool value, Action<bool> set)
        {
            bool on = value;
            var button = Button(text, null, "check");
            button.EnableInClassList("checked", on);
            button.clicked += () =>
            {
                on = !on;
                button.EnableInClassList("checked", on);
                button.MarkDirtyRepaint();
                set(on);
            };
            Box(button);
            return button;
        }

        /// <summary>The box of a yes/no button, ticked while it has the class "checked".</summary>
        public static void Box(Button button)
        {
            button.generateVisualContent += context =>
            {
                bool on = button.ClassListContains("checked");
                Painter2D painter = context.painter2D;
                float top = Motion.Snap(button.layout.height / 2f - 20f);
                painter.fillColor = Ink;
                Block(painter, 20f, top, 40f, 40f);
                painter.fillColor = on ? Color("#b85e00") : Cream;
                Block(painter, 24f, top + 4f, 32f, 32f);
                if (on)
                    Check(painter, 26f, top + 8f, Cream);
            };
        }

        public static void Block(Painter2D painter, float x, float y, float width, float height)
        {
            painter.BeginPath();
            painter.MoveTo(new Vector2(x, y));
            painter.LineTo(new Vector2(x + width, y));
            painter.LineTo(new Vector2(x + width, y + height));
            painter.LineTo(new Vector2(x, y + height));
            painter.ClosePath();
            painter.Fill();
        }

        private static void AddClasses(VisualElement element, string classes)
        {
            if (string.IsNullOrEmpty(classes))
                return;
            foreach (string name in classes.Split(' '))
                element.AddToClassList(name);
        }

        public static Color Color(string hex) => (Color)KitPainter.Hex(hex);

        /// <summary>Dark ink or cream, whichever reads better on the colour.</summary>
        public static Color On(Color background) =>
            background.r * 0.299f + background.g * 0.587f + background.b * 0.114f > 0.55f ? Ink : Cream;

        /// <summary>The club's name on a plate of its own colour.</summary>
        public static Label NamePlate(Club club, string classes = "j t36")
        {
            // long names take a second line rather than an ellipsis
            Label plate = Text(club.Name, "name-plate " + classes);
            Plate(plate, club);
            return plate;
        }

        /// <summary>Tints the white frame of a name plate with the club's colour.</summary>
        public static void Plate(VisualElement element, Club club)
        {
            Color primary = Color(club.PrimaryColor);
            element.style.unityBackgroundImageTintColor = primary;
            element.style.color = On(primary);
        }

        public static void Paint(VisualElement element, Club club)
        {
            Color primary = Color(club.PrimaryColor);
            element.style.backgroundColor = primary;
            element.style.color = On(primary);
        }

        /// <summary>The shield in three layers: field in the first colour, border in the second, shine.</summary>
        public static VisualElement Crest(Club club, int scale = 3)
        {
            var crest = Element("crest");
            crest.pickingMode = PickingMode.Ignore;
            crest.style.width = 24 * scale;
            crest.style.height = 28 * scale;
            crest.Add(Layer("crest-field", Color(club.PrimaryColor)));
            crest.Add(Layer("crest-border", Color(club.SecondaryColor)));
            crest.Add(Layer("crest-shine", new Color(1f, 1f, 1f, 0.45f)));
            var initials = Text(Initials(club.Name), "n");
            initials.style.color = On(Color(club.PrimaryColor));
            initials.style.fontSize = 10 * scale;
            crest.Add(initials);
            return crest;
        }

        private static VisualElement Layer(string piece, Color tint)
        {
            VisualElement layer = Element("layer");
            layer.style.backgroundImage = Art.Texture(piece);
            layer.style.unityBackgroundImageTintColor = tint;
            return layer;
        }

        /// <summary>Ten cells, the first ones lit: strength and volume.</summary>
        public static VisualElement Meter(int lit)
        {
            var meter = Element("meter");
            for (int i = 0; i < 10; i++)
                meter.Add(Element("meter-cell"));
            SetMeter(meter, lit);
            return meter;
        }

        public static void SetMeter(VisualElement meter, int lit)
        {
            for (int i = 0; i < meter.childCount; i++)
                meter[i].EnableInClassList("meter-on", i < lit);
        }

        /// <summary>The striped olive ground behind the menus.</summary>
        public static VisualElement Stripes() => Bands("stripes", "#58771e", "#506c1b", 128);

        private static readonly Dictionary<string, Texture2D> bands = new Dictionary<string, Texture2D>();

        /// <summary>Upright bands of two colours, each <paramref name="width"/> panel px wide.</summary>
        public static VisualElement Bands(string classes, string first, string second, int width)
        {
            if (!bands.TryGetValue(first + second, out Texture2D texture) || texture == null)
            {
                texture = new Texture2D(2, 1, TextureFormat.RGBA32, false) { filterMode = FilterMode.Point };
                texture.SetPixels32(new[] { KitPainter.Hex(first), KitPainter.Hex(second) });
                texture.Apply(false, true);
                bands[first + second] = texture;
            }
            var ground = Element(classes);
            ground.pickingMode = PickingMode.Ignore;
            ground.style.backgroundImage = texture;
            // tall tiles: few of them cover the screen
            ground.style.backgroundSize = new BackgroundSize(width * 2, 1440);
            ground.style.backgroundRepeat = new BackgroundRepeat(Repeat.Repeat, Repeat.Repeat);
            return ground;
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
