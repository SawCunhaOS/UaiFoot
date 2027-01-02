using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;
using Place = UnityEngine.UIElements.Position;

namespace UaiFoot.Game
{
    /// <summary>The whole ground of a club, by the level of each of its works.</summary>
    public sealed class StadiumScene : VisualElement
    {
        private const int Scale = 4, ArtWidth = 324, ArtHeight = 117, MostFans = 28;
        private const float CrossingTime = 90f, CloudSpeed = 6f;

        // in the order of Work: the piece, and where the hammer is when it is being built (feet, art px)
        private static readonly string[] Pieces = { "stands", "pitch", "training", "house", "door" };
        private static readonly Vector2Int[] Hammers =
        {
            new Vector2Int(232, 62), new Vector2Int(128, 106), new Vector2Int(62, 104),
            new Vector2Int(264, 104), new Vector2Int(188, 117),
        };

        private readonly Button[] places = new Button[Pieces.Length];
        private readonly VisualElement ground = new VisualElement();
        private readonly List<VisualElement> fans = new List<VisualElement>();
        private readonly List<(SeasonStrip Strip, float Offset)> looping = new List<(SeasonStrip, float)>();
        private readonly List<(SeasonStrip Run, SeasonStrip Kick)> kids = new List<(SeasonStrip, SeasonStrip)>();
        private readonly List<VisualElement> clouds = new List<VisualElement>();
        private readonly App app;
        private readonly int clubId;
        private SeasonStrip ventania;
        private int mood;

        /// <summary>A place of the ground was pressed.</summary>
        public event Action<Work> Chosen;
        /// <summary>A place got the focus or the pointer.</summary>
        public event Action<Work> Looked;

        public StadiumScene(App app, int clubId)
        {
            this.app = app;
            this.clubId = clubId;
            AddToClassList("stadium");
            ground.AddToClassList("stadium-ground");
            ground.pickingMode = PickingMode.Ignore;
            Add(ground);
            var layout = SeasonArt.Find("club/scene")?.Layout;
            // the door is added last: it stands in front of the pitch
            for (int i = 0; i < Pieces.Length; i++)
            {
                var work = (Work)i;
                Button place = CareerUi.Holder(app, () => Chosen?.Invoke(work), "btn stadium-place");
                place.name = "club-place-" + work.ToString().ToLowerInvariant();
                place.tooltip = ClubView.WorkName(work);
                place.RegisterCallback<FocusInEvent>(_ => Looked?.Invoke(work));
                place.RegisterCallback<PointerEnterEvent>(_ => Looked?.Invoke(work));
                Rect at = Box(layout?[Pieces[i]] as Newtonsoft.Json.Linq.JArray);
                // the drawing of the stands goes from side to side, over the two houses: only its middle is pressed
                if (work == Work.Stands)
                    at = new Rect(40, at.y, 244, 40);
                Put(place, at.x, at.y);
                place.style.width = at.width * Scale;
                place.style.height = at.height * Scale;
                places[i] = place;
                Add(place);
            }
            Redraw();
        }

        public Button PlaceOf(Work work) => places[(int)work];

        /// <summary>After a work starts or ends.</summary>
        public void Redraw()
        {
            ground.Clear();
            fans.Clear();
            looping.Clear();
            kids.Clear();
            clouds.Clear();
            Career career = app.Career;
            Club club = app.Data.GetClub(clubId);
            KitColors colors = ActorStage.Colors(club.Kits[0], 0);
            bool mine = clubId == career.State.ClubId;
            ClubBook book = mine ? career.Book : null;
            int building = book == null ? 0 : book.Building;
            var layout = SeasonArt.Find("club/scene")?.Layout;

            SeasonStrip Piece(string name, float x, float y)
            {
                Texture2D texture = SeasonArt.Texture(name, colors);
                if (texture == null)
                    return null;
                var strip = new SeasonStrip(texture, SeasonArt.Find(name), Scale);
                Put(strip, x, y);
                ground.Add(strip);
                return strip;
            }

            Piece("club/scene", 0, 0);
            for (int i = 0; i < 2; i++)
            {
                VisualElement cloud = Art.Picture("cloud-1", Scale);
                if (cloud == null)
                    break;
                Put(cloud, 40 + i * 170, 1 + i * 5);
                clouds.Add(cloud);
                ground.Add(cloud);
            }
            for (int i = 0; i < Pieces.Length; i++)
            {
                var work = (Work)i;
                int level = career.WorkLevel(clubId, work);
                bool works = building == i + 1;
                Rect at = Box(layout?[Pieces[i]] as Newtonsoft.Json.Linq.JArray);
                // level 0 has no drawing: the ground of the scene is what there is
                if (works || level > 0)
                    Piece("club/" + Pieces[i] + "-" + (works ? "work" : level.ToString()), at.x, at.y);
                if (work == Work.Stands)
                    Crowd(career, club, mine, level);
            }

            SeasonStrip flag = Piece("anim/flag", 6, 30);
            if (flag != null)
                looping.Add((flag, 0f));

            if (building != 0)
            {
                Vector2Int feet = Hammers[building - 1];
                SeasonStrip worker = Piece("club/worker-hammer", feet.x - 16, feet.y - 31);
                if (worker != null)
                    looping.Add((worker, 0f));
            }

            if (mine && (career.WorkLevel(clubId, Work.Academy) > 0 || career.State.House.Count > 0))
            {
                for (int i = 0; i < 2; i++)
                {
                    SeasonStrip run = Piece("club/kid-" + (i * 2 + 1) + "-run", 210 + i * 24, 84 + i * 6);
                    SeasonStrip kick = Piece("club/kid-" + (i * 2 + 1) + "-kick", 210 + i * 24, 84 + i * 6);
                    if (run != null && kick != null)
                        kids.Add((run, kick));
                }
            }

            ventania = SeasonArt.Picture("mascot/ventania-walk", Scale / 2);
            if (ventania != null)
            {
                ventania.style.position = Place.Absolute;
                ground.Add(ventania);
            }
            Tick(0f, true);
        }

