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
        private const float Gap = 12f;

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
            style.left = rect.x - Gap;
            style.top = rect.y - Gap;
            style.width = rect.width + Gap * 2f;
            style.height = rect.height + Gap * 2f;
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
