using UaiFoot.Core;

namespace UaiFoot.Game
{
    /// <summary>
    /// The facts of the long career put into words (docs/technical/career.md). For now the name of the kind: the words
    /// come with the newspaper's "career" part (T029).
    /// </summary>
    public static class Tales
    {
        public static (string Title, string Text) Of(SeasonContent content, RecapPage page) =>
            (page.Kind.ToString(), page.Kind.ToString());

        public static string Of(SeasonContent content, Meeting meeting) => meeting.Kind.ToString();

        public static string Legend(SeasonContent content, Remarkable player) => player.Why.ToString();
    }
}