        // more people in the stands the more the crowd believes; they hop when it is happy
        private void Crowd(Career career, Club club, bool mine, int level)
        {
            mood = mine ? career.State.Crowd : 50;
            int count = Mathf.RoundToInt(Mathf.Clamp01(mood / 100f) * MostFans);
            Color shirt = Ui.Color(club.Kits[0].Shirt), second = Ui.Color(club.Kits[0].Shorts);
            for (int i = 0; i < count; i++)
            {
                // a fixed scatter: the same seats fill first every time
                int seat = i * 17 % MostFans;
                var fan = Ui.Element("stadium-fan", Ui.Element("stadium-fan-head"), Ui.Element("stadium-fan-body"));
                fan.pickingMode = PickingMode.Ignore;
                fan[0].pickingMode = fan[1].pickingMode = PickingMode.Ignore;
                fan[1].style.backgroundColor = i % 3 == 2 ? second : shirt;
                Put(fan, 86 + seat * 5, (level > 0 ? 40 : 52) + seat % 2 * 8);
                fans.Add(fan);
                ground.Add(fan);
            }
        }

        public void Tick(float time, bool still)
        {
            foreach ((SeasonStrip strip, float offset) in looping)
                strip.Loop(still ? 0f : time + offset);
            bool kicking = !still && (int)(time / 2f) % 2 == 1;
            for (int i = 0; i < kids.Count; i++)
            {
                (SeasonStrip run, SeasonStrip kick) = kids[i];
                bool kicks = kicking == (i % 2 == 0);
                run.style.display = kicks ? DisplayStyle.None : DisplayStyle.Flex;
                kick.style.display = kicks ? DisplayStyle.Flex : DisplayStyle.None;
                (kicks ? kick : run).Loop(still ? 0f : time);
            }
            for (int i = 0; i < fans.Count; i++)
                fans[i].style.translate = new Translate(0f, !still && mood >= 50 && (int)(time * 3f + i * 0.37f) % 3 == 0 ? -Scale : 0f);
            for (int i = 0; i < clouds.Count && !still; i++)
            {
                float x = (40f + i * 170f + time * CloudSpeed / Scale) % (ArtWidth + 60) - 30f;
                clouds[i].style.left = Mathf.Round(x) * Scale;
            }
            if (ventania != null)
            {
                float t = still ? 0.15f : time % CrossingTime / CrossingTime;
                ventania.style.left = Mathf.Round(-48f + t * (ArtWidth * Scale + 48f));
                ventania.style.top = ArtHeight * Scale - 40;
                ventania.Loop(still ? 0f : time);
            }
        }

        /// <summary>A still picture of the ground with one of its works at a given level.</summary>
        internal static VisualElement Picture(App app, int clubId, Work changed, int level, int scale)
        {
            KitColors colors = ActorStage.Colors(app.Data.GetClub(clubId).Kits[0], 0);
            var picture = new VisualElement { pickingMode = PickingMode.Ignore };
            picture.style.width = ArtWidth * scale;
            picture.style.height = ArtHeight * scale;
            picture.style.flexShrink = 0f;
            picture.style.overflow = Overflow.Hidden;
            var layout = SeasonArt.Find("club/scene")?.Layout;
            void Piece(string name, Rect at)
            {
                Texture2D texture = SeasonArt.Texture(name, colors);
                if (texture == null)
                    return;
                var strip = new SeasonStrip(texture, SeasonArt.Find(name), scale);
                strip.style.position = Place.Absolute;
                strip.style.left = at.x * scale;
                strip.style.top = at.y * scale;
                picture.Add(strip);
            }
            Piece("club/scene", new Rect());
            for (int i = 0; i < Pieces.Length; i++)
            {
                int now = i == (int)changed ? level : app.Career.WorkLevel(clubId, (Work)i);
                if (now > 0)
                    Piece("club/" + Pieces[i] + "-" + now, Box(layout?[Pieces[i]] as Newtonsoft.Json.Linq.JArray));
            }
            return picture;
        }

        private static Rect Box(Newtonsoft.Json.Linq.JArray at) =>
            at == null ? new Rect() : new Rect((float)at[0], (float)at[1], (float)at[2], (float)at[3]);

        private static void Put(VisualElement element, float x, float y)
        {
            element.style.position = Place.Absolute;
            element.style.left = x * Scale;
            element.style.top = y * Scale;
        }
    }
}
