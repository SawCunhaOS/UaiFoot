using System;
using System.IO;
using NUnit.Framework;
using UaiFoot.Core;
using UaiFoot.Game;

namespace UaiFoot.Tests
{
    internal static class SeasonFiles
    {
        private static SeasonContent content;

        public static SeasonContent Content =>
            content ?? (content = SeasonContent.Parse(Read("friendly"), Read("season"), Read("events"), Read("season-tuning")));

        private static string Read(string name)
        {
            var folder = new DirectoryInfo(Directory.GetCurrentDirectory());
            while (folder != null)
            {
                string path = Path.Combine(folder.FullName, "Assets/UaiFoot/Resources/Data/" + name + ".json");
                if (File.Exists(path))
                    return File.ReadAllText(path);
                folder = folder.Parent;
            }
            throw new FileNotFoundException(name + ".json");
        }

        /// <summary>A new career on the day of its first match.</summary>
        public static Career OnMatchDay()
        {
            Career career = Career.Start(Content, 7, "Teste", Career.OpeningOffers(Content, 7)[0].ClubId);
            for (int day = 0; day < 60; day++)
            {
                if (career.AdvanceDay() == AdvanceStop.MatchDay)
                    return career;
            }
            throw new InvalidOperationException("No match in 60 days.");
        }
    }

    public class CareerMatchTests
    {
        private const float Frame = 1f / 30f;

        private static MatchSession Session(Career career, FriendlyMatch match)
        {
            Fixture fixture = career.NextFixture;
            int side = fixture.Home == career.State.ClubId ? 0 : 1;
            return new MatchSession(career.Data, fixture.Home, fixture.Away, match, side, 7);
        }

        [Test]
        public void TakingOverAtSixtyMinutesKeepsScoreAndNeverStopsAtHalfTimeAgain()
        {
            Career career = SeasonFiles.OnMatchDay();
            FriendlyMatch match = career.CreateUserMatch();
            while (!match.Finished && match.Clock.Minute < 60)
                match.Step();
            int home = match.Score(0), away = match.Score(1);

            MatchSession session = Session(career, match);

            Assert.GreaterOrEqual(session.Minute, 60);
            Assert.AreEqual(MatchPhase.SecondHalf, session.Phase);
            Assert.AreEqual(home, session.Match.Score(0));
            Assert.AreEqual(away, session.Match.Score(1));
            for (int frame = 0; frame < 200000 && !session.Over; frame++)
            {
                session.Update(Frame);
                Assert.IsFalse(session.AtHalfTime);
            }
            Assert.IsTrue(session.Over);
        }

        [Test]
        public void TheUserMatchCountsOnce()
        {
            Career career = SeasonFiles.OnMatchDay();
            FriendlyMatch match = career.CreateUserMatch();
            while (!match.Finished)
                match.Step();

            career.FinishUserMatch(match);
            Assert.Throws<InvalidOperationException>(() => career.FinishUserMatch(match));
            while (career.SimulateNext())
            {
            }
            career.CloseRound();

            foreach (TableRow row in career.Table(career.LevelOf(career.State.ClubId)))
                Assert.AreEqual(1, row.Played);
            Assert.Throws<InvalidOperationException>(() => career.CloseRound());
        }
    }
}
