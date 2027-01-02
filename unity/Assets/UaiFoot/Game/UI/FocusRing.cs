using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// One ring that goes to whatever has the focus. It is not a child of the control: that would
    /// stop a button from measuring its text.
    /// </summary>
    public sealed class FocusRing : VisualElement
    {
        // the art is 12 px thick: 8 keeps the neighbours almost clear
        private const float Gap = 8f;

        private Rect shown;

        public FocusRing()
        {
            AddToClassList("focus-ring");
            pickingMode = PickingMode.Ignore;
            style.display = DisplayStyle.None;
        }

        public void Follow(VisualElement root, Focusable focused)
        {
            Rect rect = Area(root, focused as VisualElement);
            if (rect == shown)
                return;
            shown = rect;
            style.display = rect.width > 0f ? DisplayStyle.Flex : DisplayStyle.None;
            if (rect.width <= 0f)
                return;
            // rows of a list touch each other: their ring goes inside
            float gap = focused is VisualElement element && element.ClassListContains("pick") ? 0f : Gap;
            // and never past the edge of the screen
            float left = Mathf.Max(0f, rect.x - gap), top = Mathf.Max(0f, rect.y - gap);
            float right = rect.xMax + gap, bottom = rect.yMax + gap;
            float width = root.layout.width, height = root.layout.height;
            if (width > 0f && height > 0f)
            {
                right = Mathf.Min(width, right);
                bottom = Mathf.Min(height, bottom);
            }
            style.left = left;
            style.top = top;
            style.width = right - left;
            style.height = bottom - top;
        }

        // Empty when there is nothing to ring: no focus, hidden, scrolled out of its list or covered.
        private static Rect Area(VisualElement root, VisualElement element)
        {
            while (element != null && !(element is Button || element is Toggle || element is TextField
                || element is DropdownField))
                element = element.parent;
            if (element == null || element.panel == null || !element.enabledInHierarchy || !root.Contains(element))
                return default;
            Rect bound = element.worldBound;
            if (float.IsNaN(bound.width) || bound.width <= 0f)
                return default;
            VisualElement seen = element.panel.Pick(bound.center);
            if (seen == null || seen != element && !element.Contains(seen))
                return default;
            return new Rect(root.WorldToLocal(bound.position), bound.size);
        }
    }
}
