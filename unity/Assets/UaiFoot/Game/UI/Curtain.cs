using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The screen change: the ball crosses and takes a dotted curtain with it.</summary>
    public sealed class Curtain : VisualElement
    {
        private const int Edge = 3, Tile = 16 * Art.Pixel;

        private readonly VisualElement sheet;
        private readonly Strip ball;

        public Curtain()
        {
            AddToClassList("curtain");
            pickingMode = PickingMode.Position;
            sheet = Ui.Element("curtain-sheet");
            // the dotted edges: the strip goes from a few dots to nearly solid
            for (int i = 0; i < Edge; i++)
            {
                Texture2D cell = Art.Cell("curtain", 1 + i * 2);
                for (int side = 0; side < 2; side++)
                {
                    var column = Ui.Element("curtain-column");
                    column.style.backgroundImage = cell;
                    float offset = -(Edge - i) * Tile;
                    if (side == 0)
                        column.style.left = offset;
                    else
                        column.style.right = offset;
                    sheet.Add(column);
                }
            }
            ball = new Strip("ball-roll", 8);
            ball.AddToClassList("curtain-ball");
            sheet.Add(ball);
            Add(sheet);
            style.display = DisplayStyle.None;
        }

        /// <summary>0 enters from the left, 0.5 covers the screen, 1 has left on the right.</summary>
        public void Show(float t)
        {
            style.display = t >= 1f ? DisplayStyle.None : DisplayStyle.Flex;
            float width = resolvedStyle.width;
            if (float.IsNaN(width) || width <= 0f)
                width = 2400f;
            // the dotted edge and the ball hang outside the sheet: they clear the screen too
            float travel = width + Edge * Tile + 64f;
            Fx.Move(sheet, (2f * t - 1f) * travel, 0f);
            ball.Frame((int)(t * 24f) % ball.Count);
        }
    }
}
