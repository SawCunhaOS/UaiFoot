using UnityEngine.UIElements;
#if UNITY_WEBGL && !UNITY_EDITOR
using System.Runtime.InteropServices;
#endif

namespace UaiFoot.Game
{
    /// <summary>
    /// In a phone's browser, a tap on any text box opens one of the page over the game: only that raises the
    /// phone's keyboard. Anywhere else it does nothing.
    /// </summary>
    public static class TouchKeyboard
    {
#if UNITY_WEBGL && !UNITY_EDITOR
        private const int Writing = 0;
        private const int Accepted = 1;
        private const long PollMs = 50;
        // the finger is up by then
        private const long TapMs = 150;

        [DllImport("__Internal")] private static extern int UaiFootTouch();
        [DllImport("__Internal")] private static extern void UaiFootAsk(string label, string text, int max, int multiline);
        [DllImport("__Internal")] private static extern int UaiFootAskState();
        [DllImport("__Internal")] private static extern string UaiFootAskText();

        private static bool open;
        private static int tapFrame = -10;

        public static void Watch(VisualElement root)
        {
            if (UaiFootTouch() == 0)
                return;
            // on the way down: a text box captures the pointer, so the root never hears it go up
            root.RegisterCallback<PointerDownEvent>(e =>
            {
                var touched = e.target as VisualElement;
                tapFrame = UnityEngine.Time.frameCount;
                root.schedule.Execute(() => Open(root, touched)).StartingIn(TapMs);
            }, TrickleDown.TrickleDown);
            // the box that takes the focus because of that tap, whatever part of it was touched
            root.RegisterCallback<FocusInEvent>(e =>
            {
                var focused = e.target as VisualElement;
                if (UnityEngine.Time.frameCount - tapFrame <= 2)
                    root.schedule.Execute(() => Open(root, focused)).StartingIn(TapMs);
            }, TrickleDown.TrickleDown);
        }

        private static void Open(VisualElement root, VisualElement touched)
        {
            TextField field = touched as TextField ?? touched?.GetFirstAncestorOfType<TextField>();
            if (field == null || open || !field.enabledInHierarchy || field.isReadOnly)
                return;
            open = true;
            UaiFootAsk(Words(field), field.value, field.maxLength, field.multiline ? 1 : 0);
            root.schedule.Execute(() =>
            {
                int state = UaiFootAskState();
                if (state == Writing)
                    return;
                open = false;
                if (state == Accepted && field.panel != null)
                    field.value = UaiFootAskText();
            }).Every(PollMs).Until(() => !open);
        }

        private static string Words(TextField field)
        {
            switch (field.name)
            {
                case "coach-name": return "Seu nome de técnico";
                case "search":
                case "club-search": return "Procurar clube";
                default: return "Escreva aqui";
            }
        }
#else
        public static void Watch(VisualElement root) { }
#endif
    }
}
