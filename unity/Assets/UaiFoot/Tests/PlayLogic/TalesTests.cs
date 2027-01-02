using System;
using Newtonsoft.Json.Linq;
using NUnit.Framework;
using UaiFoot.Core;
using UaiFoot.Game;

namespace UaiFoot.Tests
{
    public class TalesTests
    {
        private const int Years = 6;

        private static SeasonContent Content => SeasonFiles.Content;

        private static int LongestClub()
        {
            Club longest = null;
            foreach (Club club in Content.Base.Clubs)
            {
                if (longest == null || club.Name.Length > longest.Name.Length)
                    longest = club;
            }
            return longest.Id;
        }

        // as long as the limits of the newspaper assume for a player
        private static readonly string LongName = new string('x', 18);

        [OneTimeSetUp]
        public void ReadTheWords() => Paper.Load(SeasonFiles.Read("newspaper"));

        private static void Fits(string text, int limit, string what)
        {
            Assert.IsNotEmpty(text, what);
            StringAssert.DoesNotContain("{", text, what);
            Assert.LessOrEqual(text.Length, limit, what + ": " + text);
        }

        [Test]
        public void EveryPageOfTheAlbumAndOfTheStory_HasATitleAndAText()
        {
            int club = LongestClub();
            foreach (RecapKind kind in (RecapKind[])Enum.GetValues(typeof(RecapKind)))
            {
                for (int year = 2030; year < 2030 + Years; year++)
                {
                    var page = new RecapPage
                    {
                        Kind = kind, Year = year, ClubId = club, OpponentId = club, GoalsFor = 10, GoalsAgainst = 10,
                        Price = 99900, Goals = 99, Apps = 999, Name = LongName, Games = 999, Wins = 999, Seasons = 99,
                        Titles = 99,
                    };

                    (string title, string text) = Tales.Of(Content, page);

                    Fits(title, 30, kind.ToString());
                    Fits(text, kind >= RecapKind.First ? 120 : 90, kind.ToString());
                    Assert.AreEqual((title, text), Tales.Of(Content, page));
                }
            }
        }

        [Test]
        public void EveryMeetingAndEveryRemarkablePlayer_HasItsLine()
        {
            int club = LongestClub();
            foreach (MeetingKind kind in (MeetingKind[])Enum.GetValues(typeof(MeetingKind)))
            {
                var meeting = new Meeting { Kind = kind, ClubId = club, Year = 2030, Name = LongName };
                Fits(Tales.Of(Content, meeting), 90, kind.ToString());
            }
            foreach (RemarkableWhy why in (RemarkableWhy[])Enum.GetValues(typeof(RemarkableWhy)))
            {
                var player = new Remarkable
                {
                    Why = why, OtherClubId = club, Year = 2030, Goals = 999, Apps = 999, FromYear = 2027, ToYear = 2040,
                };
                Fits(Tales.Legend(Content, player), 90, why.ToString());
            }
        }

        [Test]
        public void ALoneOne_IsNotMadePlural()
        {
            var page = new RecapPage { Kind = RecapKind.Numbers, Seasons = 1, Games = 1, Wins = 1, Titles = 1 };

            StringAssert.StartsWith("1 temporada, 1 jogo, 1 vitória, 1 taça.", Tales.Of(Content, page).Text);
        }
    }
}
