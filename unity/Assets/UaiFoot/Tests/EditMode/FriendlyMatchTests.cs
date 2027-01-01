using System;
using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public sealed class FriendlyMatchTests
    {
        private static FriendlyData Data => TestFiles.Data;

        private static FriendlyMatch NewMatch(int userSide = 0, bool knockout = false, ulong seed = 7) =>
            new FriendlyMatch(Data, Data.Clubs[0].Id, Data.Clubs[1].Id, seed, userSide, knockout);

        private static int OutfieldStarter(FriendlyMatch match, int skip = 0) =>
            match.OnPitch(0).Where(p => p.Position != Position.Gol).Skip(skip).First().PlayerId;

        private static int OutfieldBench(FriendlyMatch match) =>
            match.Bench(0).First(id => Data.GetPlayer(id).NaturalPosition != Position.Gol);

        [Test]
        public void Data_has_clubs_ordered_by_id_with_eleven_starters_and_kits()
        {
            Assert.That(Data.Clubs.Select(c => c.Id), Is.Ordered);
            foreach (Club club in Data.Clubs)
            {
                Assert.That(club.Name, Is.Not.Empty);
                Assert.That(club.Kits, Is.Not.Empty);
                Assert.That(club.Strength, Is.InRange(1, 100));
                Assert.That(club.DefaultLineup.Starters.Count, Is.EqualTo(11), club.Name);
                Assert.That(club.DefaultLineup.Starters.Count(s => s.Row < 0), Is.EqualTo(1), club.Name);
                Assert.That(Data.GetPlayer(club.DefaultLineup.Starters[0].PlayerId).Name, Is.Not.Empty);
            }
        }

        [Test]
        public void Substitution_past_the_limit_is_refused_with_the_reason()
        {
            FriendlyMatch match = NewMatch();
            // at half time the substitutions cost no stoppage
            while (match.Phase != MatchPhase.HalfTime)
            {
                match.Step();
            }
            for (int i = match.SubstitutionsUsed(0); i < match.SubstitutionsLimit; i++)
            {
                CommandResult ok = match.Substitute(OutfieldStarter(match, i), OutfieldBench(match));
                Assert.That(ok.Ok, Is.True, ok.Reason);
                Assert.That(ok.Events.Any(e => e.Kind == MatchEventKind.Substitution), Is.True);
            }
            int events = match.Events.Count;

            CommandResult refused = match.Substitute(OutfieldStarter(match), OutfieldBench(match));

            Assert.That(refused.Ok, Is.False);
            Assert.That(refused.Reason, Is.EqualTo("O limite de substituições já foi usado."));
            Assert.That(refused.Events, Is.Empty);
            Assert.That(match.Events.Count, Is.EqualTo(events));
            Assert.That(match.SubstitutionsUsed(0), Is.EqualTo(match.SubstitutionsLimit));
        }

        [Test]
        public void Commands_are_refused_without_user_before_kick_off_and_after_the_end()
        {
            FriendlyMatch spectator = NewMatch(userSide: -1);
            spectator.Step();
            Assert.That(spectator.ChangePosture(Posture.Retranca).Reason, Is.EqualTo("Não há time do usuário nesta partida."));

            FriendlyMatch match = NewMatch();
            Assert.That(match.ChangePosture(Posture.Retranca).Reason, Is.EqualTo("A bola ainda não rolou."));
            match.Step();
            Assert.That(match.TeamTalk(TeamTalk.Praise).Reason, Is.EqualTo("A preleção é só no intervalo."));
            Assert.That(match.Substitute(-5, OutfieldBench(match)).Reason, Is.EqualTo("Quem sai não está em campo."));
            Assert.That(match.Substitute(OutfieldStarter(match), -5).Reason, Is.EqualTo("Quem entra não está disponível no banco."));
            while (!match.Finished)
            {
                match.Step();
            }
            Assert.That(match.ChangePosture(Posture.Retranca).Reason, Is.EqualTo("A partida acabou."));
            Assert.That(match.Step(), Is.Empty);
        }

        [Test]
        public void Team_talk_is_heard_once_at_half_time()
        {
            FriendlyMatch match = NewMatch();
            while (match.Phase != MatchPhase.HalfTime)
            {
                match.Step();
            }
            CommandResult first = match.TeamTalk(TeamTalk.AskCalm);
            Assert.That(first.Ok, Is.True, first.Reason);
            Assert.That(first.Events.Count, Is.EqualTo(match.OnPitch(0).Count));
            Assert.That(match.TeamTalk(TeamTalk.AskCalm).Reason, Is.EqualTo("A preleção já foi feita."));
        }

        [Test]
        public void Same_seed_gives_the_same_match_and_leaves_the_data_untouched()
        {
            string Play()
            {
                FriendlyMatch match = NewMatch(userSide: 0, seed: 99);
                match.Step();
                match.ChangePosture(Posture.TudoAoAtaque);
                while (!match.Finished)
                {
                    match.Step();
                }
                return string.Join("|", match.Events.Select(e => e.ToString()));
            }

            Posture before = Data.Clubs[0].DefaultLineup.Tactic.Posture;
            Assert.That(Play(), Is.EqualTo(Play()));
            Assert.That(Data.Clubs[0].DefaultLineup.Tactic.Posture, Is.EqualTo(before));
        }

        [Test]
        public void The_facade_stays_consistent_over_many_matches()
        {
            int shootouts = 0;
            for (int n = 0; n < 60; n++)
            {
                Club home = Data.Clubs[n * 5 % Data.Clubs.Count], away = Data.Clubs[(n * 11 + 1) % Data.Clubs.Count];
                var match = new FriendlyMatch(Data, home.Id, away.Id, (ulong)n, -1, true);
                int minute = 0;
                while (!match.Finished)
                {
                    match.Step();
                    Assert.That(match.Clock.Minute, Is.GreaterThanOrEqualTo(minute));
                    minute = match.Clock.Minute;
                    for (int side = 0; side < 2; side++)
                    {
                        IReadOnlyList<PitchPlayer> players = match.OnPitch(side);
                        var cells = players.Select(p => (p.Row, p.Col)).ToList();
                        Assert.That(cells, Is.Unique);
                        Assert.That(players.Count(p => p.Position == Position.Gol), Is.LessThanOrEqualTo(1));
                        Assert.That(players.Select(p => p.PlayerId).Intersect(match.Bench(side)), Is.Empty);
                    }
                }
                MatchEvent last = match.Events.Count > 0 ? match.Events[match.Events.Count - 1] : default;
                Assert.That((last.HomeScore, last.AwayScore), Is.EqualTo((match.Score(0), match.Score(1))));
                Assert.That(match.Stats(0).PossessionPercent + match.Stats(1).PossessionPercent, Is.EqualTo(100));
                Assert.That(match.Stats(0).OnTarget, Is.GreaterThanOrEqualTo(match.Score(0) - match.Events.Count(e => e.Kind == MatchEventKind.OwnGoal)));
                Assert.That(match.KitIndex(0), Is.EqualTo(0));
                Assert.That(match.KitIndex(1), Is.InRange(0, away.Kits.Count - 1));
                shootouts += match.ShootoutScore == null ? 0 : 1;
            }
            Assert.That(shootouts, Is.GreaterThan(0), "the knockout draws must reach a shootout in some matches");
        }

        [Test]
        public void Away_team_changes_shirt_when_both_first_kits_are_the_same_colour()
        {
            Club home = Data.Clubs.First(h => Data.Clubs.Any(a => Clashes(h, a)));
            Club away = Data.Clubs.First(a => Clashes(home, a));

            var match = new FriendlyMatch(Data, home.Id, away.Id, 1);

            Assert.That(match.KitIndex(0), Is.EqualTo(0));
            Assert.That(match.KitIndex(1), Is.Not.EqualTo(0), $"{home.Name} x {away.Name}");

            bool Clashes(Club a, Club b) =>
                a.Id != b.Id && b.Kits.Count > 1 && a.Kits[0].Shirt == b.Kits[0].Shirt && b.Kits[1].Shirt != b.Kits[0].Shirt;
        }

        [Test]
        public void Unknown_club_and_side_are_rejected()
        {
            Assert.Throws<KeyNotFoundException>(() => new FriendlyMatch(Data, -1, Data.Clubs[0].Id, 1));
            Assert.Throws<ArgumentException>(() => new FriendlyMatch(Data, Data.Clubs[0].Id, Data.Clubs[0].Id, 1));
            Assert.Throws<ArgumentOutOfRangeException>(() => new FriendlyMatch(Data, Data.Clubs[0].Id, Data.Clubs[1].Id, 1, 2));
        }
    }
}
