using System;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The screen animations of art.md, in pixel steps. All of them run on a <see cref="Motion"/>.</summary>
    public static class Fx
    {
        private const float EnterTime = 0.25f, CountTime = 0.4f;

        public static void Move(VisualElement element, float x, float y) =>
            element.style.translate = new Translate(Motion.Snap(x), Motion.Snap(y));

        /// <summary>A panel rises in five steps, each one a little after the one before.</summary>
        public static void Enter(Motion motion, VisualElement element, int index, float wait = 0f)
        {
            motion.Tween(EnterTime, t =>
            {
                element.style.opacity = t > 0f ? 1f : 0f;
                Move(element, 0f, 40f * (1f - Motion.Quantize(t, 5)));
            }, wait + Motion.Stagger(index));
        }

        /// <summary>Slides in from an offset and stops, in 4 px steps.</summary>
        public static void Slide(Motion motion, VisualElement element, float fromX, float fromY, float duration,
            float delay = 0f, Action done = null)
        {
            motion.Tween(duration, t => Move(element, fromX * (1f - t), fromY * (1f - t)), delay, done);
        }

        /// <summary>A balloon opens in three frames, with its whole text.</summary>
        public static void Pop(Motion motion, VisualElement element, float delay = 0f)
        {
            motion.Tween(0.2f, t =>
            {
                element.style.opacity = t > 0f ? 1f : 0f;
                float size = t >= 1f ? 1f : t < 0.5f ? 0.5f : 0.75f;
                element.style.scale = new Scale(new Vector3(size, size, 1f));
            }, delay);
        }

        /// <summary>A number counts up to its value, from the one it shows now, and blinks once.</summary>
        public static void CountUp(Motion motion, Label label, int to, string suffix = "", float delay = 0f, int from = 0)
        {
            if (motion.Reduced)
            {
                label.text = to + suffix;
                return;
            }
            int shown = int.MinValue;
            motion.Tween(CountTime, t =>
            {
                int value = Motion.CountUp(from, to, t);
                if (value == shown)
                    return;
                shown = value;
                label.text = value + suffix;
            }, delay, () =>
            {
                label.text = to + suffix;
                motion.Tween(0.16f, t => label.style.opacity = t < 1f && t > 0f ? 0.25f : 1f);
            });
        }

        /// <summary>The score plate turns: the strip covers it while the number changes.</summary>
        public static void Flip(Motion motion, Strip cover, Action change)
        {
            bool changed = false;
            motion.Tween(0.3f, t =>
            {
                if (t >= 0.5f && !changed)
                {
                    changed = true;
                    change();
                }
                cover.style.visibility = t > 0f && t < 1f ? Visibility.Visible : Visibility.Hidden;
                cover.Play(t);
            });
        }
    }

    /// <summary>A light that runs across the main button every six seconds, drawn in pixel steps.</summary>
    public sealed class Shine
    {
        private readonly VisualElement button;
        private float x = -1f;

        public Shine(VisualElement button)
        {
            this.button = button;
            button.generateVisualContent += Draw;
        }

        public void Update(float time, bool still)
        {
            float width = button.layout.width;
            float t = (time % 6f) / 0.5f;
            float next = still || t >= 1f || float.IsNaN(width) ? -1f : Motion.Snap(16f + (width - 80f) * t);
            if (next == x)
                return;
            x = next;
            button.MarkDirtyRepaint();
        }

        private void Draw(MeshGenerationContext context)
        {
            if (x < 0f)
                return;
            Painter2D painter = context.painter2D;
            painter.fillColor = new Color(1f, 1f, 1f, 0.35f);
            int rows = Mathf.Max(0, (int)((button.layout.height - 28f) / 4f));
            for (int row = 0; row < rows; row++)
                Ui.Block(painter, x + Mathf.Min(32f, (rows - row) * 4f), 12f + row * 4f, 16f, 4f);
        }
    }
}
