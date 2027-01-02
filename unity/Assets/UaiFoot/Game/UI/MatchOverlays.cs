using System;
using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>
    /// What plays over the pitch: the goal banner, a card, a substitution and the locker room at
    /// half time. None of it stops the match, except the half time the match already stops for.
    /// </summary>
    public sealed class MatchOverlays : IDisposable
    {
        private const float GoalTime = 2.5f, CardTime = 0.8f;
        private const int ConfettiCount = 40;
        // rooms show their players at twice the size: 8 panel px per art pixel
        private const int RoomScale = 2 * Art.Pixel;
        private const float FrontFeet = 304f, BackFeet = 208f;
        private static readonly string[] ConfettiColors = { "#ebd999", "#b85e00", "#ffd21f", "#fbf4d8", "#d57f24" };

        private readonly ActorStage stage = new ActorStage();
        private readonly Motion motion;
        private readonly Func<int, string> playerName;

        private readonly VisualElement goal, card, substitution, room, bench;
        private readonly KitPainter wallPainter;
        private readonly SpriteActor[] jumpers = new SpriteActor[3];
        private readonly VisualElement[] letters = new VisualElement[4];
        private readonly Label[] faces = new Label[4], shadows = new Label[4];
        private readonly Strip[] stars = new Strip[2];
        private readonly Strip[] confetti = new Strip[ConfettiCount];
        private readonly Label goalBubbleText, scorer, scoreLine, cardTitle, cardName, outName, inName;
        private readonly VisualElement goalBubble, goalPlayers, goalOurs;
        private readonly SpriteActor ourPlayer;
        private readonly Strip yellow, red;
        private readonly SpriteActor walkOut, walkIn;
        private readonly List<SpriteActor> sitting = new List<SpriteActor>();
        private int goalShown, cardShown, substitutionShown;

        public MatchOverlays(VisualElement into, Motion motion, Func<int, string> playerName, Kit homeKit)
        {
            this.motion = motion;
            this.playerName = playerName;

            // ---- substitution ----
            substitution = Ui.Element("sub-box panel hidden");
            var lane = Ui.Element("sub-lane");
            walkOut = stage.Add(lane, new KitColors());
            walkIn = stage.Add(lane, new KitColors());
            outName = Ui.Text("", "sub-out bold one-line");
            inName = Ui.Text("", "sub-in bold one-line");
            substitution.Add(Ui.Element("panel-bar", Ui.Text("Substituição", "j t36 on-dark")));
            substitution.Add(lane);
            substitution.Add(Ui.Element("sub-names", outName, Art.Icon("swap", Ui.Ink), inName));

            // ---- card ----
            card = Ui.Element("card-box panel hidden");
            yellow = new Strip("card-yellow", 8);
            red = new Strip("card-red", 8);
            cardTitle = Ui.Text("", "j t36");
            cardName = Ui.Text("", "bold t24 one-line");
            card.Add(yellow);
            card.Add(red);
            card.Add(Ui.Element("card-text", cardTitle, cardName));

            // ---- goal ----
            goal = Ui.Element("goal-banner hidden");
            goal.name = "goal-banner";
            VisualElement top = Art.Tiled("dither-h"), bottom = Art.Tiled("dither-h");
            top.AddToClassList("goal-edge-top");
            bottom.AddToClassList("goal-edge-bottom");
            top.style.unityBackgroundImageTintColor = bottom.style.unityBackgroundImageTintColor = Ui.Ivory;
            goal.Add(top);
            goal.Add(bottom);
            // first of all, so nothing it falls past is covered: not the bubble, not the text
            for (int i = 0; i < confetti.Length; i++)
            {
                confetti[i] = new Strip("confetti");
                confetti[i].AddToClassList("confetti");
                confetti[i].tintColor = Ui.Color(ConfettiColors[i % ConfettiColors.Length]);
                goal.Add(confetti[i]);
            }
            goalPlayers = Ui.Element("goal-players");
            for (int i = 0; i < jumpers.Length; i++)
                jumpers[i] = stage.Add(goalPlayers, new KitColors());
            goalBubbleText = Ui.Text("", "bubble-text bold");
            goalBubble = Ui.Element("bubble goal-bubble", goalBubbleText, Tail());
            goalPlayers.Add(goalBubble);
            goal.Add(goalPlayers);

            var word = Ui.Element("goal-word");
            stars[0] = new Strip("star-spin");
            word.Add(stars[0]);
            const string cry = "GOL!";
            for (int i = 0; i < letters.Length; i++)
            {
                // the shadow first, so the letter is drawn over it
                var shadow = Ui.Text(cry[i].ToString(), "goal-letter-shadow n t144");
                var face = Ui.Text(cry[i].ToString(), "goal-letter-face n t144");
                letters[i] = Ui.Element("goal-letter", face);
                letters[i].Insert(0, shadow);
                faces[i] = face;
                shadows[i] = shadow;
                word.Add(letters[i]);
            }
            stars[1] = new Strip("star-spin");
            word.Add(stars[1]);
            scorer = Ui.Text("", "goal-scorer j t36 one-line");
            scoreLine = Ui.Text("", "goal-score semi one-line");
            goal.Add(Ui.Element("goal-text", word, scorer, scoreLine));
            goalOurs = Ui.Element("goal-ours hidden");
            ourPlayer = stage.Add(goalOurs, new KitColors());
            goal.Add(goalOurs);

            // ---- half time ----
            room = Ui.Element("locker-room hidden");
            var wall = Ui.Element("locker-wall");
            wall.pickingMode = PickingMode.Ignore;
            // the art is in key colours: it is painted with the kit of the ground's owner
            Texture2D lockers = Art.Texture("lockers");
            if (lockers != null && lockers.isReadable)
            {
                wallPainter = new KitPainter(lockers);
                wall.style.backgroundImage = wallPainter.Paint(ActorStage.Colors(homeKit, 0));
            }
            room.Add(wall);
            bench = Ui.Element("locker-bench");
            bench.pickingMode = PickingMode.Ignore;
            room.Add(bench);

            into.Add(substitution);
            into.Add(card);
            into.Add(goal);
            into.Add(room);
        }

        public static VisualElement Tail()
        {
            Image tail = Art.Picture("bubble-tail");
            tail.AddToClassList("bubble-tail");
            return tail;
        }

        /// <param name="mates">Scorer first, then whoever jumps beside.</param>
        /// <param name="ourKit">Only when the user's team conceded: their own player then speaks.</param>
        public void Goal(Kit kit, Club club, IReadOnlyList<int> mates, string scorerLine, string score, string cheer, float speed,
            Kit ourKit = null, int ourId = -1)
        {
            int number = ++goalShown;
            for (int i = 0; i < jumpers.Length; i++)
            {
                stage.Dress(jumpers[i], ActorStage.Colors(kit, mates[i % mates.Count]));
                jumpers[i].Play("jump");
            }
            Ui.Paint(goal, club);
            Color ink = Ui.On(Ui.Color(club.PrimaryColor));
            scorer.style.color = scoreLine.style.color = ink;
            for (int i = 0; i < faces.Length; i++)
            {
                faces[i].style.color = ink;
                shadows[i].style.color = ink == Ui.Ink ? Ui.Cream : Ui.Ink;
            }
            scorer.text = scorerLine;
            scoreLine.text = score;
            goalBubbleText.text = cheer;
            goalBubble.EnableInClassList("hidden", cheer.Length == 0);
            bool conceded = ourKit != null;
            // two jumpers are enough when our own player needs the other end: the words keep their room
            goalPlayers.EnableInClassList("narrow", conceded);
            jumpers[jumpers.Length - 1].EnableInClassList("hidden", conceded);
            goalOurs.EnableInClassList("hidden", !conceded);
            (conceded ? goalOurs : goalPlayers).Add(goalBubble);
            if (conceded)
            {
                stage.Dress(ourPlayer, ActorStage.Colors(ourKit, ourId));
                ourPlayer.Play("talk");
            }
            goal.RemoveFromClassList("hidden");

            Fx.Slide(motion, goal, 0f, 320f, 0.25f);
            for (int i = 0; i < letters.Length; i++)
            {
                VisualElement letter = letters[i];
                motion.Tween(0.2f, t =>
                {
                    letter.style.opacity = t > 0f ? 1f : 0f;
                    Fx.Move(letter, 0f, -96f * (1f - Motion.Quantize(t, 4)));
                }, 0.2f + Motion.Stagger(i, 0.12f));
            }
            Fx.Pop(motion, goalBubble, 0.6f);
            motion.Tween(GoalTime, Fall);
            motion.After(GoalTime / Mathf.Max(1f, speed * 0.6f), () =>
            {
                // a newer goal keeps its own time
                if (number == goalShown)
                    goal.AddToClassList("hidden");
            });
        }

        // scattered by index, so nothing is drawn at random while it falls
        private void Fall(float t)
        {
            float width = goal.resolvedStyle.width;
            if (float.IsNaN(width))
                width = 1200f;
            for (int i = 0; i < confetti.Length; i++)
            {
                float x = (i * 137 % 997) / 997f * width;
                float y = -40f - i * 53 % 240 + t * (420f + i * 71 % 200);
                Fx.Move(confetti[i], x, y);
                confetti[i].Frame((i + (int)(t * GoalTime * 12f)) % confetti[i].Count);
                confetti[i].style.opacity = motion.Reduced || t >= 1f ? 0f : 1f;
            }
        }

        public void Card(bool sentOff, string name, float speed)
        {
            int number = ++cardShown;
            Strip strip = sentOff ? red : yellow;
            yellow.EnableInClassList("hidden", sentOff);
            red.EnableInClassList("hidden", !sentOff);
            cardTitle.text = sentOff ? "Cartão vermelho" : "Cartão amarelo";
            cardName.text = name;
            card.RemoveFromClassList("hidden");
            Fx.Slide(motion, card, 0f, 40f, 0.2f);
            motion.Tween(CardTime, strip.Play);
            motion.After((CardTime + 1.2f) / Mathf.Max(1f, speed * 0.6f), () =>
            {
                if (number == cardShown)
                    card.AddToClassList("hidden");
            });
        }

        public void Substitution(Kit kit, int playerOut, int playerIn, float speed)
        {
            int number = ++substitutionShown;
            stage.Dress(walkOut, ActorStage.Colors(kit, playerOut));
            stage.Dress(walkIn, ActorStage.Colors(kit, playerIn));
            outName.text = "Sai " + playerName(playerOut);
            inName.text = "Entra " + playerName(playerIn);
            substitution.RemoveFromClassList("hidden");
            // both walk to the left: one off, the other on
            walkOut.Play("walk", true);
            walkIn.Play("walk", true);
            motion.Tween(1.4f, t =>
            {
                walkOut.Place(Motion.Snap(Mathf.Lerp(200f, -80f, t)), 132f);
                walkIn.Place(Motion.Snap(Mathf.Lerp(560f, 300f, t)), 132f);
            }, 0f, () => walkIn.Play("breathe"));
            motion.After(2.2f / Mathf.Max(1f, speed * 0.6f), () =>
            {
                if (number == substitutionShown)
                    substitution.AddToClassList("hidden");
            });
        }

        // ---- half time ----

        /// <summary>The locker room: the squad on the bench and the things the coach can say.</summary>
        public void OpenRoom(VisualElement talk, Kit kit, IReadOnlyList<int> eleven, Motion ui)
        {
            while (sitting.Count < eleven.Count)
                sitting.Add(stage.Add(bench, new KitColors(), RoomScale));
            // two rows, so that the whole squad fits between the walls
            int back = eleven.Count / 2;
            for (int i = 0; i < sitting.Count; i++)
            {
                SpriteActor actor = sitting[i];
                bool used = i < eleven.Count;
                actor.EnableInClassList("hidden", !used);
                if (!used)
                    continue;
                stage.Dress(actor, ActorStage.Colors(kit, eleven[i]));
                actor.Play("sit");
                bool behind = i < back;
                float slot = behind ? (i + 1f) / (back + 1) : (i - back + 0.5f) / (eleven.Count - back);
                actor.style.position = UnityEngine.UIElements.Position.Absolute;
                actor.style.left = Length.Percent(100f * slot);
                actor.style.marginLeft = -SpriteActor.PivotX * RoomScale;
                actor.style.top = (behind ? BackFeet : FrontFeet) - SpriteActor.PivotY * RoomScale;
                Fx.Enter(ui, actor, i);
            }
            if (talk.parent != room)
                room.Add(talk);
            room.RemoveFromClassList("hidden");
            Fx.Enter(ui, talk, 0);
        }

        /// <summary>Some of the squad answer the talk.</summary>
        public void Answer()
        {
            for (int i = 0; i < sitting.Count; i += 3)
                sitting[i].Play("talk");
        }

        public void CloseRoom() => room.AddToClassList("hidden");

        public bool RoomOpen => !room.ClassListContains("hidden");

        public void Update(float time, bool still)
        {
            stage.Tick(time, still);
            if (goal.ClassListContains("hidden"))
                return;
            for (int i = 0; i < stars.Length; i++)
                stars[i].Loop(still ? 0f : time);
        }

        public void Dispose()
        {
            stage.Dispose();
            wallPainter?.Dispose();
        }
    }
}
