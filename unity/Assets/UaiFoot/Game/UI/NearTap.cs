using System;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.UIElements;
#if UNITY_WEBGL && !UNITY_EDITOR
using System.Runtime.InteropServices;
#endif

namespace UaiFoot.Game
{
    /// <summary>
    /// A finger is wider than a button on a phone: a tap that lands just beside one counts as a tap on it
    /// (docs/technical/web.md).
    /// </summary>
    public static class NearTap
    {
        /// <summary>How far from a button a tap may land, in css px of the page.</summary>
        public const float Reach = 22f;

        // buttons that destroy or give something away are only pressed by a tap on them
        private static readonly string[] finalNames = { "confirm-yes", "abandon-yes", "bid-accept", "retire-done", "slot-delete", "release-", "give-up" };
        private static readonly string[] finalWords = { "Apagar", "Encerrar", "Demitir", "Dispensar", "Abandonar", "Vender", "Rescindir", "Sair" };

        public static bool Final(string name, string text)
        {
            foreach (string start in finalNames)
                if (name != null && name.StartsWith(start, StringComparison.Ordinal))
                    return true;
            foreach (string start in finalWords)
                if (text != null && text.StartsWith(start, StringComparison.Ordinal))
                    return true;
            return false;
        }

        /// <summary>
        /// The control a tap means, or -1: when it is on one (it is pressed anyway), too far from all, about as
        /// near to two, or nearest to one that cannot be undone.
        /// </summary>
        public static int Pick(Vector2 tap, IReadOnlyList<Rect> controls, IReadOnlyList<bool> final, float reach)
        {
            int best = -1;
            float nearest = float.MaxValue, second = float.MaxValue;
            for (int i = 0; i < controls.Count; i++)
            {
                Rect box = controls[i];
                if (box.Contains(tap))
                    return -1;
                float x = Mathf.Max(box.xMin - tap.x, 0f, tap.x - box.xMax);
                float y = Mathf.Max(box.yMin - tap.y, 0f, tap.y - box.yMax);
                float distance = Mathf.Sqrt(x * x + y * y);
                if (distance < nearest)
                {
                    second = nearest;
                    nearest = distance;
                    best = i;
                }
                else if (distance < second)
                    second = distance;
            }
            if (best < 0 || nearest > reach || second - nearest < reach / 4f || final[best])
                return -1;
            return best;
        }

#if UNITY_WEBGL && !UNITY_EDITOR
        [DllImport("__Internal")] private static extern float UaiFootPixelRatio();

        public static void Watch(VisualElement root) =>
            root.RegisterCallback<PointerDownEvent>(e => Help(root, e), TrickleDown.TrickleDown);

        private static void Help(VisualElement root, PointerDownEvent e)
        {
            for (var at = e.target as VisualElement; at != null; at = at.parent)
                if (at is Button || at is TextField || at is Toggle || at is Scroller || at is Slider || at is SliderInt || at is DropdownField)
                    return;
            var buttons = new List<Button>();
            var boxes = new List<Rect>();
            var final = new List<bool>();
            root.Query<Button>().ForEach(button =>
            {
                if (!button.enabledInHierarchy || button.resolvedStyle.visibility != Visibility.Visible)
                    return;
                Rect box = button.worldBound;
                if (float.IsNaN(box.width) || box.width <= 0f || box.height <= 0f)
                    return;
                // under a window or off its list: another element answers at its middle
                VisualElement top = root.panel.Pick(box.center);
                if (top == null || top != button && top.GetFirstAncestorOfType<Button>() != button)
                    return;
                buttons.Add(button);
                boxes.Add(box);
                final.Add(Final(button.name, button.text));
            });
            int hit = Pick(e.position, boxes, final, Reach * UaiFootPixelRatio() / PixelType.Scale);
            if (hit < 0)
                return;
            e.StopImmediatePropagation();
            using (NavigationSubmitEvent submit = NavigationSubmitEvent.GetPooled())
            {
                submit.target = buttons[hit];
                buttons[hit].SendEvent(submit);
            }
        }
#else
        public static void Watch(VisualElement root) { }
#endif
    }
}
