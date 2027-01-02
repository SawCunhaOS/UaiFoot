using System;
using System.IO;
using Newtonsoft.Json.Linq;
using NUnit.Framework;
using UaiFoot.Core;
using UaiFoot.Game;

namespace UaiFoot.Tests
{
    public class PaperTests
    {
        [OneTimeSetUp]
        public void ReadTheWords() => Paper.Load(SeasonFiles.Read("newspaper"));

        [Test]
        public void EveryFrontHasStoriesWithNoTokenLeft()
        {
            Career career = SeasonFiles.OnMatchDay();
            int club = career.State.ClubId;
            foreach (Front front in (Front[])Enum.GetValues(typeof(Front)))
            {
                var stories = Paper.Situation(front)?["stories"] as JArray;
                Assert.IsNotNull(stories, front.ToString());
                for (int variant = 0; variant < stories.Count; variant++)
                {
                    var page = new Clipping
                    {
                        Kind = front == Front.Presentation ? PageKind.Presentation : PageKind.Round, Front = front,
                        Variant = variant, Level = 3, ClubId = club, OpponentId = club,
                        PlayerId = career.State.Lineup.Starters[1].PlayerId, PlayerGoals = 3, Points = 16,
                        Cup = Cup.National, Round = 3, Steps = 2,
                    };
                    (string headline, string subtitle) = Paper.Story(career.Content, page, "Teste");
                    StringAssert.DoesNotContain("{", headline + subtitle, front.ToString());
                    Assert.IsNotEmpty(headline, front.ToString());
                }
            }
        }

        [Test]
        public void CupFronts_FitTheSheetWithTheLongestNames()
        {
            Career career = SeasonFiles.OnMatchDay();
            // the clubs from abroad play no cup
            var clubs = career.Content.Base.Clubs;
            Club longest = null;
            for (int i = 0; i < clubs.Count; i++)
            {
                if (!string.IsNullOrEmpty(clubs[i].State) && (longest == null || clubs[i].Name.Length > longest.Name.Length))
                    longest = clubs[i];
            }
            int club = longest.Id;
            foreach (Front front in new[] { Front.GiantKilled, Front.CupTitle, Front.StateTitle, Front.CupOut, Front.CupThrough })
            {
                var stories = (JArray)Paper.Situation(front)["stories"];
                Assert.GreaterOrEqual(stories.Count, 5, front.ToString());
                for (int variant = 0; variant < stories.Count; variant++)
                {
                    var page = new Clipping
                    {
                        Kind = PageKind.Cup, Front = front, Variant = variant, ClubId = club, OpponentId = club,
                        Cup = Cup.National, Round = 3, Steps = 2, GoalsFor = 2, GoalsAgainst = 1, Year = 2027,
                    };
                    (string headline, string subtitle) = Paper.Story(career.Content, page, "Teste");
                    StringAssert.DoesNotContain("{", headline + subtitle);
                    Assert.LessOrEqual(headline.Length, 46, headline);
                    Assert.LessOrEqual(subtitle.Length, 90, subtitle);
                }
            }
        }

        [Test]
        public void TheFrontsOfTheLongCareer_NameTheExPlayerOfThatDay_AndFitTheSheet()
        {
            Career career = SeasonFiles.OnMatchDay();
            Club longest = null;
            foreach (Club club in career.Content.Base.Clubs)
            {
                if (longest == null || club.Name.Length > longest.Name.Length)
                    longest = club;
            }
            var named = false;
            foreach (Front front in new[]
                {
                    Front.ContinentTitle, Front.ContinentThrough, Front.ContinentOut, Front.ContinentNight,
                    Front.ExPlayerCoach, Front.Retirement,
                })
            {
                var stories = (JArray)Paper.Situation(front)["stories"];
                Assert.GreaterOrEqual(stories.Count, 5, front.ToString());
                for (int variant = 0; variant < stories.Count; variant++)
                {
                    var page = new Clipping
                    {
                        Kind = PageKind.Cup, Front = front, Variant = variant, ClubId = longest.Id, OpponentId = longest.Id,
                        PlayerId = career.State.Lineup.Starters[1].PlayerId, PlayerName = "Nome Daquele Dia",
                        Cup = Cup.Continental, Round = 3, GoalsFor = 2, GoalsAgainst = 1, Year = 2030,
                    };
                    (string headline, string subtitle) = Paper.Story(career.Content, page, "Teste");
                    Assert.IsNotEmpty(headline, front.ToString());
                    Assert.IsNotEmpty(subtitle, front.ToString());
                    StringAssert.DoesNotContain("{", headline + subtitle);
                    Assert.LessOrEqual(headline.Length, 46, headline);
                    Assert.LessOrEqual(subtitle.Length, 90, subtitle);
                    named |= (headline + subtitle).Contains("Nome Daquele Dia");
                }
            }
            Assert.IsTrue(named);
        }

        [Test]
        public void EveryMedalTalkAndFarewellIsWritten()
        {
            foreach (Medal medal in (Medal[])Enum.GetValues(typeof(Medal)))
                Assert.IsNotNull(Paper.Achievement(medal), medal.ToString());
            foreach ((int goal, int level) in new[] { (4, 1), (4, 2), (10, 3), (16, 3) })
            {
                for (int option = 0; option < 3; option++)
                {
                    JToken line = Paper.Speech(goal, level, option);
                    Assert.IsNotNull(line);
                    foreach (string kind in new[] { "Board", "Crowd", "Squad" })
                        Assert.LessOrEqual(Math.Abs(Paper.Effect(line, kind)), 5);
                }
            }
            Career career = SeasonFiles.OnMatchDay();
            career.State.History.Add(new SeasonRecord { ClubId = career.State.ClubId, Sacked = true });
            Assert.IsNotNull(Paper.Farewell(career));
        }

        [Test]
        public void CityNotesAreTwoOfDifferentKindsAndTheSameOnEveryReading()
        {
            var page = new Clipping { Date = 20900, Front = Front.Win, Variant = 2 };

            var notes = Paper.CityNotes(page, Array.Empty<InboxItem>());

            Assert.AreEqual(2, notes.Count);
            Assert.AreNotEqual(notes[0], notes[1]);
            CollectionAssert.AreEqual(notes, Paper.CityNotes(page, Array.Empty<InboxItem>()));
        }
    }
}
