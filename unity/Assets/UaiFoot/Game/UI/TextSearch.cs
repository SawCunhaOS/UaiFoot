using System.Text;

namespace UaiFoot.Game
{
    /// <summary>Search that ignores accents and case.</summary>
    public static class TextSearch
    {
        private const string Accented = "áàâãäéèêëíìîïóòôõöúùûüçñ";
        private const string Plain = "aaaaaeeeeiiiiooooouuuucn";

        public static string Fold(string text)
        {
            var result = new StringBuilder(text.Length);
            foreach (char c in text)
            {
                char lower = char.ToLowerInvariant(c);
                int index = Accented.IndexOf(lower);
                result.Append(index >= 0 ? Plain[index] : lower);
            }
            return result.ToString().Trim();
        }
    }
}
