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
                    };
                    (string headline, string subtitle) = Paper.Story(career.Content, page, "Teste");
                    StringAssert.DoesNotContain("{", headline + subtitle, front.ToString());
                    Assert.IsNotEmpty(headline, front.ToString());
                }
            }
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
