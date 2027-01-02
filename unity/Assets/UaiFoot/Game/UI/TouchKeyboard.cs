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

        [DllImport("__Internal")] private static extern int UaiFootTouch();
        [DllImport("__Internal")] private static extern void UaiFootAsk(string label, string text, int max, int multiline);
        [DllImport("__Internal")] private static extern int UaiFootAskState();
        [DllImport("__Internal")] private static extern string UaiFootAskText();

        private static bool open;

        public static void Watch(VisualElement root)
        {
            if (UaiFootTouch() == 0)
                return;
            root.RegisterCallback<PointerUpEvent>(e => Open(root, e.target as VisualElement), TrickleDown.TrickleDown);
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
