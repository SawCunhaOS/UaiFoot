using System.Collections.Generic;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>The messages: open ones on top, and whoever wrote says it on the right.</summary>
    public sealed class InboxView : CareerScreen
    {
        private const float LettersPerSecond = 70f;

        private readonly ScrollView list;
        private readonly VisualElement message;
        private int selected;
        private DecisionResult result;
        private PortraitView speaker;
        private SceneView office;
        private bool talking, entered;

        public override VisualElement FirstFocus => Root.Q<Button>("item-" + selected) ?? base.FirstFocus;

        public InboxView(App app, int itemId = -1) : base(app, CareerPage.Inbox, "Inbox")
        {
            list = Get<ScrollView>("list");
            message = Get<VisualElement>("message");
            List<InboxItem> items = Ordered();
            selected = itemId >= 0 ? itemId : items.Count > 0 ? items[0].Id : -1;
            Build();
        }

        public override void Enter()
        {
            entered = true;
            Fx.Enter(Motion, Get<VisualElement>("list-panel"), 0);
            Fx.Enter(Motion, message, 1);
            ShowMessage(true);
        }

        private List<InboxItem> Ordered()
        {
            var items = new List<InboxItem>(Career.State.Inbox);
            items.Sort((a, b) =>
            {
                int open = (b.Chosen == -1).CompareTo(a.Chosen == -1);
                if (open != 0)
                    return open;
                return a.Chosen == -1 ? a.Deadline.CompareTo(b.Deadline) : b.Id.CompareTo(a.Id);
            });
            return items;
        }

        private void Build()
        {
            list.Clear();
            foreach (Bid bid in Career.OpenBids)
            {
                Bid offer = bid;
                Button button = CareerUi.Button(app,
                    $"Proposta por {CareerUi.LastName(Career.NameOf(offer.PlayerId))}: {MarketUi.Money(offer.Price)}",
                    () => BidWindow.Open(app, Root, offer, () =>
                    {
                        RefreshFrame();
                        KeepFocus(Build);
                    }), "inbox-row", "bid-" + offer.Id);
                list.Add(button);
            }
            int index = 0;
            foreach (InboxItem item in Ordered())
            {
                InboxText text = Career.Describe(item);
                int id = item.Id;
                bool open = item.Chosen == -1;
                string state = open ? "Responder até " + CareerUi.ShortDate(item.Deadline)
                    : item.Read ? CareerUi.ShortDate(item.Created) : "Novo · " + CareerUi.ShortDate(item.Created);
                // a notice has no title: its sender is named once
                string from = string.IsNullOrEmpty(text.Title) ? state : text.Sender + " · " + state;
                Button line = CareerUi.Holder(app, () => Open(id), index++ % 2 == 0 ? "btn inbox-row" : "btn inbox-row zebra",
                    Art.Icon(open ? "warning" : item.Read ? "check" : "inbox", Ui.Ink),
                    Ui.Element("decision-words",
                        Ui.Text(Title(text), open || !item.Read ? "bold inbox-title" : "inbox-title"),
                        Ui.Text(from, "one-line inbox-state")));
                SeasonStrip face = SeasonArt.Picture("portrait/" + Code(item) + "-neutral", 1);
                if (face != null)
                {
                    face.AddToClassList("inbox-face");
                    line.Insert(1, face);
                }
                line.name = "item-" + id;
                line.EnableInClassList("picked", id == selected);
                list.Add(line);
            }
            if (!entered)
                ShowMessage(false);
        }

        private void Open(int id)
        {
            selected = id;
            result = null;
            KeepFocus(Build);
            ShowMessage(true);
        }

        private InboxItem Selected => Career.State.Inbox.Find(i => i.Id == selected);


        private void ShowMessage(bool speak)
        {
            message.Clear();
            office = null;
            speaker = null;
            talking = false;
            InboxItem item = Selected;
            if (item == null)
            {
                message.Add(Ui.Text("Nenhum recado por aqui. Aproveite o sossego.", "bold t24"));
                return;
            }
            InboxText text = Career.Describe(item);
            string reply = text.Reply;
            string code = Code(item);
            speaker = SeasonArt.Portrait(code, text.Sender, Mood(item, reply), 5);
            // whoever wrote stands where they work
            var band = Ui.Element("message-band");
            office = SeasonArt.Scene(Place(code, item.EventId), MyClub.Kits[0]);
            if (office != null)
                band.Add(office);
            band.Add(speaker);
            message.Add(band);
            message.Add(Ui.Element("message-who",
                Ui.Text(Title(text), "j t48"),
                Ui.Text(string.IsNullOrEmpty(text.Title) ? CareerUi.Date(item.Created) : text.Sender + " · " + CareerUi.Date(item.Created), "semi t24")));

            string words = reply ?? text.Body;
            Label body = Ui.Text(words, "t24 message-text");
            message.Add(Ui.Element("bubble message-bubble", body));
            if (!string.IsNullOrEmpty(text.Notebook))
                message.Add(Notebook(text.Notebook));

            if (item.Chosen == -1)
            {
                var options = Ui.Element("message-options");
                for (int i = 0; i < text.Options.Count; i++)
                {
                    int option = i;
                    string label = text.Options[i] + (i == text.Default ? " (se o prazo vencer)" : "");
                    options.Add(CareerUi.Button(app, label, () => Decide(item.Id, option), "option", "option-" + i));
                }
                message.Add(options);
                message.Add(Ui.Text("Prazo: " + CareerUi.Date(item.Deadline), "semi"));
            }
            else if (result != null)
            {
                Arrows(message);
            }
            // the notices of the club lead to it
            if ((item.EventId == "conversa-mes" || item.EventId == "obra-pronta") && ClubView.Exists(app))
            {
                TalkTopic talk = item.EventId == "obra-pronta" ? TalkTopic.WorkDone : Career.Talk;
                message.Add(CareerUi.Button(app, item.EventId == "obra-pronta" ? "Ver a obra" : "Ver o clube",
                    () => app.Show(new ClubView(app, talk)), "btn-primary inbox-club", "inbox-club"));
            }

            if (speak && item.Chosen != -1 && !item.Read)
            {
                Career.MarkRead(item.Id);
                KeepFocus(Build);
            }
            else if (speak && !item.Read)
            {
                Career.MarkRead(item.Id);
            }
            if (speak && entered)
                Speak(body, words);
        }

        // what Bia wrote down about it, under the message
        private static VisualElement Notebook(string words)
        {
            Label line = Ui.Text(words, "t24");
            line.style.unityFontStyleAndWeight = FontStyle.Italic;
            line.style.whiteSpace = WhiteSpace.Normal;
            line.style.flexGrow = 1;
            line.style.flexShrink = 1;
            var row = Ui.Element("message-notebook", line);
            row.style.flexDirection = FlexDirection.Row;
            row.style.alignItems = Align.Center;
            SeasonStrip icon = SeasonArt.Picture("career/bia-notebook", 3) ?? SeasonArt.Picture("portrait/bia-neutral", 1);
            if (icon != null)
            {
                icon.style.flexShrink = 0;
                icon.style.marginRight = 8;
                row.Insert(0, icon);
            }
            return row;
        }

        private string Code(InboxItem item) => (app.Content.FindEvent(item.EventId)?.Sender ?? "").ToLowerInvariant();

        private static string Place(string code, string eventId)
        {
            switch (code)
            {
                case "presi": return eventId == "alerta" || eventId == "ultimato" ? "president-ultimatum" : "president-congrats";
                case "katia":
                case "pacheco": return "press-room";
                case "tiao": return "training";
                case "ze": return "dressing-room-empty";
                default: return "town";
            }
        }

        // notices have no title: the character's name stands for it
        private static string Title(InboxText text) => string.IsNullOrEmpty(text.Title) ? text.Sender : text.Title;

        // the text is said a few letters at a time while the face moves
        private void Speak(Label body, string words)
        {
            if (Motion.Reduced || string.IsNullOrEmpty(words))
                return;
            talking = true;
            int shown = -1;
            // the rest of the text is there, unseen: the balloon does not grow while it is said
            body.enableRichText = true;
            Motion.Tween(words.Length / LettersPerSecond, t =>
            {
                int count = Mathf.Clamp(Mathf.CeilToInt(words.Length * t), 0, words.Length);
                if (count == shown)
                    return;
                shown = count;
                body.text = count >= words.Length ? words : words.Substring(0, count) + "<alpha=#00>" + words.Substring(count);
            }, 0.15f, () => talking = false);
        }

        private string Mood(InboxItem item, string reply)
        {
            if (result != null && reply != null)
            {
                int sum = result.Board + result.Crowd + result.Squad + result.Player + result.Cohesion;
                return sum > 0 ? "happy" : sum < 0 ? "angry" : "neutral";
            }
            return item.Chosen == -1 ? "worried" : "neutral";
        }

        private void Decide(int id, int option)
        {
            result = Career.Decide(id, option);
            app.SaveCareer();
            selected = id;
            RefreshFrame();
            Build();
            ShowMessage(true);
            Root.schedule.Execute(() => Root.Q<Button>("item-" + id)?.Focus());
        }

        private void Arrows(VisualElement into)
        {
            var row = Ui.Element("arrows");
            Arrow(row, "Diretoria", result.Board);
            Arrow(row, "Torcida", result.Crowd);
            Arrow(row, "Moral do elenco", result.Squad);
            Arrow(row, "Moral do jogador", result.Player);
            Arrow(row, "Condição", result.Condition);
            Arrow(row, "Entrosamento", result.Cohesion);
            if (row.childCount == 0)
                row.Add(Ui.Text("Nada mudou nas contas.", "badge bold"));
            into.Add(row);
            for (int i = 0; i < row.childCount; i++)
                Fx.Pop(Motion, row[i], 0.4f + i * 0.15f);
        }

        /// <summary>A chip with the sign and the word, so the colour is never the only clue.</summary>
        private static void Arrow(VisualElement row, string name, int change)
        {
            if (change == 0)
                return;
            var chip = Ui.Element("arrow-chip",
                Ui.Text(name + (change > 0 ? " subiu +" + change : " caiu " + -change),
                    change > 0 ? "badge bold arrow-up" : "badge bold arrow-down"));
            SeasonStrip sign = SeasonArt.Picture(change > 0 ? "sign/arrow-up" : "sign/arrow-down", 2);
            if (sign != null)
                chip.Insert(0, sign);
            row.Add(chip);
        }

        public override void Update(float dt)
        {
            base.Update(dt);
            speaker?.Talk(talking && !app.Still, Motion.Time);
            office?.Tick(Motion.Time, app.Still);
        }

        public override void Skip()
        {
            base.Skip();
            talking = false;
        }
    }
}
