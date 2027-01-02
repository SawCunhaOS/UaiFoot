using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public sealed class ShootoutOrderTests
    {
        private static FriendlyData Data => TestFiles.Data;

        private static FriendlyMatch Match(ulong seed, int userSide) =>
            new FriendlyMatch(Data, Data.Clubs[3].Id, Data.Clubs[4].Id, seed, userSide, true);

        // the first seed whose knockout tie is level to the end, for that side
        private static ulong Seed(int userSide)
        {
            for (ulong seed = 1; seed <= 2000; seed++)
            {
                FriendlyMatch match = Match(seed, userSide);
                Play(match);
                if (match.ShootoutScore != null)
                {
                    return seed;
                }
            }
            Assert.Fail("no seed goes to penalties");
            return 0;
        }

        private static void Play(FriendlyMatch match)
        {
            while (!match.Finished)
            {
                match.Step();
            }
        }

        private static FriendlyMatch AtShootout(ulong seed, int userSide)
        {
            FriendlyMatch match = Match(seed, userSide);
            while (match.Phase != MatchPhase.PenaltyShootout)
            {
                match.Step();
            }
            return match;
        }

        private static List<string> Lines(FriendlyMatch match) => match.Events
            .Select(e => $"{e.Kind} {e.Minute} {e.ClubId} {e.PlayerId} {e.OtherPlayerId} {e.Detail}").ToList();

        private static List<int> Takers(FriendlyMatch match, int side)
        {
            int club = side == 0 ? Data.Clubs[3].Id : Data.Clubs[4].Id;
            return match.Events.Where(e => e.Kind == MatchEventKind.ShootoutKick && e.ClubId == club)
                .Select(e => e.PlayerId).ToList();
        }

        [TestCase(0)]
        [TestCase(1)]
        public void The_kicks_follow_the_order_given(int side)
        {
            FriendlyMatch match = AtShootout(Seed(side), side);
            Assert.That(match.CanOrderShootout, Is.True);
            List<int> order = match.ShootoutTakers().Select(t => t.PlayerId).Reverse().ToList();

            CommandResult result = match.OrderShootout(order);

            Assert.That(result.Ok, Is.True, result.Reason);
            Assert.That(result.Events, Is.Empty);
            Play(match);
            List<int> takers = Takers(match, side);
            Assert.That(takers, Is.Not.Empty);
            Assert.That(takers.Take(order.Count), Is.EqualTo(order.Take(takers.Count)));
        }

        [Test]
        public void Giving_the_default_order_changes_nothing()
        {
            ulong seed = Seed(0);
            FriendlyMatch untouched = Match(seed, 0);
            Play(untouched);
            FriendlyMatch ordered = AtShootout(seed, 0);
            IReadOnlyList<ShootoutTaker> list = ordered.ShootoutTakers();

            Assert.That(list.Count, Is.EqualTo(ordered.OnPitch(0).Count));
            Assert.That(list.All(t => t.Ability > 0 && t.Ability <= 150 && t.Condition >= 0 && t.Condition <= 100), Is.True);
            Assert.That(ordered.OrderShootout(list.Select(t => t.PlayerId).ToList()).Ok, Is.True);
            Play(ordered);

            Assert.That(Lines(ordered), Is.EqualTo(Lines(untouched)));
        }

        [Test]
        public void A_refused_order_says_why_and_changes_nothing()
        {
            ulong seed = Seed(0);
            FriendlyMatch early = Match(seed, 0);
            early.Step();
            Assert.That(early.CanOrderShootout, Is.False);
            Assert.That(early.OrderShootout(new[] { 1 }).Reason, Does.Contain("antes da primeira"));

            FriendlyMatch match = AtShootout(seed, 0);
            int id = match.ShootoutTakers()[0].PlayerId;
            Assert.That(match.OrderShootout(new int[0]).Ok, Is.False);
            Assert.That(match.OrderShootout(new[] { id, id }).Reason, Does.Contain("uma vez"));
            Assert.That(match.OrderShootout(new[] { -5 }).Reason, Does.Contain("em campo"));
            match.Step();
            Assert.That(match.CanOrderShootout, Is.False);
            Assert.That(match.OrderShootout(new[] { id }).Ok, Is.False);

            ulong watched = Seed(-1);
            Assert.That(AtShootout(watched, -1).OrderShootout(new[] { id }).Reason, Does.Contain("usuário"));
            Assert.That(AtShootout(watched, -1).ShootoutTakers(), Is.Empty);
        }
    }
}
