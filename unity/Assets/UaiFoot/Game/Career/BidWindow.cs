using System;
using System.Linq;
using UaiFoot.Core;
using UnityEngine;
using UnityEngine.UIElements;

namespace UaiFoot.Game
{
    /// <summary>An offer for one of mine (E04-03): how much comes in, who is left, and the three answers.</summary>
    public static class BidWindow
    {
        public static void Open(App app, VisualElement root, Bid bid, Action closed)
        {
            Career career = app.Career;
            var actors = new ActorStage();
            VisualElement box = MarketUi.Window(root, "bid", closed, out Action close);
            string player = career.NameOf(bid.PlayerId), buyer = app.Data.GetClub(bid.ClubId).Name;

            var spot = Ui.Element("bid-man");
            Club mine = app.Data.GetClub(career.State.ClubId);
            SpriteActor man = actors.Add(spot, ActorStage.Colors(mine.Kits[0], career.LookOf(bid.PlayerId)), 8);
            Label price = Ui.Text(MarketUi.Money(bid.Price), "n t72 bid-line");
            var middle = Ui.Element("bid-words",
                Ui.Text((bid.Loan ? "Pedem emprestado: " : "Proposta por ") + player, "bold t24 bid-line"),
                price,
                Ui.Text("vale " + MarketUi.Money(MarketUi.ValueOf(app.Content, career, bid.PlayerId)), "semi t24 bid-line"),
                Ui.Text("Responder até " + CareerUi.ShortDate(bid.Deadline), "bid-line"));
            var club = Ui.Element("bid-club", Ui.Crest(app.Data.GetClub(bid.ClubId), 6), Ui.Text(buyer, "bold bid-line"));

            var others = MarketUi.Others(career, bid.PlayerId);
            string left = others.Count == 0
                ? "Não sobra ninguém na posição."
                : "Na posição sobram: " + string.Join(", ", others.Take(3)
                    .Select(id => CareerUi.LastName(career.NameOf(id)) + " (" + career.StrengthOf(id) + ")"));

            var said = Ui.Text(left, "semi t24 bid-said");
            var notice = Ui.Element("bid-notice", said);
            if (others.Count == 0)
            {
                // selling him leaves a hole: it has to be seen before "Aceitar"
                notice.AddToClassList("bid-warning");
                said.AddToClassList("bold");
                notice.Insert(0, Art.Icon("warning", Ui.Ink));
            }
            var buttons = Ui.Element("row");
            box.Add(Ui.Element("panel bid-panel", Ui.Element("bid-top", spot, middle, club), notice, buttons));
            Button more = null;

            void Answer(BidAnswer answer)
            {
                MarketResult result = career.AnswerBid(bid.Id, answer);
                app.SaveCareer();
                bool open = career.OpenBids.Any(b => b.Id == bid.Id);
                string[] line = null;
                if (answer == BidAnswer.AskMore)
                    line = result.Ok ? TableLines.PaidMore : open ? null : TableLines.GaveUp;
                else if (result.Ok)
                    line = answer == BidAnswer.Accept ? TableLines.Accepted : TableLines.Refused;
                notice.RemoveFromClassList("bid-warning");
                if (notice.childCount > 1)
                    notice.RemoveAt(0);
                said.text = line == null ? result.Message : TableLines.Say(line, bid.Id) + "\n" + result.Message;
                // a raise that was taken leaves the offer on the table, at the new price
                if (open)
                {
                    Bid now = career.OpenBids.First(b => b.Id == bid.Id);
                    price.text = MarketUi.Money(now.Price);
                    more.SetEnabled(!now.Raised);
                    return;
                }
                buttons.Clear();
                app.Play(result.Ok ? "substituicao" : "erro");
                Button done = CareerUi.Button(app, "Fechar", close, "btn-primary", "bid-close");
                buttons.Add(done);
                done.schedule.Execute(() => done.Focus());
            }

            Button accept = CareerUi.Button(app, "Aceitar", () =>
            {
                close();
                CareerUi.Confirm(app, root,
                    (bid.Loan ? "Emprestar " : "Vender ") + player + " ao " + buyer + " por " + MarketUi.Money(bid.Price)
                    + "?\n" + left, bid.Loan ? "Emprestar" : "Vender", () =>
                    {
                        MarketResult result = career.AnswerBid(bid.Id, BidAnswer.Accept);
                        app.SaveCareer();
                        app.Play(result.Ok ? "substituicao" : "erro");
                        closed?.Invoke();
                    });
            }, "btn-primary", "bid-accept");
            more = CareerUi.Button(app, "Pedir mais 15%", () => Answer(BidAnswer.AskMore), null, "bid-more");
            more.SetEnabled(!bid.Raised);
            Button refuse = CareerUi.Button(app, "Recusar", () => Answer(BidAnswer.Refuse), null, "bid-refuse");
            buttons.Add(accept);
            buttons.Add(more);
            buttons.Add(refuse);

            float time = 0f;
            box.schedule.Execute(() =>
            {
                time += 0.1f;
                actors.Tick(time, app.Still);
            }).Every(100);
            box.RegisterCallback<DetachFromPanelEvent>(_ => actors.Dispose());
            // the answer that changes nothing has the focus
            refuse.schedule.Execute(() => refuse.Focus());
        }
    }
}
