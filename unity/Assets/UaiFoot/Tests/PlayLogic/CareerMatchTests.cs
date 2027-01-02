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

        public static string Read(string name)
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

        private static SeasonContent cups;

        private static SeasonContent Cups => cups ?? (cups = SeasonContent.Parse(SeasonFiles.Read("friendly"),
            SeasonFiles.Read("season"), SeasonFiles.Read("events"), SeasonFiles.Read("season-tuning"),
            cupsJson: SeasonFiles.Read("cups")));

        private static void PlayDay(Career career, FriendlyMatch match)
        {
            while (!match.Finished)
                match.Step();
            career.FinishUserMatch(match);
            while (career.SimulateNext())
            {
            }
            career.CloseRound();
        }

        // a career on the day of its first tie of that cup; null when it never gets there with a team to field
        private static Career OnCupDay(ulong seed, Cup cup)
        {
            Career career = Career.Start(Cups, seed, "Teste", Career.OpeningOffers(Cups, seed)[0].ClubId);
            for (int day = 0; day < 90; day++)
            {
                if (career.AdvanceDay() != AdvanceStop.MatchDay)
                    continue;
                if (!career.CheckLineup(career.State.Lineup).Ok)
                    return null;
                if (career.NextFixture.Cup == cup)
                    return career;
                PlayDay(career, career.CreateUserMatch());
            }
            return null;
        }

        // the first career whose tie of that cup is level after ninety minutes
        private static ulong SeedOfADraw(Cup cup)
        {
            for (ulong seed = 1; seed <= 80; seed++)
            {
                FriendlyMatch match = OnCupDay(seed, cup)?.CreateUserMatch();
                if (match == null)
                    continue;
                while (!match.Finished && match.Phase != MatchPhase.PenaltyShootout && match.Phase != MatchPhase.ExtraFirstHalf)
                    match.Step();
                if (!match.Finished)
                    return seed;
            }
            throw new InvalidOperationException("No drawn tie in 80 careers.");
        }

        [TestCase(Cup.State)]
        [TestCase(Cup.National)]
        public void ADrawnCupTieIsDecidedAndCounted(Cup cup)
        {
            Career career = OnCupDay(SeedOfADraw(cup), cup);
            Fixture tie = career.NextFixture;

            PlayDay(career, career.CreateUserMatch());

            Assert.IsTrue(tie.Played);
            Assert.AreEqual(cup == Cup.National, tie.ExtraTime);
            if (tie.HomeGoals == tie.AwayGoals)
                Assert.AreNotEqual(tie.HomePens, tie.AwayPens);
            Assert.That(tie.Winner == tie.Home || tie.Winner == tie.Away);
        }

        [Test]
        public void ADrawnCupTieTakenLiveReachesTheEndOfTheShootout()
        {
            Career career = OnCupDay(SeedOfADraw(Cup.State), Cup.State);
            FriendlyMatch match = career.CreateUserMatch();
            MatchSession session = Session(career, match);

            for (int frame = 0; frame < 400000 && !session.Over; frame++)
            {
                session.Update(Frame);
                if (session.AtHalfTime)
                    session.StartSecondHalf();
            }

            Assert.IsTrue(session.Over);
            int[] kicks = match.ShootoutScore;
            Assert.IsNotNull(kicks);
            Assert.AreNotEqual(kicks[0], kicks[1]);
        }
    }
}
