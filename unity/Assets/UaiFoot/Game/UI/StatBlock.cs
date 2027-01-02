using System;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The match numbers, one row of cells in the two club colours under each.</summary>
    public sealed class StatBlock : VisualElement
    {
        private const int Cells = 12;

        private static readonly (string Name, Func<TeamStats, int> Value)[] Rows =
        {
            ("Posse de bola (%)", s => s.PossessionPercent),
            ("Finalizações", s => s.Shots),
            ("No gol", s => s.OnTarget),
            ("Escanteios", s => s.Corners),
            ("Faltas", s => s.Fouls),
            ("Impedimentos", s => s.Offsides),
            ("Amarelos", s => s.Yellows),
            ("Vermelhos", s => s.Reds),
        };

        private static readonly Color Empty = new Color(0.2f, 0.29f, 0.35f);

        private readonly Color[] colors = new Color[2];
        private readonly Label[,] values = new Label[Rows.Length, 2];
        private readonly VisualElement[,] cells = new VisualElement[Rows.Length, Cells];
        private readonly int[,] shown = new int[Rows.Length, 2];

        public StatBlock(Club home, Club away)
        {
            colors[0] = Ui.Color(home.PrimaryColor);
            colors[1] = Ui.Color(away.PrimaryColor);
            // two clubs of the same colour: the away side takes its second one
            if (KitChoice.Separation(colors[0], colors[1]) < 20.0)
                colors[1] = Ui.Color(away.SecondaryColor);
            AddToClassList("stats");
            for (int row = 0; row < Rows.Length; row++)
            {
                values[row, 0] = Ui.Text("0", "stat-value n t36");
                values[row, 1] = Ui.Text("0", "stat-value stat-value-away n t36");
                var track = Ui.Element("stat-track");
                for (int i = 0; i < Cells; i++)
                {
                    cells[row, i] = Ui.Element("stat-cell");
                    track.Add(cells[row, i]);
                }
                Add(Ui.Element("stat",
                    Ui.Element("stat-values", values[row, 0], Ui.Text(Rows[row].Name, "stat-name"), values[row, 1]),
                    track));
                shown[row, 0] = shown[row, 1] = -1;
            }
        }

        private static void Count(Motion motion, Label label, int to) =>
            Fx.CountUp(motion, label, to, from: int.TryParse(label.text, out int now) ? now : 0);

        /// <summary>Only what changed counts again, from the number on screen.</summary>
        public void Set(TeamStats home, TeamStats away, Motion motion)
        {
            for (int row = 0; row < Rows.Length; row++)
            {
                int a = Rows[row].Value(home), b = Rows[row].Value(away);
                if (a == shown[row, 0] && b == shown[row, 1])
                    continue;
                // possession moves by a point or two every minute: counting it would only flicker
                if (row == 0)
                {
                    values[row, 0].text = a.ToString();
                    values[row, 1].text = b.ToString();
                }
                else
                {
                    if (a != shown[row, 0])
                        Count(motion, values[row, 0], a);
                    if (b != shown[row, 1])
                        Count(motion, values[row, 1], b);
                }
                shown[row, 0] = a;
                shown[row, 1] = b;
                int split = a + b == 0 ? -1 : Mathf.RoundToInt(Cells * a / (float)(a + b));
                for (int i = 0; i < Cells; i++)
                    cells[row, i].style.backgroundColor = split < 0 ? Empty : colors[i < split ? 0 : 1];
            }
        }
    }
}
