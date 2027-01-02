using System;
using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;

namespace UaiFoot.Core.Tests
{
    public class SeasonContentTests
    {
        private static SeasonContent Content => TestFiles.Content;

        [Test]
        public void Divisions_HaveTwentyClubs_PoolHasAHundred_NoneRepeated()
        {
            Assert.AreEqual(new[] { 1, 2, 3 }, Content.Divisions.Select(d => d.Level).ToArray());
            foreach (DivisionInfo d in Content.Divisions)
            {
                Assert.AreEqual(20, d.ClubIds.Length, d.Name);
            }
            Assert.AreEqual(100, Content.Pool.Count);
            List<int> all = Content.Divisions.SelectMany(d => d.ClubIds).Concat(Content.Pool).ToList();
            Assert.AreEqual(160, all.Distinct().Count());
            foreach (int club in all)
            {
                Assert.AreEqual(23, Content.Squad(club).Count, "club " + club);
                Assert.IsTrue(Content.Squad(club).All(p => Content.BirthYear(p) > 1970 && Content.BirthYear(p) < 2015));
            }
        }

        [Test]
        public void KnownClubs_AreWhereTheDataSays()
        {
            Assert.AreEqual("Águia Marabaense", Content.Base.GetClub(3).Name);
            CollectionAssert.Contains(Content.Pool, 3);
            Assert.AreEqual("Caxiense", Content.Base.GetClub(52).Name);
            CollectionAssert.Contains(Content.Divisions[2].ClubIds, 52);
        }

        [Test]
        public void BirthYear_FollowsThePlayerName()
        {
            Player player = Content.Base.Clubs
                .SelectMany(c => c.DefaultLineup.Starters.Select(s => s.PlayerId).Concat(c.DefaultLineup.Bench))
                .Select(Content.Base.GetPlayer)
                .Single(p => p.Name == "Banarim Neldrandal");
            Assert.AreEqual(1998, Content.BirthYear(player.Id));
        }

        [Test]
        public void Derby_IsBetweenRivals_InAnyOrder()
        {
            int abcd = Content.Base.Clubs.Single(c => c.Slug == "abcd-rn").Id;
            int americano = Content.Base.Clubs.Single(c => c.Slug == "americano-de-natal-rn").Id;
            Assert.IsTrue(Content.IsDerby(abcd, americano));
            Assert.IsTrue(Content.IsDerby(americano, abcd));
            Assert.IsFalse(Content.IsDerby(abcd, 52));
        }

        [Test]
        public void Tuning_RefusesAMissingOrAnExtraKey()
        {
            Assert.AreEqual(95, Content.Tuning.StartCondition);
            Assert.AreEqual(-3, Content.Tuning.MoraleLoss);
            Assert.Throws<FormatException>(() => Tuning.Parse("{}"));
            string full = System.IO.File.ReadAllText(TestFiles.PathOf("Resources/Data/season-tuning.json"));
            Assert.Throws<FormatException>(() => Tuning.Parse(full.Replace("{", "{ \"Nope\": 1,")));
        }

        [Test]
        public void Events_AreReadFieldByField()
        {
            const string json = @"[
              {""id"":""a"",""sender"":""TIAO"",""title"":""T"",""body"":""B"",""when"":""Any"",""subject"":""None"",""weight"":8,""options"":[
                {""label"":""L"",""default"":true,""outcomes"":[{""chance"":100,""reply"":""R"",""effects"":[
                  {""kind"":""Squad"",""amount"":-4},{""kind"":""Next"",""amount"":7,""event"":""n""}]}]}]},
              {""id"":""n"",""sender"":""PACHECO"",""body"":""B"",""notice"":true}]";
            SeasonContent content = SeasonContent.Parse(TestFiles.Text("Resources/Data/friendly.json"),
                TestFiles.Text("Resources/Data/season.json"), json, TestFiles.Text("Resources/Data/season-tuning.json"));
            EventDef a = content.FindEvent("a");
            Assert.AreSame(a, content.Events[0]);
            Assert.AreEqual(8, a.Weight);
            Assert.IsTrue(a.Options[0].IsDefault);
            Assert.AreEqual(-4, a.Options[0].Outcomes[0].Effects[0].Amount);
            Assert.AreEqual("n", a.Options[0].Outcomes[0].Effects[1].Event);
            Assert.IsTrue(content.FindEvent("n").Notice);
            Assert.IsNull(content.FindEvent("x"));
        }
    }
}
